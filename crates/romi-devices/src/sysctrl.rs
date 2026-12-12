#![forbid(unsafe_code)]

use std::sync::{Arc, Mutex};

use crate::pio::PortIoDevice;
use crate::pit::Pit8254;

/// PC System Control Port B (`0x0061`: PIT Ch2 gate bit 0, speaker bit 1, refresh bit 4, OUT2 bit 5).
pub const SYSTEM_CONTROL_B_PORT: u16 = 0x0061;
/// PS/2 System Control Port A (`0x0092`: A20 gate bit 1 and fast reset bit 0).
pub const PORT92_FAST_RESET_PORT: u16 = 0x0092;

/// `#![forbid(unsafe_code)]` System Control Port B (`0x0061`) wired to [`Pit8254`] Channel 2.
#[derive(Debug, Clone)]
pub struct SystemControlPortB {
    pit: Arc<Mutex<Pit8254>>,
    control_bits: u8,
}

impl SystemControlPortB {
    /// Creates port `0x0061` bound to `pit`, reading real-time clock state lazily via `Pit8254`.
    pub fn new(pit: Arc<Mutex<Pit8254>>) -> Self {
        Self {
            pit,
            control_bits: 0,
        }
    }
}

impl PortIoDevice for SystemControlPortB {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        if offset != 0 {
            return 0xFF;
        }
        let mut pit = self.pit.lock().unwrap_or_else(|e| e.into_inner());
        let refresh_bit = if pit.refresh_bit() { 0x10_u8 } else { 0x00_u8 };
        let out2_bit = if pit.channel_out(2) == Some(true) {
            0x20_u8
        } else {
            0x00_u8
        };
        u32::from((self.control_bits & 0x03) | refresh_bit | out2_bit)
    }

    fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
        if offset != 0 {
            return;
        }
        let b = (value & 0xFF) as u8;
        self.control_bits = b & 0x0F;
        let gate2 = (b & 0x01) != 0;
        self.pit
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_channel2_gate(gate2);
    }
}

/// System Control Port A (`0x0092`: fast A20 gate and CPU reset).
#[derive(Debug)]
pub struct FastA20ResetPort92 {
    reg: u8,
    reset_requested: bool,
}

impl Default for FastA20ResetPort92 {
    fn default() -> Self {
        Self::new()
    }
}

impl FastA20ResetPort92 {
    pub fn new() -> Self {
        Self {
            // Bit 1 (alternate A20 gate) active.
            reg: 0x02,
            reset_requested: false,
        }
    }

    pub fn take_reset_requested(&mut self) -> bool {
        let was = self.reset_requested;
        self.reset_requested = false;
        was
    }
}

impl PortIoDevice for FastA20ResetPort92 {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        if offset == 0 {
            u32::from(self.reg & !0x01)
        } else {
            0xFF
        }
    }

    fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
        if offset != 0 {
            return;
        }
        let b = (value & 0xFF) as u8;
        if (b & 0x01) != 0 {
            self.reset_requested = true;
        }
        self.reg = b & !0x01;
    }
}

impl PortIoDevice for Arc<Mutex<FastA20ResetPort92>> {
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
    use crate::pio::{PortIoBus, PortRange};
    use crate::pit::{FakePitClock, PitClock, PIT_REFRESH_HALF_PERIOD_TICKS};

    #[test]
    fn port61_gates_pit_channel2_reflects_out2_bit5_and_toggles_refresh_bit4() {
        let clock = Arc::new(FakePitClock::new(0));
        let pit = Arc::new(Mutex::new(Pit8254::with_clock(
            Arc::clone(&clock) as Arc<dyn PitClock>
        )));
        let mut bus = PortIoBus::new();
        bus.register(
            PortRange::new(0x0040, 4).unwrap(),
            Box::new(Arc::clone(&pit)),
        )
        .unwrap();
        bus.register(
            PortRange::new(SYSTEM_CONTROL_B_PORT, 1).unwrap(),
            Box::new(SystemControlPortB::new(Arc::clone(&pit))),
        )
        .unwrap();

        // Program PIT Channel 2 Mode 0 with divisor 200, then enable gate + speaker via port 0x61.
        bus.write(0x0043, 1, 0xB0);
        bus.write(0x0042, 1, 200);
        bus.write(0x0042, 1, 0);
        bus.write(SYSTEM_CONTROL_B_PORT, 1, 0x03);

        // At t = 0: bit 0 (gate) = 1, bit 1 (speaker) = 1, bit 4 (refresh) = 0, bit 5 (OUT2) = 0.
        assert_eq!(bus.read(SYSTEM_CONTROL_B_PORT, 1) & 0x33, 0x03);

        // After ~15 us (18 PIT ticks), bit 4 (refresh) toggles to 1 while OUT2 stays 0.
        clock.advance_ticks(PIT_REFRESH_HALF_PERIOD_TICKS);
        assert_eq!(bus.read(SYSTEM_CONTROL_B_PORT, 1) & 0x33, 0x13);

        // After another 18 ticks, bit 4 toggles back to 0.
        clock.advance_ticks(PIT_REFRESH_HALF_PERIOD_TICKS);
        assert_eq!(bus.read(SYSTEM_CONTROL_B_PORT, 1) & 0x33, 0x03);

        // Reach terminal count (200 total ticks -> +164 ticks) and observe bit 5 OUT2 high.
        clock.advance_ticks(200 - 2 * PIT_REFRESH_HALF_PERIOD_TICKS);
        assert_eq!(bus.read(SYSTEM_CONTROL_B_PORT, 1) & 0x23, 0x23);
    }

    #[test]
    fn port92_fast_reset_signals_reset_requested() {
        let port92 = Arc::new(Mutex::new(FastA20ResetPort92::new()));
        let mut bus = PortIoBus::new();
        bus.register(
            PortRange::new(PORT92_FAST_RESET_PORT, 1).unwrap(),
            Box::new(Arc::clone(&port92)),
        )
        .unwrap();

        assert_eq!(bus.read(PORT92_FAST_RESET_PORT, 1), 0x02);
        bus.write(PORT92_FAST_RESET_PORT, 1, 0x03);
        assert!(port92.lock().unwrap().take_reset_requested());
    }
}
