#![forbid(unsafe_code)]

use std::sync::{Arc, Mutex};

use crate::pio::PortIoDevice;

/// Standard PC 8254 PIT port range (`0x0040..=0x0043`).
pub const PIT_BASE_PORT: u16 = 0x0040;
pub const PIT_PORT_LEN: u16 = 4;
/// Canonical 8254 input oscillator frequency in Hz (~1.193182 MHz).
pub const PIT_FREQUENCY_HZ: u64 = 1_193_182;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitAccessMode {
    Latch,
    LoByte,
    HiByte,
    LoHiByte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitMode {
    /// Mode 0: Interrupt on terminal count (one-shot rising OUT edge).
    InterruptOnTerminalCount = 0,
    /// Mode 1: Hardware re-triggerable one-shot.
    HardwareOneShot = 1,
    /// Mode 2: Periodic rate generator (periodic IRQ0 pulses).
    RateGenerator = 2,
    /// Mode 3: Periodic square wave generator.
    SquareWave = 3,
    /// Mode 4: Software triggered strobe.
    SoftwareStrobe = 4,
    /// Mode 5: Hardware triggered strobe.
    HardwareStrobe = 5,
}

#[derive(Debug, Clone)]
struct PitChannel {
    reload: u16,
    count: u32,
    mode: PitMode,
    access: PitAccessMode,
    bcd: bool,
    out: bool,
    armed: bool,
    gate: bool,
    write_msb_next: bool,
    write_lo_buf: u8,
    read_msb_next: bool,
    latched_value: Option<u16>,
}

impl Default for PitChannel {
    fn default() -> Self {
        Self {
            reload: 0,
            count: 65_536,
            mode: PitMode::RateGenerator,
            access: PitAccessMode::LoHiByte,
            bcd: false,
            out: false,
            armed: false,
            gate: true,
            write_msb_next: false,
            write_lo_buf: 0,
            read_msb_next: false,
            latched_value: None,
        }
    }
}

impl PitChannel {
    fn effective_reload(&self) -> u32 {
        if self.bcd {
            let d0 = u32::from(self.reload & 0x0F).min(9);
            let d1 = u32::from((self.reload >> 4) & 0x0F).min(9);
            let d2 = u32::from((self.reload >> 8) & 0x0F).min(9);
            let d3 = u32::from((self.reload >> 12) & 0x0F).min(9);
            let val = d0 + d1 * 10 + d2 * 100 + d3 * 1000;
            if val == 0 {
                10_000
            } else {
                val
            }
        } else if self.reload == 0 {
            65_536
        } else {
            u32::from(self.reload)
        }
    }

    fn count_as_u16(&self) -> u16 {
        if self.bcd {
            let v = self.count % 10_000;
            let d0 = (v % 10) as u16;
            let d1 = ((v / 10) % 10) as u16;
            let d2 = ((v / 100) % 10) as u16;
            let d3 = ((v / 1000) % 10) as u16;
            d0 | (d1 << 4) | (d2 << 8) | (d3 << 12)
        } else {
            (self.count & 0xFFFF) as u16
        }
    }

    fn set_gate(&mut self, high: bool) {
        let rising = !self.gate && high;
        self.gate = high;
        if !high && matches!(self.mode, PitMode::RateGenerator | PitMode::SquareWave) {
            self.out = true;
        }
        if rising && self.armed {
            match self.mode {
                PitMode::RateGenerator | PitMode::SquareWave => {
                    self.count = self.effective_reload();
                }
                PitMode::HardwareOneShot => {
                    self.count = self.effective_reload();
                    self.out = false;
                }
                PitMode::HardwareStrobe => {
                    self.count = self.effective_reload();
                }
                PitMode::InterruptOnTerminalCount | PitMode::SoftwareStrobe => {}
            }
        }
    }

    fn configure(&mut self, access: PitAccessMode, mode: PitMode, bcd: bool) {
        if access == PitAccessMode::Latch {
            if self.latched_value.is_none() {
                self.latched_value = Some(self.count_as_u16());
                self.read_msb_next = false;
            }
            return;
        }
        self.access = access;
        self.mode = mode;
        self.bcd = bcd;
        self.write_msb_next = false;
        self.read_msb_next = false;
        self.latched_value = None;
        self.armed = false;
        self.out = !matches!(mode, PitMode::InterruptOnTerminalCount);
    }

    fn write_data(&mut self, byte: u8) {
        match self.access {
            PitAccessMode::LoByte => {
                self.reload = u16::from(byte);
                self.load_counter();
            }
            PitAccessMode::HiByte => {
                self.reload = u16::from(byte) << 8;
                self.load_counter();
            }
            PitAccessMode::LoHiByte | PitAccessMode::Latch => {
                if !self.write_msb_next {
                    self.write_lo_buf = byte;
                    self.write_msb_next = true;
                    if self.mode == PitMode::InterruptOnTerminalCount {
                        self.out = false;
                    }
                } else {
                    self.reload = u16::from_le_bytes([self.write_lo_buf, byte]);
                    self.write_msb_next = false;
                    self.load_counter();
                }
            }
        }
    }

    fn load_counter(&mut self) {
        self.count = self.effective_reload();
        self.armed = true;
        self.out = self.mode != PitMode::InterruptOnTerminalCount;
    }

    fn read_data(&mut self) -> u8 {
        let val = self.latched_value.unwrap_or_else(|| self.count_as_u16());
        let [lo, hi] = val.to_le_bytes();
        match self.access {
            PitAccessMode::LoByte => {
                self.latched_value = None;
                lo
            }
            PitAccessMode::HiByte => {
                self.latched_value = None;
                hi
            }
            PitAccessMode::LoHiByte | PitAccessMode::Latch => {
                if !self.read_msb_next {
                    self.read_msb_next = true;
                    lo
                } else {
                    self.read_msb_next = false;
                    self.latched_value = None;
                    hi
                }
            }
        }
    }

    /// Advances channel by `ticks` input oscillator cycles and returns rising-edge IRQ count.
    fn advance_ticks(&mut self, mut ticks: u64) -> u64 {
        if !self.armed || !self.gate || ticks == 0 {
            return 0;
        }
        let mut rising_edges = 0_u64;
        let reload = u64::from(self.effective_reload().max(1));

        match self.mode {
            PitMode::InterruptOnTerminalCount => {
                let rem = u64::from(self.count);
                if rem > 0 {
                    if ticks >= rem {
                        self.count = 0;
                        if !self.out {
                            self.out = true;
                            rising_edges += 1;
                        }
                    } else {
                        self.count -= ticks as u32;
                    }
                }
            }
            PitMode::RateGenerator | PitMode::SquareWave => {
                let mut rem = u64::from(self.count.max(1));
                if ticks >= rem {
                    ticks -= rem;
                    rising_edges += 1 + (ticks / reload);
                    let leftover = ticks % reload;
                    rem = reload - leftover;
                } else {
                    rem -= ticks;
                }
                self.count = rem as u32;
                self.out = match self.mode {
                    PitMode::SquareWave => rem > reload / 2,
                    _ => true,
                };
            }
            PitMode::HardwareOneShot | PitMode::SoftwareStrobe | PitMode::HardwareStrobe => {
                let rem = u64::from(self.count);
                if ticks >= rem {
                    self.count = reload as u32;
                    self.armed = false;
                    if !self.out {
                        self.out = true;
                        rising_edges += 1;
                    }
                } else {
                    self.count -= ticks as u32;
                }
            }
        }
        rising_edges
    }
}

/// Shared `#![forbid(unsafe_code)]` Intel 8254 PIT model (`0x0040..=0x0043`).
#[derive(Debug)]
pub struct Pit8254 {
    channels: [PitChannel; 3],
}

impl Default for Pit8254 {
    fn default() -> Self {
        Self::new()
    }
}

impl Pit8254 {
    pub fn new() -> Self {
        let mut channels = [
            PitChannel::default(),
            PitChannel::default(),
            PitChannel::default(),
        ];
        // On PC hardware, Channel 2 GATE is wired to System Control Port B (0x61) bit 0, reset low.
        channels[2].gate = false;
        Self { channels }
    }

    /// Returns the programmed reload register (`0` represents 65536 cycles) for `channel` (`0..=2`).
    pub fn channel_reload(&self, channel: usize) -> Option<u16> {
        self.channels.get(channel).map(|c| c.reload)
    }

    /// Returns the current down-counter value for `channel` (`0..=2`).
    pub fn channel_count(&self, channel: usize) -> Option<u32> {
        self.channels.get(channel).map(|c| c.count)
    }

    /// Returns the current OUT pin state for `channel` (`0..=2`).
    pub fn channel_out(&self, channel: usize) -> Option<bool> {
        self.channels.get(channel).map(|c| c.out)
    }

    /// Returns whether Channel 2 GATE (controlled by port `0x0061` bit 0) is currently high.
    pub fn channel2_gate(&self) -> bool {
        self.channels[2].gate
    }

    /// Sets Channel 2 GATE (wired to System Control Port B bit 0).
    pub fn set_channel2_gate(&mut self, high: bool) {
        self.channels[2].set_gate(high);
    }

    /// Advances Channel 0 (and other gated armed channels) by `ticks` 1.193182 MHz PIT cycles,
    /// returning the number of IRQ0 rising edges generated by Channel 0.
    pub fn advance_ticks(&mut self, ticks: u64) -> u64 {
        let irq0_edges = self.channels[0].advance_ticks(ticks);
        let _ = self.channels[1].advance_ticks(ticks);
        let _ = self.channels[2].advance_ticks(ticks);
        irq0_edges
    }

    fn write_control(&mut self, cmd: u8) {
        let channel_sel = (cmd >> 6) & 0x03;
        if channel_sel == 3 {
            // Read-back command: latch count for selected channels (bits 1,2,3 -> ch 0,1,2).
            if (cmd & 0x20) == 0 {
                for (ch_idx, ch) in self.channels.iter_mut().enumerate() {
                    if (cmd & (1 << (ch_idx + 1))) != 0 && ch.latched_value.is_none() {
                        ch.latched_value = Some(ch.count_as_u16());
                        ch.read_msb_next = false;
                    }
                }
            }
            return;
        }

        let access = match (cmd >> 4) & 0x03 {
            0 => PitAccessMode::Latch,
            1 => PitAccessMode::LoByte,
            2 => PitAccessMode::HiByte,
            _ => PitAccessMode::LoHiByte,
        };
        let raw_mode = (cmd >> 1) & 0x07;
        let mode = match raw_mode {
            0 => PitMode::InterruptOnTerminalCount,
            1 => PitMode::HardwareOneShot,
            2 | 6 => PitMode::RateGenerator,
            3 | 7 => PitMode::SquareWave,
            4 => PitMode::SoftwareStrobe,
            _ => PitMode::HardwareStrobe,
        };
        let bcd = (cmd & 1) != 0;
        self.channels[usize::from(channel_sel)].configure(access, mode, bcd);
    }
}

impl PortIoDevice for Pit8254 {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        let width = usize::from(size.min(4));
        let mut acc = 0_u32;
        for byte_idx in 0..width {
            let port_off = offset.saturating_add(byte_idx as u16);
            let b = match port_off {
                0..=2 => self.channels[usize::from(port_off)].read_data(),
                _ => 0xFF,
            };
            acc |= u32::from(b) << (byte_idx * 8);
        }
        acc
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        let width = usize::from(size.min(4));
        for byte_idx in 0..width {
            let port_off = offset.saturating_add(byte_idx as u16);
            let b = ((value >> (byte_idx * 8)) & 0xFF) as u8;
            match port_off {
                0..=2 => self.channels[usize::from(port_off)].write_data(b),
                3 => self.write_control(b),
                _ => {}
            }
        }
    }
}

impl PortIoDevice for Arc<Mutex<Pit8254>> {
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
    fn mode2_rate_generator_fires_periodic_irq0_edges_and_latches_count() {
        let mut pit = Pit8254::new();
        // Channel 0, Lo+Hi byte (0x30), Mode 2 (0x04), Binary -> 0x34.
        pit.port_write(3, 1, 0x34);
        pit.port_write(0, 1, 1193 & 0xFF);
        pit.port_write(0, 1, 1193 >> 8);
        assert_eq!(pit.channel_reload(0), Some(1193));
        assert_eq!(pit.channel_count(0), Some(1193));

        assert_eq!(pit.advance_ticks(500), 0);
        assert_eq!(pit.channel_count(0), Some(693));

        // Latch command on channel 0 reads frozen counter while timer keeps running.
        pit.port_write(3, 1, 0x00);
        let lo = pit.port_read(0, 1) as u8;
        let hi = pit.port_read(0, 1) as u8;
        assert_eq!(u16::from_le_bytes([lo, hi]), 693);

        assert_eq!(pit.advance_ticks(693), 1);
        assert_eq!(pit.channel_count(0), Some(1193));
        assert_eq!(pit.advance_ticks(1193 * 3), 3);
    }

    #[test]
    fn mode0_terminal_count_fires_once_and_zero_reload_means_65536() {
        let mut pit = Pit8254::new();
        // Channel 0, Lo+Hi byte, Mode 0 -> 0x30.
        pit.port_write(3, 1, 0x30);
        pit.port_write(0, 1, 0x00);
        assert_eq!(pit.channel_out(0), Some(false));
        pit.port_write(0, 1, 0x00);
        assert_eq!(pit.channel_count(0), Some(65_536));

        assert_eq!(pit.advance_ticks(65_535), 0);
        assert_eq!(pit.channel_out(0), Some(false));

        assert_eq!(pit.advance_ticks(1), 1);
        assert_eq!(pit.channel_out(0), Some(true));
        assert_eq!(pit.advance_ticks(1_000), 0);
    }

    #[test]
    fn mode3_square_wave_and_bcd_countdown_work() {
        let mut pit = Pit8254::new();
        // Channel 0, Lo+Hi, Mode 3, Binary -> 0x36, divisor 100.
        pit.port_write(3, 1, 0x36);
        pit.port_write(0, 1, 100);
        pit.port_write(0, 1, 0);
        assert_eq!(pit.channel_out(0), Some(true));
        assert_eq!(pit.advance_ticks(60), 0);
        assert_eq!(pit.channel_out(0), Some(false));
        assert_eq!(pit.advance_ticks(40), 1);
        assert_eq!(pit.channel_out(0), Some(true));

        // Channel 0, Lo byte only, Mode 2, BCD -> 0x15, reload 0x25 (= 25 decimal ticks).
        pit.port_write(3, 1, 0x15);
        pit.port_write(0, 1, 0x25);
        assert_eq!(pit.channel_count(0), Some(25));
        assert_eq!(pit.advance_ticks(13), 0);
        assert_eq!(pit.port_read(0, 1), 0x12);
        assert_eq!(pit.advance_ticks(12), 1);
    }

    #[test]
    fn channel2_respects_gate_before_counting_mode0_terminal_count() {
        let mut pit = Pit8254::new();
        assert!(!pit.channel2_gate());

        // Channel 2, Lo+Hi, Mode 0 -> 0xB0, divisor 500.
        pit.port_write(3, 1, 0xB0);
        pit.port_write(2, 1, 500 & 0xFF);
        pit.port_write(2, 1, 500 >> 8);
        assert_eq!(pit.channel_out(2), Some(false));

        // With gate low, advancing ticks does not count down Channel 2.
        let _ = pit.advance_ticks(1_000);
        assert_eq!(pit.channel_count(2), Some(500));
        assert_eq!(pit.channel_out(2), Some(false));

        // Raising gate lets Channel 2 count down to terminal count and drive OUT2 high.
        pit.set_channel2_gate(true);
        let _ = pit.advance_ticks(499);
        assert_eq!(pit.channel_out(2), Some(false));
        let _ = pit.advance_ticks(1);
        assert_eq!(pit.channel_out(2), Some(true));
    }
}
