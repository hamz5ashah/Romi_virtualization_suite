#![forbid(unsafe_code)]

use crate::mmio::MmioDevice;

/// Default architectural I/O APIC MMIO base address and register window size.
pub const IOAPIC_DEFAULT_BASE: u64 = 0xFEC0_0000;
pub const IOAPIC_MMIO_LEN: u64 = 0x1000;
/// Number of GSI input pins on a standard PC 82093AA I/O APIC.
pub const IOAPIC_NUM_PINS: usize = 24;

const IOAPIC_REG_ID: u32 = 0x00;
const IOAPIC_REG_VER: u32 = 0x01;
const IOAPIC_REG_ARB: u32 = 0x02;
const IOAPIC_REG_REDTBL_BASE: u32 = 0x10;
const IOAPIC_VERSION_VALUE: u32 = ((IOAPIC_NUM_PINS as u32 - 1) << 16) | 0x11;

const REDIR_DELIVERY_MODE_SHIFT: u64 = 8;
const REDIR_DEST_MODE_BIT: u64 = 1 << 11;
const REDIR_REMOTE_IRR_BIT: u64 = 1 << 14;
const REDIR_TRIGGER_LEVEL_BIT: u64 = 1 << 15;
const REDIR_MASK_BIT: u64 = 1 << 16;
const REDIR_DEST_SHIFT: u64 = 56;

/// Redirection-table delivery mode (`ADR-0009` supports Fixed, LowestPriority, and NMI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoapicDeliveryMode {
    Fixed,
    LowestPriority,
    Nmi,
}

/// Destination addressing mode encoded in I/O APIC redirection entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoapicDestinationMode {
    Physical,
    Logical,
}

/// Structured interrupt delivery descriptor emitted by [`Ioapic`] when an unmasked pin triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoapicIrqMessage {
    pub vector: u8,
    pub destination: u32,
    pub destination_mode: IoapicDestinationMode,
    pub delivery_mode: IoapicDeliveryMode,
}

/// Shared `#![forbid(unsafe_code)]` Intel 82093AA I/O APIC device model (`0xFEC0_0000`, 24 pins).
///
/// Per `ADR-0009`, `M1` supports **edge-triggered interrupts only**: level-triggered `INTx` is
/// disabled (writes to the trigger-mode bit are clamped to edge-triggered `0`) until WHP EOI
/// handling is proven by a dedicated cross-backend test.
#[derive(Debug)]
pub struct Ioapic {
    ioregsel: u32,
    id: u32,
    redtbl: [u64; IOAPIC_NUM_PINS],
    pin_level: [bool; IOAPIC_NUM_PINS],
}

impl Default for Ioapic {
    fn default() -> Self {
        Self::new()
    }
}

impl Ioapic {
    /// Creates an I/O APIC with all 24 redirection entries masked at reset.
    pub fn new() -> Self {
        Self {
            ioregsel: 0,
            id: 0,
            redtbl: [REDIR_MASK_BIT; IOAPIC_NUM_PINS],
            pin_level: [false; IOAPIC_NUM_PINS],
        }
    }

    pub fn ioregsel(&self) -> u32 {
        self.ioregsel
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn redirection_entry(&self, pin: usize) -> Option<u64> {
        self.redtbl.get(pin).copied()
    }

    /// Writes a full 64-bit redirection table entry for `pin` (edge-triggered bit enforced `0`).
    pub fn set_redirection_entry(&mut self, pin: usize, value: u64) -> bool {
        let Some(slot) = self.redtbl.get_mut(pin) else {
            return false;
        };
        *slot = sanitize_redir_entry(value);
        true
    }

    /// Updates input `irq` level and returns a structured [`IoapicIrqMessage`] on a rising edge
    /// (`false -> true`) if the pin is unmasked and configured for Fixed, LowestPriority, or NMI.
    pub fn set_irq_level(&mut self, irq: u8, high: bool) -> Option<IoapicIrqMessage> {
        let pin = usize::from(irq);
        let prev = *self.pin_level.get(pin)?;
        self.pin_level[pin] = high;
        if !prev && high {
            self.deliver_if_enabled(pin)
        } else {
            None
        }
    }

    /// Pulses edge-triggered `irq` cleanly (`low -> high -> low`), emitting an [`IoapicIrqMessage`]
    /// if pin `irq` (`0..24`) is unmasked.
    pub fn trigger_edge(&mut self, irq: u8) -> Option<IoapicIrqMessage> {
        let pin = usize::from(irq);
        if pin >= IOAPIC_NUM_PINS {
            return None;
        }
        self.pin_level[pin] = false;
        self.deliver_if_enabled(pin)
    }

    /// Records a hypervisor `IoapicEoi` notification (`ADR-0009` hook; no-op for edge pins in M1).
    pub fn eoi(&mut self, vector: u8) {
        for entry in &mut self.redtbl {
            if (*entry & 0xFF) as u8 == vector {
                *entry &= !REDIR_REMOTE_IRR_BIT;
            }
        }
    }

    fn deliver_if_enabled(&self, pin: usize) -> Option<IoapicIrqMessage> {
        let entry = *self.redtbl.get(pin)?;
        if (entry & REDIR_MASK_BIT) != 0 {
            return None;
        }
        // Edge-triggered only in M1.
        if (entry & REDIR_TRIGGER_LEVEL_BIT) != 0 {
            return None;
        }

        let vector = (entry & 0xFF) as u8;
        let delivery_bits = ((entry >> REDIR_DELIVERY_MODE_SHIFT) & 0x7) as u8;
        let delivery_mode = match delivery_bits {
            0b000 => IoapicDeliveryMode::Fixed,
            0b001 => IoapicDeliveryMode::LowestPriority,
            0b100 => IoapicDeliveryMode::Nmi,
            _ => return None,
        };
        if delivery_mode != IoapicDeliveryMode::Nmi && vector < 0x10 {
            return None;
        }

        let destination_mode = if (entry & REDIR_DEST_MODE_BIT) != 0 {
            IoapicDestinationMode::Logical
        } else {
            IoapicDestinationMode::Physical
        };
        let destination = u32::try_from((entry >> REDIR_DEST_SHIFT) & 0xFF).unwrap_or(0);

        Some(IoapicIrqMessage {
            vector,
            destination,
            destination_mode,
            delivery_mode,
        })
    }

    fn read_register(&self, reg: u32) -> u32 {
        match reg {
            IOAPIC_REG_ID => self.id & 0x0F00_0000,
            IOAPIC_REG_VER => IOAPIC_VERSION_VALUE,
            IOAPIC_REG_ARB => 0,
            r if (IOAPIC_REG_REDTBL_BASE
                ..IOAPIC_REG_REDTBL_BASE + (IOAPIC_NUM_PINS as u32) * 2)
                .contains(&r) =>
            {
                let idx = (r - IOAPIC_REG_REDTBL_BASE) as usize;
                let pin = idx / 2;
                let entry = self.redtbl[pin];
                if idx.is_multiple_of(2) {
                    entry as u32
                } else {
                    (entry >> 32) as u32
                }
            }
            _ => 0,
        }
    }

    fn write_register(&mut self, reg: u32, value: u32) {
        match reg {
            IOAPIC_REG_ID => {
                self.id = value & 0x0F00_0000;
            }
            IOAPIC_REG_VER | IOAPIC_REG_ARB => {
                // Version and Arbitration ID are read-only in Intel 82093AA.
            }
            r if (IOAPIC_REG_REDTBL_BASE
                ..IOAPIC_REG_REDTBL_BASE + (IOAPIC_NUM_PINS as u32) * 2)
                .contains(&r) =>
            {
                let idx = (r - IOAPIC_REG_REDTBL_BASE) as usize;
                let pin = idx / 2;
                let cur = self.redtbl[pin];
                let updated = if idx.is_multiple_of(2) {
                    (cur & 0xFFFF_FFFF_0000_0000) | u64::from(value)
                } else {
                    (cur & 0x0000_0000_FFFF_FFFF) | (u64::from(value) << 32)
                };
                self.redtbl[pin] = sanitize_redir_entry(updated);
            }
            _ => {}
        }
    }
}

fn sanitize_redir_entry(entry: u64) -> u64 {
    // Preserve architectural read-only remote IRR cleared and enforce edge-triggered (bit 15 = 0)
    // plus reserved bits cleared for M1.
    entry & !(REDIR_TRIGGER_LEVEL_BIT | REDIR_REMOTE_IRR_BIT | 0x00FF_FFFF_FFFE_0000)
}

impl MmioDevice for Ioapic {
    fn mmio_read(&mut self, offset: u64, _size: u8) -> u64 {
        match offset {
            0x00 => u64::from(self.ioregsel),
            0x10 => u64::from(self.read_register(self.ioregsel)),
            _ => 0,
        }
    }

    fn mmio_write(&mut self, offset: u64, _size: u8, value: u64) {
        let v = value as u32;
        match offset {
            0x00 => self.ioregsel = v & 0xFF,
            0x10 => self.write_register(self.ioregsel, v),
            _ => {}
        }
    }
}

impl MmioDevice for std::sync::Arc<std::sync::Mutex<Ioapic>> {
    fn mmio_read(&mut self, offset: u64, size: u8) -> u64 {
        self.lock()
            .unwrap_or_else(|e| e.into_inner())
            .mmio_read(offset, size)
    }

    fn mmio_write(&mut self, offset: u64, size: u8, value: u64) {
        self.lock()
            .unwrap_or_else(|e| e.into_inner())
            .mmio_write(offset, size, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_state_exposes_version_and_masks_all_24_pins() {
        let mut ioapic = Ioapic::new();
        ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_VER));
        assert_eq!(ioapic.mmio_read(0x10, 4), u64::from(0x0017_0011_u32));

        for pin in 0..IOAPIC_NUM_PINS {
            let entry = ioapic.redirection_entry(pin).unwrap();
            assert_eq!(entry & REDIR_MASK_BIT, REDIR_MASK_BIT);
            assert!(ioapic.trigger_edge(pin as u8).is_none());
        }
        assert!(ioapic.trigger_edge(24).is_none());
    }

    #[test]
    fn redirection_table_programming_routes_edge_irqs_and_enforces_edge_only() {
        let mut ioapic = Ioapic::new();

        // Program pin 4 (COM1): vector 0x24, Fixed, Physical dest 0x02, attempt setting Level bit 15.
        ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_REDTBL_BASE + 4 * 2));
        ioapic.mmio_write(0x10, 4, 0x0000_8024); // Bit 15 = 1 (Level) must be forced 0 (Edge)
        ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_REDTBL_BASE + 4 * 2 + 1));
        ioapic.mmio_write(0x10, 4, 0x0200_0000); // Dest APIC ID = 2

        let low = {
            ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_REDTBL_BASE + 4 * 2));
            ioapic.mmio_read(0x10, 4)
        };
        assert_eq!(low & u64::from(0x8000_u32), 0);

        let msg = ioapic.trigger_edge(4).expect("unmasked IRQ4 delivers");
        assert_eq!(
            msg,
            IoapicIrqMessage {
                vector: 0x24,
                destination: 2,
                destination_mode: IoapicDestinationMode::Physical,
                delivery_mode: IoapicDeliveryMode::Fixed,
            }
        );

        // Rising edge level tracking avoids duplicate fires while held high.
        assert_eq!(ioapic.set_irq_level(4, true), Some(msg));
        assert_eq!(ioapic.set_irq_level(4, true), None);
        assert_eq!(ioapic.set_irq_level(4, false), None);
        assert_eq!(ioapic.set_irq_level(4, true), Some(msg));

        // Program pin 23 (highest valid pin) with Logical destination & LowestPriority.
        ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_REDTBL_BASE + 23 * 2));
        ioapic.mmio_write(0x10, 4, 0x0000_0930); // bits: dest=Logical(1<<11), delivery=LowestPriority(1<<8), vec=0x30
        ioapic.mmio_write(0x00, 4, u64::from(IOAPIC_REG_REDTBL_BASE + 23 * 2 + 1));
        ioapic.mmio_write(0x10, 4, 0x0F00_0000);

        assert_eq!(
            ioapic.trigger_edge(23),
            Some(IoapicIrqMessage {
                vector: 0x30,
                destination: 0x0F,
                destination_mode: IoapicDestinationMode::Logical,
                delivery_mode: IoapicDeliveryMode::LowestPriority,
            })
        );
    }
}
