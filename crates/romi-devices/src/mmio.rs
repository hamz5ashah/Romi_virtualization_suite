#![forbid(unsafe_code)]

use std::fmt;

/// Contiguous guest physical MMIO address range `[base .. base + len)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmioRange {
    base: u64,
    len: u64,
}

impl MmioRange {
    /// Creates a non-empty MMIO range that does not overflow 64-bit guest physical space.
    pub fn new(base: u64, len: u64) -> Result<Self, MmioError> {
        if len == 0 {
            return Err(MmioError::EmptyRange);
        }
        if base.checked_add(len).is_none() {
            return Err(MmioError::AddressOverflow { base, len });
        }
        Ok(Self { base, len })
    }

    pub const fn base(self) -> u64 {
        self.base
    }

    pub const fn len(self) -> u64 {
        self.len
    }

    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    pub const fn end_exclusive(self) -> u64 {
        self.base + self.len
    }

    pub const fn contains(self, addr: u64) -> bool {
        addr >= self.base && addr < self.base + self.len
    }

    pub const fn contains_access(self, addr: u64, size: u8) -> bool {
        if size == 0 {
            return false;
        }
        let Some(end) = addr.checked_add(size as u64) else {
            return false;
        };
        addr >= self.base && end <= self.base + self.len
    }

    pub const fn overlaps(self, other: Self) -> bool {
        self.base < other.end_exclusive() && other.base < self.end_exclusive()
    }
}

/// Registration error returned by [`MmioBus::register`] or [`MmioRange::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MmioError {
    EmptyRange,
    AddressOverflow {
        base: u64,
        len: u64,
    },
    OverlappingRange {
        existing: MmioRange,
        requested: MmioRange,
    },
}

impl fmt::Display for MmioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange => write!(f, "MMIO range length must be non-zero"),
            Self::AddressOverflow { base, len } => {
                write!(
                    f,
                    "MMIO range [0x{base:016x}..+0x{len:x}] overflows 64-bit physical space"
                )
            }
            Self::OverlappingRange {
                existing,
                requested,
            } => {
                write!(
                    f,
                    "MMIO range [0x{:016x}..+0x{:x}] overlaps existing range [0x{:016x}..+0x{:x}]",
                    requested.base(),
                    requested.len(),
                    existing.base(),
                    existing.len()
                )
            }
        }
    }
}

impl std::error::Error for MmioError {}

/// Trait implemented by virtual devices attached to [`MmioBus`].
pub trait MmioDevice {
    fn mmio_read(&mut self, offset: u64, size: u8) -> u64;
    fn mmio_write(&mut self, offset: u64, size: u8, value: u64);
}

struct MmioEntry {
    range: MmioRange,
    device: Box<dyn MmioDevice>,
}

/// Shared MMIO bus dispatching memory-mapped reads and writes across registered devices.
#[derive(Default)]
pub struct MmioBus {
    entries: Vec<MmioEntry>,
}

impl MmioBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `device` on `range`, rejecting overlapping registrations.
    pub fn register(
        &mut self,
        range: MmioRange,
        device: Box<dyn MmioDevice>,
    ) -> Result<(), MmioError> {
        for entry in &self.entries {
            if entry.range.overlaps(range) {
                return Err(MmioError::OverlappingRange {
                    existing: entry.range,
                    requested: range,
                });
            }
        }
        self.entries.push(MmioEntry { range, device });
        Ok(())
    }

    /// Dispatches an MMIO read of `size` bytes (`1`, `2`, `4`, or `8`).
    /// Unmapped addresses float high and return all-ones matching the requested width.
    pub fn read(&mut self, addr: u64, size: u8) -> u64 {
        if size == 0 {
            return 0;
        }
        for entry in &mut self.entries {
            if entry.range.contains_access(addr, size) {
                let offset = addr - entry.range.base();
                return mask_for_size_u64(entry.device.mmio_read(offset, size), size);
            }
        }
        all_ones_for_size(size)
    }

    /// Dispatches an MMIO write of `size` bytes (`1`, `2`, `4`, or `8`).
    pub fn write(&mut self, addr: u64, size: u8, value: u64) {
        if size == 0 {
            return;
        }
        let masked = mask_for_size_u64(value, size);
        for entry in &mut self.entries {
            if entry.range.contains_access(addr, size) {
                let offset = addr - entry.range.base();
                entry.device.mmio_write(offset, size, masked);
                return;
            }
        }
    }
}

fn mask_for_size_u64(value: u64, size: u8) -> u64 {
    match size {
        1 => value & 0xFF,
        2 => value & 0xFFFF,
        4 => value & 0xFFFF_FFFF,
        _ => value,
    }
}

fn all_ones_for_size(size: u8) -> u64 {
    match size {
        1 => 0xFF,
        2 => 0xFFFF,
        4 => 0xFFFF_FFFF,
        _ => u64::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reg64 {
        val: u64,
    }

    impl MmioDevice for Reg64 {
        fn mmio_read(&mut self, offset: u64, size: u8) -> u64 {
            let shift = (offset * 8).min(63);
            mask_for_size_u64(self.val.wrapping_shr(shift as u32), size)
        }

        fn mmio_write(&mut self, offset: u64, size: u8, value: u64) {
            if offset == 0 && size == 8 {
                self.val = value;
            } else if offset < 8 {
                let bits = u32::from(size.min(8)) * 8;
                let mask = if bits >= 64 {
                    u64::MAX
                } else {
                    (1_u64 << bits) - 1
                };
                let shift = (offset * 8) as u32;
                self.val = (self.val & !(mask << shift)) | ((value & mask) << shift);
            }
        }
    }

    #[test]
    fn unmapped_mmio_reads_return_all_ones_by_width() {
        let mut bus = MmioBus::new();
        assert_eq!(bus.read(0xFEE0_0000, 1), 0xFF);
        assert_eq!(bus.read(0xFEE0_0000, 2), 0xFFFF);
        assert_eq!(bus.read(0xFEE0_0000, 4), 0xFFFF_FFFF);
        assert_eq!(bus.read(0xFEE0_0000, 8), u64::MAX);
        bus.write(0xFEE0_0000, 4, 0x1234_5678);
        assert_eq!(bus.read(0xFEE0_0000, 4), 0xFFFF_FFFF);
    }

    #[test]
    fn validates_mmio_ranges_and_dispatches_sizes_1_2_4_8() {
        assert_eq!(MmioRange::new(0x1000, 0), Err(MmioError::EmptyRange));
        assert_eq!(
            MmioRange::new(u64::MAX - 3, 8),
            Err(MmioError::AddressOverflow {
                base: u64::MAX - 3,
                len: 8
            })
        );

        let mut bus = MmioBus::new();
        let r0 = MmioRange::new(0xFEC0_0000, 0x1000).unwrap();
        bus.register(r0, Box::new(Reg64 { val: 0 })).unwrap();
        let overlap = MmioRange::new(0xFEC0_0800, 0x1000).unwrap();
        assert_eq!(
            bus.register(overlap, Box::new(Reg64 { val: 0 })),
            Err(MmioError::OverlappingRange {
                existing: r0,
                requested: overlap
            })
        );

        bus.write(0xFEC0_0000, 8, 0x0123_4567_89AB_CDEF);
        assert_eq!(bus.read(0xFEC0_0000, 8), 0x0123_4567_89AB_CDEF);
        assert_eq!(bus.read(0xFEC0_0000, 4), 0x89AB_CDEF);
        assert_eq!(bus.read(0xFEC0_0004, 2), 0x4567);
        assert_eq!(bus.read(0xFEC0_0007, 1), 0x01);

        bus.write(0xFEC0_0002, 2, 0xCAFE);
        assert_eq!(bus.read(0xFEC0_0000, 4), 0xCAFE_CDEF);
    }
}
