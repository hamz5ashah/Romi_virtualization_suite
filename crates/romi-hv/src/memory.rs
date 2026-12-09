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

/// Safe, thread-sharable host backing storage for guest physical RAM regions.
///
/// Keeping backing ownership inside `Arc<RwLock<Vec<u8>>>` prevents use-after-free
/// across `map_memory` / `unmap_memory` boundaries without exposing raw pointers
/// in `#![forbid(unsafe_code)]` callers.
#[derive(Debug, Clone)]
pub struct HostMemory {
    bytes: Arc<RwLock<Vec<u8>>>,
}

impl HostMemory {
    /// Allocates a zero-initialized guest RAM backing buffer of `size` bytes.
    pub fn new_zeroed(size: usize) -> HvResult<Self> {
        if size == 0 {
            return Err(HvError::InvalidMemoryMapping(
                "memory size must be non-zero",
            ));
        }
        Ok(Self {
            bytes: Arc::new(RwLock::new(vec![0_u8; size])),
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
            bytes: Arc::new(RwLock::new(bytes)),
        })
    }

    /// Returns the total byte length of the backing buffer.
    pub fn len(&self) -> usize {
        self.bytes.read().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Returns `true` if the backing buffer has zero length.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Copies bytes starting at `offset` into `dst`.
    pub fn read_at(&self, offset: usize, dst: &mut [u8]) -> HvResult<()> {
        let guard = self.bytes.read().unwrap_or_else(|e| e.into_inner());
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
        dst.copy_from_slice(&guard[offset..end]);
        Ok(())
    }

    /// Writes `src` into the backing buffer starting at `offset`.
    pub fn write_at(&self, offset: usize, src: &[u8]) -> HvResult<()> {
        let mut guard = self.bytes.write().unwrap_or_else(|e| e.into_inner());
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
        guard[offset..end].copy_from_slice(src);
        Ok(())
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
