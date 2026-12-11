#![forbid(unsafe_code)]

use std::fmt;

/// Contiguous x86 I/O port range `[base .. base + len)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortRange {
    base: u16,
    len: u16,
}

impl PortRange {
    /// Creates a non-empty port range that does not overflow past port `0xFFFF`.
    pub fn new(base: u16, len: u16) -> Result<Self, PortIoError> {
        if len == 0 {
            return Err(PortIoError::EmptyRange);
        }
        if u32::from(base) + u32::from(len) > 0x1_0000 {
            return Err(PortIoError::AddressOverflow { base, len });
        }
        Ok(Self { base, len })
    }

    pub const fn base(self) -> u16 {
        self.base
    }

    pub const fn len(self) -> u16 {
        self.len
    }

    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    pub const fn end_exclusive(self) -> u32 {
        self.base as u32 + self.len as u32
    }

    pub const fn contains(self, port: u16) -> bool {
        let p = port as u32;
        p >= self.base as u32 && p < self.end_exclusive()
    }

    pub const fn contains_access(self, port: u16, size: u8) -> bool {
        if size == 0 {
            return false;
        }
        let start = port as u32;
        let end = start + size as u32;
        start >= self.base as u32 && end <= self.end_exclusive()
    }

    pub const fn overlaps(self, other: Self) -> bool {
        (self.base as u32) < other.end_exclusive() && (other.base as u32) < self.end_exclusive()
    }
}

/// Registration error returned by [`PortIoBus::register`] or [`PortRange::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortIoError {
    EmptyRange,
    AddressOverflow {
        base: u16,
        len: u16,
    },
    OverlappingRange {
        existing: PortRange,
        requested: PortRange,
    },
}

impl fmt::Display for PortIoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange => write!(f, "port I/O range length must be non-zero"),
            Self::AddressOverflow { base, len } => {
                write!(
                    f,
                    "port I/O range [0x{base:04x}..+0x{len:04x}] exceeds 16-bit I/O space"
                )
            }
            Self::OverlappingRange {
                existing,
                requested,
            } => {
                write!(
                    f,
                    "port range [0x{:04x}..+0x{:x}] overlaps existing range [0x{:04x}..+0x{:x}]",
                    requested.base(),
                    requested.len(),
                    existing.base(),
                    existing.len()
                )
            }
        }
    }
}

impl std::error::Error for PortIoError {}

/// Trait implemented by virtual devices attached to [`PortIoBus`].
pub trait PortIoDevice {
    fn port_read(&mut self, offset: u16, size: u8) -> u32;
    fn port_write(&mut self, offset: u16, size: u8, value: u32);
}

struct PortEntry {
    range: PortRange,
    device: Box<dyn PortIoDevice>,
}

/// Shared x86 port-I/O bus dispatching `IN`/`OUT` accesses across registered devices.
#[derive(Default)]
pub struct PortIoBus {
    entries: Vec<PortEntry>,
}

impl PortIoBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `device` on `range`, rejecting overlapping registrations.
    pub fn register(
        &mut self,
        range: PortRange,
        device: Box<dyn PortIoDevice>,
    ) -> Result<(), PortIoError> {
        for entry in &self.entries {
            if entry.range.overlaps(range) {
                return Err(PortIoError::OverlappingRange {
                    existing: entry.range,
                    requested: range,
                });
            }
        }
        self.entries.push(PortEntry { range, device });
        Ok(())
    }

    /// Dispatches a port `IN` read of `size` bytes (`1`, `2`, or `4`).
    /// Unmapped ports float high and return all-ones matching the requested width.
    pub fn read(&mut self, port: u16, size: u8) -> u32 {
        if size == 0 {
            return 0;
        }
        for entry in &mut self.entries {
            if entry.range.contains_access(port, size) {
                let offset = port - entry.range.base();
                return mask_for_size(entry.device.port_read(offset, size), size);
            }
        }

        let width = usize::from(size.min(4));
        let mut acc = 0_u32;
        for byte_idx in 0..width {
            let b = match port.checked_add(byte_idx as u16) {
                Some(p) => self.read_single_byte(p),
                None => 0xFF,
            };
            acc |= u32::from(b) << (byte_idx * 8);
        }
        acc
    }

    /// Dispatches a port `OUT` write of `size` bytes (`1`, `2`, or `4`).
    pub fn write(&mut self, port: u16, size: u8, value: u32) {
        if size == 0 {
            return;
        }
        let masked = mask_for_size(value, size);
        for entry in &mut self.entries {
            if entry.range.contains_access(port, size) {
                let offset = port - entry.range.base();
                entry.device.port_write(offset, size, masked);
                return;
            }
        }

        let width = usize::from(size.min(4));
        for byte_idx in 0..width {
            if let Some(p) = port.checked_add(byte_idx as u16) {
                let b = (masked >> (byte_idx * 8)) & 0xFF;
                self.write_single_byte(p, b);
            }
        }
    }

    fn read_single_byte(&mut self, port: u16) -> u8 {
        for entry in &mut self.entries {
            if entry.range.contains(port) {
                let offset = port - entry.range.base();
                return (entry.device.port_read(offset, 1) & 0xFF) as u8;
            }
        }
        0xFF
    }

    fn write_single_byte(&mut self, port: u16, value: u32) {
        for entry in &mut self.entries {
            if entry.range.contains(port) {
                let offset = port - entry.range.base();
                entry.device.port_write(offset, 1, value & 0xFF);
                return;
            }
        }
    }
}

fn mask_for_size(value: u32, size: u8) -> u32 {
    match size {
        1 => value & 0x0000_00FF,
        2 => value & 0x0000_FFFF,
        _ => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reg32 {
        reg: u32,
        last_write_size: u8,
    }

    impl PortIoDevice for Reg32 {
        fn port_read(&mut self, offset: u16, size: u8) -> u32 {
            let shift = u32::from(offset) * 8;
            mask_for_size(self.reg.wrapping_shr(shift), size)
        }

        fn port_write(&mut self, offset: u16, size: u8, value: u32) {
            self.last_write_size = size;
            if offset == 0 && size == 4 {
                self.reg = value;
            } else if size == 1 && offset < 4 {
                let shift = u32::from(offset) * 8;
                let clear = !(0xFF_u32 << shift);
                self.reg = (self.reg & clear) | ((value & 0xFF) << shift);
            }
        }
    }

    #[test]
    fn unmapped_in_returns_all_ones_for_every_width() {
        let mut bus = PortIoBus::new();
        assert_eq!(bus.read(0x0080, 1), 0xFF);
        assert_eq!(bus.read(0x0080, 2), 0xFFFF);
        assert_eq!(bus.read(0x0080, 4), 0xFFFF_FFFF);
        bus.write(0x0080, 4, 0xDEAD_BEEF);
        assert_eq!(bus.read(0x0080, 4), 0xFFFF_FFFF);
    }

    #[test]
    fn validates_port_ranges_and_rejects_overlap() {
        assert_eq!(PortRange::new(0x03F8, 0), Err(PortIoError::EmptyRange));
        assert_eq!(
            PortRange::new(0xFFFD, 4),
            Err(PortIoError::AddressOverflow {
                base: 0xFFFD,
                len: 4
            })
        );
        let top = PortRange::new(0xFFFC, 4).expect("top of 16-bit space fits");
        assert!(top.contains(0xFFFF));

        let mut bus = PortIoBus::new();
        let com1 = PortRange::new(0x03F8, 8).unwrap();
        bus.register(
            com1,
            Box::new(Reg32 {
                reg: 0,
                last_write_size: 0,
            }),
        )
        .unwrap();

        let overlap = PortRange::new(0x03FA, 2).unwrap();
        assert_eq!(
            bus.register(
                overlap,
                Box::new(Reg32 {
                    reg: 0,
                    last_write_size: 0,
                })
            ),
            Err(PortIoError::OverlappingRange {
                existing: com1,
                requested: overlap,
            })
        );
    }

    #[test]
    fn dispatches_by_port_and_size_including_partial_unmapped_reads() {
        let dev = Reg32 {
            reg: 0x1122_3344,
            last_write_size: 0,
        };
        let mut bus = PortIoBus::new();
        bus.register(PortRange::new(0x0CF8, 4).unwrap(), Box::new(dev))
            .unwrap();

        assert_eq!(bus.read(0x0CF8, 4), 0x1122_3344);
        assert_eq!(bus.read(0x0CF9, 1), 0x33);
        bus.write(0x0CF8, 4, 0x8000_00AA);
        assert_eq!(bus.read(0x0CF8, 4), 0x8000_00AA);
        bus.write(0x0CF9, 1, 0xBB);
        assert_eq!(bus.read(0x0CF8, 4), 0x8000_BBAA);

        // 2-byte read spanning last mapped byte (0x0CFB = 0x80) and unmapped 0x0CFC (0xFF).
        assert_eq!(bus.read(0x0CFB, 2), 0xFF80);

        let mut direct = Reg32 {
            reg: 0,
            last_write_size: 0,
        };
        direct.port_write(0, 4, 0x1234_5678);
        assert_eq!(direct.last_write_size, 4);
    }
}
