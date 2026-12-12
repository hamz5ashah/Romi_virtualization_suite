#![forbid(unsafe_code)]

use std::sync::{Arc, Mutex};

use crate::pio::{PortIoBus, PortIoDevice, PortIoError, PortRange};

/// Standard PC master and slave 8259A PIC port ranges.
pub const PIC1_BASE_PORT: u16 = 0x0020;
pub const PIC2_BASE_PORT: u16 = 0x00A0;
pub const PIC_PORT_LEN: u16 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InitStep {
    Ready,
    NeedIcw2,
    NeedIcw3,
    NeedIcw4,
}

/// Minimal `#![forbid(unsafe_code)]` Intel 8259A PIC chip state (`0x0020..=0x0021` or `0x00A0..=0x00A1`).
///
/// Supports ICW1–ICW4 initialization, OCW1 IMR reads/writes, OCW2 non-specific/specific EOI,
/// and OCW3 IRR/ISR read selection.
#[derive(Debug, Clone)]
pub struct Pic8259Chip {
    vector_base: u8,
    imr: u8,
    irr: u8,
    isr: u8,
    read_isr: bool,
    init_step: InitStep,
    icw4_expected: bool,
    single_mode: bool,
    icw3: u8,
    icw4: u8,
}

impl Default for Pic8259Chip {
    fn default() -> Self {
        Self::new(0x08)
    }
}

impl Pic8259Chip {
    pub fn new(default_vector_base: u8) -> Self {
        Self {
            vector_base: default_vector_base & 0xF8,
            imr: 0xFF,
            irr: 0,
            isr: 0,
            read_isr: false,
            init_step: InitStep::Ready,
            icw4_expected: false,
            single_mode: false,
            icw3: 0,
            icw4: 0,
        }
    }

    pub fn vector_base(&self) -> u8 {
        self.vector_base
    }

    pub fn imr(&self) -> u8 {
        self.imr
    }

    pub fn irr(&self) -> u8 {
        self.irr
    }

    pub fn isr(&self) -> u8 {
        self.isr
    }

    /// Drives line `pin` (`0..8`) high or low inside IRR.
    pub fn set_irq_line(&mut self, pin: u8, high: bool) {
        if pin >= 8 {
            return;
        }
        let bit = 1_u8 << pin;
        if high {
            self.irr |= bit;
        } else {
            self.irr &= !bit;
        }
    }

    /// Returns the highest-priority unmasked pending IRQ vector (`0..8` added to `vector_base`).
    pub fn highest_pending(&self) -> Option<(u8, u8)> {
        let active = self.irr & !self.imr;
        if active == 0 {
            return None;
        }
        let pin = active.trailing_zeros() as u8;
        let isr_highest = if self.isr != 0 {
            self.isr.trailing_zeros() as u8
        } else {
            8
        };
        if pin < isr_highest {
            Some((pin, self.vector_base.wrapping_add(pin)))
        } else {
            None
        }
    }

    /// Acknowledges the highest-priority unmasked pending pin, moving it from IRR to ISR and
    /// returning its architectural interrupt vector.
    pub fn acknowledge_next(&mut self) -> Option<u8> {
        let (pin, vector) = self.highest_pending()?;
        let bit = 1_u8 << pin;
        self.irr &= !bit;
        self.isr |= bit;
        Some(vector)
    }

    fn write_command(&mut self, val: u8) {
        if (val & 0x10) != 0 {
            // ICW1 starts 2/3/4-byte initialization sequence.
            self.imr = 0;
            self.isr = 0;
            self.irr = 0;
            self.read_isr = false;
            self.single_mode = (val & 0x02) != 0;
            self.icw4_expected = (val & 0x01) != 0;
            self.init_step = InitStep::NeedIcw2;
            return;
        }

        if (val & 0x08) != 0 {
            // OCW3: bit 1..0 = 10 -> read IRR, 11 -> read ISR.
            match val & 0x03 {
                0x02 => self.read_isr = false,
                0x03 => self.read_isr = true,
                _ => {}
            }
            return;
        }

        // OCW2: EOI commands in bits 7..5.
        let op = (val >> 5) & 0x07;
        match op {
            // Non-specific EOI.
            0b001 | 0b101 => {
                if self.isr != 0 {
                    let pin = self.isr.trailing_zeros();
                    self.isr &= !(1_u8 << pin);
                }
            }
            // Specific EOI.
            0b011 | 0b111 => {
                let pin = val & 0x07;
                self.isr &= !(1_u8 << pin);
            }
            _ => {}
        }
    }

    fn write_data(&mut self, val: u8) {
        match self.init_step {
            InitStep::NeedIcw2 => {
                self.vector_base = val & 0xF8;
                self.init_step = if self.single_mode {
                    if self.icw4_expected {
                        InitStep::NeedIcw4
                    } else {
                        InitStep::Ready
                    }
                } else {
                    InitStep::NeedIcw3
                };
            }
            InitStep::NeedIcw3 => {
                self.icw3 = val;
                self.init_step = if self.icw4_expected {
                    InitStep::NeedIcw4
                } else {
                    InitStep::Ready
                };
            }
            InitStep::NeedIcw4 => {
                self.icw4 = val;
                self.init_step = InitStep::Ready;
            }
            InitStep::Ready => {
                // OCW1 sets IMR.
                self.imr = val;
            }
        }
    }
}

impl PortIoDevice for Pic8259Chip {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        match offset {
            0 => u32::from(if self.read_isr { self.isr } else { self.irr }),
            1 => u32::from(self.imr),
            _ => 0xFF,
        }
    }

    fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
        let b = (value & 0xFF) as u8;
        match offset {
            0 => self.write_command(b),
            1 => self.write_data(b),
            _ => {}
        }
    }
}

/// Dual cascaded 8259A PC PIC state (master `IRQ0..7`, slave `IRQ8..15`).
#[derive(Debug, Clone)]
pub struct Pic8259 {
    pub master: Pic8259Chip,
    pub slave: Pic8259Chip,
}

impl Default for Pic8259 {
    fn default() -> Self {
        Self::new()
    }
}

impl Pic8259 {
    pub fn new() -> Self {
        Self {
            master: Pic8259Chip::new(0x08),
            slave: Pic8259Chip::new(0x70),
        }
    }

    pub fn set_irq_line(&mut self, irq: u8, high: bool) {
        if irq < 8 {
            self.master.set_irq_line(irq, high);
        } else if irq < 16 {
            self.slave.set_irq_line(irq - 8, high);
            let slave_active = (self.slave.irr() & !self.slave.imr()) != 0;
            self.master.set_irq_line(2, slave_active);
        }
    }

    pub fn acknowledge_next(&mut self) -> Option<u8> {
        let (pin, vector) = self.master.highest_pending()?;
        if pin == 2 {
            let slave_vec = self.slave.acknowledge_next()?;
            let _ = self.master.acknowledge_next();
            Some(slave_vec)
        } else {
            self.master.acknowledge_next()?;
            Some(vector)
        }
    }
}

/// Master 8259A port range (`0x0020..=0x0021`) adapter for shared [`Pic8259`].
#[derive(Debug, Clone)]
pub struct Pic8259MasterPort(pub Arc<Mutex<Pic8259>>);

impl PortIoDevice for Pic8259MasterPort {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .master
            .port_read(offset, size)
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .master
            .port_write(offset, size, value);
    }
}

/// Slave 8259A port range (`0x00A0..=0x00A1`) adapter for shared [`Pic8259`].
#[derive(Debug, Clone)]
pub struct Pic8259SlavePort(pub Arc<Mutex<Pic8259>>);

impl PortIoDevice for Pic8259SlavePort {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .slave
            .port_read(offset, size)
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .slave
            .port_write(offset, size, value);
    }
}

/// Registers both master (`0x0020..=0x0021`) and slave (`0x00A0..=0x00A1`) 8259A PICs on `bus`.
pub fn register_pic8259(bus: &mut PortIoBus, pic: Arc<Mutex<Pic8259>>) -> Result<(), PortIoError> {
    bus.register(
        PortRange::new(PIC1_BASE_PORT, PIC_PORT_LEN)?,
        Box::new(Pic8259MasterPort(Arc::clone(&pic))),
    )?;
    bus.register(
        PortRange::new(PIC2_BASE_PORT, PIC_PORT_LEN)?,
        Box::new(Pic8259SlavePort(pic)),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icw_sequence_imr_ocw3_and_eoi_work() {
        let mut master = Pic8259Chip::new(0x08);
        // Linux-standard ICW1=0x11, ICW2=0x20, ICW3=0x04, ICW4=0x01, OCW1(IMR)=0xEB (unmask IRQ2, IRQ4).
        master.port_write(0, 1, 0x11);
        master.port_write(1, 1, 0x20);
        master.port_write(1, 1, 0x04);
        master.port_write(1, 1, 0x01);
        master.port_write(1, 1, 0xEF); // bit 4 = 0 (unmasked)

        assert_eq!(master.vector_base(), 0x20);
        assert_eq!(master.imr(), 0xEF);
        assert_eq!(master.port_read(1, 1), 0xEF);

        // Masked pin 0 stays ignored; unmasked pin 4 is acknowledged as 0x24.
        master.set_irq_line(0, true);
        master.set_irq_line(4, true);
        assert_eq!(master.port_read(0, 1), 0x11); // IRR shows pins 0 and 4

        assert_eq!(master.acknowledge_next(), Some(0x24));
        master.port_write(0, 1, 0x0B); // OCW3 read ISR
        assert_eq!(master.port_read(0, 1), 0x10);

        // Non-specific EOI clears pin 4 in ISR.
        master.port_write(0, 1, 0x20);
        assert_eq!(master.port_read(0, 1), 0x00);
    }

    #[test]
    fn cascaded_slave_routes_through_master_irq2() {
        let mut pic = Pic8259::new();
        pic.master.port_write(0, 1, 0x11);
        pic.master.port_write(1, 1, 0x20);
        pic.master.port_write(1, 1, 0x04);
        pic.master.port_write(1, 1, 0x01);
        pic.master.port_write(1, 1, !(1 << 2));

        pic.slave.port_write(0, 1, 0x11);
        pic.slave.port_write(1, 1, 0x28);
        pic.slave.port_write(1, 1, 0x02);
        pic.slave.port_write(1, 1, 0x01);
        pic.slave.port_write(1, 1, !(1 << 6)); // unmask IRQ14 (slave pin 6)

        pic.set_irq_line(14, true);
        assert_eq!(pic.acknowledge_next(), Some(0x2E));
    }
}
