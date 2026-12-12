#![forbid(unsafe_code)]

use std::sync::{Arc, Mutex};

use crate::pio::PortIoDevice;

/// Standard PC MC146818 CMOS / RTC I/O port range (`0x0070..=0x0071`).
pub const CMOS_BASE_PORT: u16 = 0x0070;
pub const CMOS_PORT_LEN: u16 = 2;

const CMOS_REG_SECONDS: usize = 0x00;
const CMOS_REG_MINUTES: usize = 0x02;
const CMOS_REG_HOURS: usize = 0x04;
const CMOS_REG_DAY_OF_WEEK: usize = 0x06;
const CMOS_REG_DAY_OF_MONTH: usize = 0x07;
const CMOS_REG_MONTH: usize = 0x08;
const CMOS_REG_YEAR: usize = 0x09;
const CMOS_REG_STATUS_A: u8 = 0x0A;
const CMOS_REG_STATUS_B: u8 = 0x0B;
const CMOS_REG_STATUS_C: u8 = 0x0C;
const CMOS_REG_STATUS_D: u8 = 0x0D;
const CMOS_REG_CENTURY: usize = 0x32;

/// Minimal `#![forbid(unsafe_code)]` MC146818 CMOS/RTC stub (`0x0070..=0x0071`).
#[derive(Debug, Clone)]
pub struct CmosRtc {
    index: u8,
    nmi_disabled: bool,
    status_a: u8,
    status_b: u8,
    status_c: u8,
    status_d: u8,
    nvram: [u8; 128],
}

impl Default for CmosRtc {
    fn default() -> Self {
        Self::new()
    }
}

impl CmosRtc {
    pub fn new() -> Self {
        let mut nvram = [0_u8; 128];
        // Plausible fixed BCD RTC date: 2026-12-11 12:00:00.
        nvram[CMOS_REG_SECONDS] = 0x00;
        nvram[CMOS_REG_MINUTES] = 0x00;
        nvram[CMOS_REG_HOURS] = 0x12;
        nvram[CMOS_REG_DAY_OF_WEEK] = 0x06;
        nvram[CMOS_REG_DAY_OF_MONTH] = 0x11;
        nvram[CMOS_REG_MONTH] = 0x12;
        nvram[CMOS_REG_YEAR] = 0x26;
        nvram[CMOS_REG_CENTURY] = 0x20;
        Self {
            index: 0,
            nmi_disabled: false,
            // 32.768 kHz divider + 1024 Hz periodic rate; UIP bit 7 always 0.
            status_a: 0x26,
            // 24-hour mode, BCD format.
            status_b: 0x02,
            status_c: 0x00,
            // Valid RAM & Time (VRT = 1).
            status_d: 0x80,
            nvram,
        }
    }

    pub fn selected_register(&self) -> u8 {
        self.index
    }

    pub fn nmi_disabled(&self) -> bool {
        self.nmi_disabled
    }

    fn read_selected(&mut self) -> u8 {
        match self.index {
            CMOS_REG_STATUS_A => self.status_a & 0x7F,
            CMOS_REG_STATUS_B => self.status_b,
            CMOS_REG_STATUS_C => {
                let val = self.status_c;
                self.status_c = 0;
                val
            }
            CMOS_REG_STATUS_D => self.status_d,
            other => self.nvram[usize::from(other & 0x7F)],
        }
    }

    fn write_selected(&mut self, value: u8) {
        match self.index {
            CMOS_REG_STATUS_A => {
                // Bit 7 (UIP) is read-only.
                self.status_a = value & 0x7F;
            }
            CMOS_REG_STATUS_B => {
                self.status_b = value;
            }
            CMOS_REG_STATUS_C | CMOS_REG_STATUS_D => {}
            other => {
                self.nvram[usize::from(other & 0x7F)] = value;
            }
        }
    }
}

impl PortIoDevice for CmosRtc {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        match offset {
            0 => 0xFF,
            1 => u32::from(self.read_selected()),
            _ => 0xFF,
        }
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        if size == 0 {
            return;
        }
        let width = usize::from(size.min(4));
        for byte_idx in 0..width {
            let port_off = offset.saturating_add(byte_idx as u16);
            let b = ((value >> (byte_idx * 8)) & 0xFF) as u8;
            match port_off {
                0 => {
                    self.index = b & 0x7F;
                    self.nmi_disabled = (b & 0x80) != 0;
                }
                1 => self.write_selected(b),
                _ => {}
            }
        }
    }
}

impl PortIoDevice for Arc<Mutex<CmosRtc>> {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        self.lock()
            .unwrap_or_else(|e| e.into_inner())
            .port_read(offset, size)
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        self.lock()
            .unwrap_or_else(|e| e.into_inner())
            .port_write(offset, size, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmos_reports_valid_rtc_and_tracks_nmi_disable_bit() {
        let mut cmos = CmosRtc::new();

        // Status A UIP bit is clear (no spin wait during kernel RTC probe).
        cmos.port_write(0, 1, u32::from(CMOS_REG_STATUS_A) | 0x80);
        assert!(cmos.nmi_disabled());
        assert_eq!(cmos.selected_register(), CMOS_REG_STATUS_A);
        assert_eq!(cmos.port_read(1, 1) & 0x80, 0);

        // Status D reports VRT (valid RAM and time).
        cmos.port_write(0, 1, u32::from(CMOS_REG_STATUS_D));
        assert!(!cmos.nmi_disabled());
        assert_eq!(cmos.port_read(1, 1), 0x80);

        // Date registers report plausible BCD values.
        cmos.port_write(0, 1, CMOS_REG_YEAR as u32);
        assert_eq!(cmos.port_read(1, 1), 0x26);
        cmos.port_write(0, 1, CMOS_REG_CENTURY as u32);
        assert_eq!(cmos.port_read(1, 1), 0x20);

        // NVRAM write/read round-trip.
        cmos.port_write(0, 1, 0x0F);
        cmos.port_write(1, 1, 0x05);
        assert_eq!(cmos.port_read(1, 1), 0x05);
    }
}
