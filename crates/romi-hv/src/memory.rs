#![forbid(unsafe_code)]

use std::sync::{Arc, RwLock};

use crate::error::{HvError, HvResult};

/// Access permissions enforced on a mapped guest physical memory slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryPermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

impl MemoryPermissions {
    /// Read-only mapping (suitable for ROM or immutable snapshot regions).
    pub const READ_ONLY: Self = Self {
        read: true,
        write: false,
        execute: false,
    };

    /// Read-write data mapping.
    pub const READ_WRITE: Self = Self {
        read: true,
        write: true,
        execute: false,
    };

    /// Full read-write-execute RAM mapping.
    pub const READ_WRITE_EXEC: Self = Self {
        read: true,
        write: true,
        execute: true,
    };
}

impl Default for MemoryPermissions {
    fn default() -> Self {
        Self::READ_WRITE
    }
}

const PAGE_SIZE: usize = 4096;

#[repr(align(4096))]
#[derive(Debug, Clone, Copy)]
struct AlignedPage([u8; PAGE_SIZE]);

#[derive(Debug)]
enum Backing {
    Pages(Vec<AlignedPage>),
    Bytes(Vec<u8>),
}

impl Backing {
    fn len(&self) -> usize {
        match self {
            Self::Pages(pages) => pages.len() * PAGE_SIZE,
            Self::Bytes(bytes) => bytes.len(),
        }
    }

    fn read_at(&self, offset: usize, dst: &mut [u8]) {
        match self {
            Self::Bytes(bytes) => {
                dst.copy_from_slice(&bytes[offset..offset + dst.len()]);
            }
            Self::Pages(pages) => {
                let mut remaining = dst;
                let mut cur = offset;
                while !remaining.is_empty() {
                    let page_idx = cur / PAGE_SIZE;
                    let page_off = cur % PAGE_SIZE;
                    let take = remaining.len().min(PAGE_SIZE - page_off);
                    remaining[..take]
                        .copy_from_slice(&pages[page_idx].0[page_off..page_off + take]);
                    remaining = &mut remaining[take..];
                    cur += take;
                }
            }
        }
    }

    fn write_at(&mut self, offset: usize, src: &[u8]) {
        match self {
            Self::Bytes(bytes) => {
                bytes[offset..offset + src.len()].copy_from_slice(src);
            }
            Self::Pages(pages) => {
                let mut remaining = src;
                let mut cur = offset;
                while !remaining.is_empty() {
                    let page_idx = cur / PAGE_SIZE;
                    let page_off = cur % PAGE_SIZE;
                    let take = remaining.len().min(PAGE_SIZE - page_off);
                    pages[page_idx].0[page_off..page_off + take]
                        .copy_from_slice(&remaining[..take]);
                    remaining = &remaining[take..];
                    cur += take;
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn as_userspace_addr(&self) -> u64 {
        match self {
            Self::Pages(pages) => pages.as_ptr() as usize as u64,
            Self::Bytes(bytes) => bytes.as_ptr() as usize as u64,
        }
    }

    #[cfg(target_os = "windows")]
    fn as_whp_source_usize(&self) -> usize {
        match self {
            Self::Pages(pages) => pages.as_ptr() as usize,
            Self::Bytes(bytes) => bytes.as_ptr() as usize,
        }
    }
}

/// Safe, thread-sharable host backing storage for guest physical RAM regions.
///
/// Keeping backing ownership inside `Arc<RwLock<Backing>>` prevents use-after-free
/// across `map_memory` / `unmap_memory` boundaries without exposing raw pointers
/// in `#![forbid(unsafe_code)]` callers. Page-multiple allocations from
/// [`HostMemory::new_zeroed`] are guaranteed to be 4096-byte aligned.
#[derive(Debug, Clone)]
pub struct HostMemory {
    backing: Arc<RwLock<Backing>>,
}

impl HostMemory {
    /// Allocates a zero-initialized guest RAM backing buffer of `size` bytes.
    pub fn new_zeroed(size: usize) -> HvResult<Self> {
        if size == 0 {
            return Err(HvError::InvalidMemoryMapping(
                "memory size must be non-zero",
            ));
        }
        let backing = if size.is_multiple_of(PAGE_SIZE) {
            Backing::Pages(vec![AlignedPage([0_u8; PAGE_SIZE]); size / PAGE_SIZE])
        } else {
            Backing::Bytes(vec![0_u8; size])
        };
        Ok(Self {
            backing: Arc::new(RwLock::new(backing)),
        })
    }

    /// Wraps an existing byte vector as a guest RAM backing buffer.
    pub fn from_vec(bytes: Vec<u8>) -> HvResult<Self> {
        if bytes.is_empty() {
            return Err(HvError::InvalidMemoryMapping(
                "memory size must be non-zero",
            ));
        }
        Ok(Self {
            backing: Arc::new(RwLock::new(Backing::Bytes(bytes))),
        })
    }

    /// Returns the total byte length of the backing buffer.
    pub fn len(&self) -> usize {
        self.backing.read().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Returns `true` if the backing buffer has zero length.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Copies bytes starting at `offset` into `dst`.
    pub fn read_at(&self, offset: usize, dst: &mut [u8]) -> HvResult<()> {
        let guard = self.backing.read().unwrap_or_else(|e| e.into_inner());
        let Some(end) = offset.checked_add(dst.len()) else {
            return Err(HvError::MemoryAccessOutOfBounds {
                addr: offset as u64,
                size: dst.len(),
            });
        };
        if end > guard.len() {
            return Err(HvError::MemoryAccessOutOfBounds {
                addr: offset as u64,
                size: dst.len(),
            });
        }
        guard.read_at(offset, dst);
        Ok(())
    }

    /// Writes `src` into the backing buffer starting at `offset`.
    pub fn write_at(&self, offset: usize, src: &[u8]) -> HvResult<()> {
        let mut guard = self.backing.write().unwrap_or_else(|e| e.into_inner());
        let Some(end) = offset.checked_add(src.len()) else {
            return Err(HvError::MemoryAccessOutOfBounds {
                addr: offset as u64,
                size: src.len(),
            });
        };
        if end > guard.len() {
            return Err(HvError::MemoryAccessOutOfBounds {
                addr: offset as u64,
                size: src.len(),
            });
        }
        guard.write_at(offset, src);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn as_kvm_userspace_addr(&self) -> u64 {
        self.backing
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .as_userspace_addr()
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn as_whp_userspace_addr(&self) -> usize {
        self.backing
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .as_whp_source_usize()
    }
}

/// Descriptor for a guest physical memory mapping registered with a VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRegion {
    pub slot: u32,
    pub guest_addr: u64,
    pub size: usize,
    pub perms: MemoryPermissions,
}

impl MemoryRegion {
    /// Returns the exclusive end guest physical address, or `None` on `u64` overflow.
    pub fn end_addr(&self) -> Option<u64> {
        let size_u64 = u64::try_from(self.size).ok()?;
        self.guest_addr.checked_add(size_u64)
    }
}

/// Validates that `candidate` does not overflow GPA space, collide on `slot`, or overlap
/// any existing mapped region.
pub fn validate_mapping(existing: &[MemoryRegion], candidate: &MemoryRegion) -> HvResult<()> {
    if candidate.size == 0 {
        return Err(HvError::InvalidMemoryMapping(
            "region size must be non-zero",
        ));
    }
    let Some(cand_end) = candidate.end_addr() else {
        return Err(HvError::InvalidMemoryMapping(
            "guest physical address range overflows u64",
        ));
    };

    for region in existing {
        if region.slot == candidate.slot {
            return Err(HvError::SlotAlreadyMapped(candidate.slot));
        }
        if let Some(reg_end) = region.end_addr() {
            let overlaps = candidate.guest_addr < reg_end && region.guest_addr < cand_end;
            if overlaps {
                return Err(HvError::MemoryOverlap {
                    guest_addr: candidate.guest_addr,
                    size: candidate.size,
                });
            }
        }
    }

    Ok(())
}
