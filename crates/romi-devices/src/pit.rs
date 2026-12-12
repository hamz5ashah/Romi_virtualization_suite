#![forbid(unsafe_code)]

use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::pio::PortIoDevice;

/// Standard PC 8254 PIT port range (`0x0040..=0x0043`).
pub const PIT_BASE_PORT: u16 = 0x0040;
pub const PIT_PORT_LEN: u16 = 4;
/// Canonical 8254 input oscillator frequency in Hz (~1.193182 MHz).
pub const PIT_FREQUENCY_HZ: u64 = 1_193_182;
/// Port `0x0061` bit 4 refresh toggle half-period (~15.086 microseconds = 18 PIT ticks).
pub const PIT_REFRESH_HALF_PERIOD_TICKS: u64 = 18;

/// Monotonic oscillator source driving [`Pit8254`] channels in PIT ticks (`1_193_182 Hz`).
pub trait PitClock: Send + Sync + Debug {
    /// Returns monotonic elapsed PIT input ticks since clock creation.
    fn now_ticks(&self) -> u64;
}

/// Production [`PitClock`] backed by [`Instant`] scaled to `1_193_182 Hz`.
#[derive(Debug)]
pub struct InstantPitClock {
    start: Instant,
}

impl Default for InstantPitClock {
    fn default() -> Self {
        Self::new()
    }
}

impl InstantPitClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl PitClock for InstantPitClock {
    fn now_ticks(&self) -> u64 {
        let elapsed_ns = self.start.elapsed().as_nanos();
        u64::try_from((elapsed_ns * u128::from(PIT_FREQUENCY_HZ)) / 1_000_000_000)
            .unwrap_or(u64::MAX)
    }
}

/// Deterministic test [`PitClock`] advanced explicitly by ticks or [`Duration`].
#[derive(Debug, Default)]
pub struct FakePitClock {
    nanos: AtomicU64,
    extra_ticks: AtomicU64,
}

impl FakePitClock {
    pub fn new(initial_ticks: u64) -> Self {
        Self {
            nanos: AtomicU64::new(0),
            extra_ticks: AtomicU64::new(initial_ticks),
        }
    }

    pub fn advance_ticks(&self, ticks: u64) {
        self.extra_ticks.fetch_add(ticks, Ordering::SeqCst);
    }

    pub fn advance_duration(&self, duration: Duration) {
        let add_ns = u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX);
        self.nanos.fetch_add(add_ns, Ordering::SeqCst);
    }
}

impl PitClock for FakePitClock {
    fn now_ticks(&self) -> u64 {
        let ns = u128::from(self.nanos.load(Ordering::SeqCst));
        let from_ns =
            u64::try_from((ns * u128::from(PIT_FREQUENCY_HZ)) / 1_000_000_000).unwrap_or(u64::MAX);
        from_ns.saturating_add(self.extra_ticks.load(Ordering::SeqCst))
    }
}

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
    latched_status: Option<u8>,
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
            latched_status: None,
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

    fn status_byte(&self) -> u8 {
        let out_bit = if self.out { 0x80 } else { 0x00 };
        let null_count_bit = if self.armed { 0x00 } else { 0x40 };
        let rw_bits = match self.access {
            PitAccessMode::Latch => 0x00,
            PitAccessMode::LoByte => 0x10,
            PitAccessMode::HiByte => 0x20,
            PitAccessMode::LoHiByte => 0x30,
        };
        let mode_bits = (self.mode as u8 & 0x07) << 1;
        let bcd_bit = u8::from(self.bcd);
        out_bit | null_count_bit | rw_bits | mode_bits | bcd_bit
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
        self.latched_status = None;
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
        if let Some(status) = self.latched_status.take() {
            return status;
        }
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

    fn next_rising_edge_ticks(&self) -> Option<u64> {
        if !self.armed || !self.gate {
            return None;
        }
        match self.mode {
            PitMode::InterruptOnTerminalCount => {
                if self.out || self.count == 0 {
                    None
                } else {
                    Some(u64::from(self.count))
                }
            }
            PitMode::RateGenerator | PitMode::SquareWave => Some(u64::from(self.count.max(1))),
            PitMode::HardwareOneShot | PitMode::SoftwareStrobe | PitMode::HardwareStrobe => {
                if self.out {
                    None
                } else {
                    Some(u64::from(self.count.max(1)))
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

/// Shared `#![forbid(unsafe_code)]` Intel 8254 PIT model (`0x0040..=0x0043`) driven lazily
/// by a [`PitClock`].
#[derive(Debug)]
pub struct Pit8254 {
    clock: Arc<dyn PitClock>,
    last_sync_ticks: u64,
    pending_irq0_edges: u64,
    irq0_epoch: Arc<AtomicU64>,
    irq0_waker: Option<(Arc<Mutex<()>>, Arc<Condvar>)>,
    channels: [PitChannel; 3],
}

impl Default for Pit8254 {
    fn default() -> Self {
        Self::new()
    }
}

impl Pit8254 {
    pub fn new() -> Self {
        Self::with_clock(Arc::new(InstantPitClock::new()))
    }

    pub fn with_clock(clock: Arc<dyn PitClock>) -> Self {
        let mut channels = [
            PitChannel::default(),
            PitChannel::default(),
            PitChannel::default(),
        ];
        // On PC hardware, Channel 2 GATE is wired to System Control Port B (0x61) bit 0, reset low.
        channels[2].gate = false;
        let last_sync_ticks = clock.now_ticks();
        Self {
            clock,
            last_sync_ticks,
            pending_irq0_edges: 0,
            irq0_epoch: Arc::new(AtomicU64::new(0)),
            irq0_waker: None,
            channels,
        }
    }

    pub fn irq0_epoch(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.irq0_epoch)
    }

    pub fn set_irq0_waker(&mut self, waker: Option<(Arc<Mutex<()>>, Arc<Condvar>)>) {
        self.irq0_waker = waker;
    }

    fn notify_irq0_reprogrammed(&self) {
        self.irq0_epoch.fetch_add(1, Ordering::SeqCst);
        if let Some((ref lock, ref waker)) = self.irq0_waker {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            waker.notify_all();
        }
    }

    /// Synchronizes all PIT channels with elapsed [`PitClock`] ticks and returns current tick count.
    pub fn sync_to_clock(&mut self) -> u64 {
        let now = self.clock.now_ticks();
        let delta = now.saturating_sub(self.last_sync_ticks);
        self.last_sync_ticks = now;
        if delta > 0 {
            let edges = self.advance_channels(delta);
            self.pending_irq0_edges = self.pending_irq0_edges.saturating_add(edges);
        }
        now
    }

    /// Drains any Channel 0 rising edges accumulated while synchronizing against [`PitClock`].
    pub fn take_pending_irq0_edges(&mut self) -> u64 {
        let _ = self.sync_to_clock();
        let edges = self.pending_irq0_edges;
        self.pending_irq0_edges = 0;
        edges
    }

    /// Returns the wall-clock wait until Channel 0's next IRQ0 rising edge, or `None` if disarmed/halted.
    pub fn next_irq0_delay(&mut self) -> Option<Duration> {
        let _ = self.sync_to_clock();
        let rem_ticks = self.channels[0].next_rising_edge_ticks()?;
        let ns = (u128::from(rem_ticks) * 1_000_000_000).div_ceil(u128::from(PIT_FREQUENCY_HZ));
        Some(Duration::from_nanos(u64::try_from(ns).unwrap_or(u64::MAX)))
    }

    /// Returns the ~15 us port `0x0061` bit 4 refresh toggle derived lazily from [`PitClock`].
    pub fn refresh_bit(&mut self) -> bool {
        let now = self.sync_to_clock();
        ((now / PIT_REFRESH_HALF_PERIOD_TICKS) & 1) != 0
    }

    /// Returns the programmed reload register (`0` represents 65536 cycles) for `channel` (`0..=2`).
    pub fn channel_reload(&self, channel: usize) -> Option<u16> {
        self.channels.get(channel).map(|c| c.reload)
    }

    /// Returns the programmed mode for `channel` (`0..=2`).
    pub fn channel_mode(&self, channel: usize) -> Option<PitMode> {
        self.channels.get(channel).map(|c| c.mode)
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

    /// Sets Channel 2 GATE (wired to System Control Port B bit 0) after syncing to clock.
    pub fn set_channel2_gate(&mut self, high: bool) {
        let _ = self.sync_to_clock();
        self.channels[2].set_gate(high);
    }

    fn advance_channels(&mut self, ticks: u64) -> u64 {
        let irq0_edges = self.channels[0].advance_ticks(ticks);
        let _ = self.channels[1].advance_ticks(ticks);
        let _ = self.channels[2].advance_ticks(ticks);
        irq0_edges
    }

    /// Advances Channel 0 (and other gated armed channels) by `ticks` 1.193182 MHz PIT cycles,
    /// returning the number of IRQ0 rising edges generated by Channel 0.
    pub fn advance_ticks(&mut self, ticks: u64) -> u64 {
        self.advance_channels(ticks)
    }

    fn write_control(&mut self, cmd: u8) -> bool {
        let channel_sel = (cmd >> 6) & 0x03;
        if channel_sel == 3 {
            // Read-back command: bit 5 = /COUNT, bit 4 = /STATUS, bits 1..=3 = channels 0..=2.
            let latch_count = (cmd & 0x20) == 0;
            let latch_status = (cmd & 0x10) == 0;
            for (ch_idx, ch) in self.channels.iter_mut().enumerate() {
                if (cmd & (1 << (ch_idx + 1))) != 0 {
                    if latch_status && ch.latched_status.is_none() {
                        ch.latched_status = Some(ch.status_byte());
                    }
                    if latch_count && ch.latched_value.is_none() {
                        ch.latched_value = Some(ch.count_as_u16());
                        ch.read_msb_next = false;
                    }
                }
            }
            return false;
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
        channel_sel == 0 && access != PitAccessMode::Latch
    }
}

impl PortIoDevice for Pit8254 {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        let _ = self.sync_to_clock();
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
        let _ = self.sync_to_clock();
        let width = usize::from(size.min(4));
        let mut notify_ch0 = false;
        for byte_idx in 0..width {
            let port_off = offset.saturating_add(byte_idx as u16);
            let b = ((value >> (byte_idx * 8)) & 0xFF) as u8;
            match port_off {
                0..=2 => {
                    self.channels[usize::from(port_off)].write_data(b);
                    if port_off == 0 {
                        notify_ch0 = true;
                    }
                }
                3 => {
                    if self.write_control(b) {
                        notify_ch0 = true;
                    }
                }
                _ => {}
            }
        }
        if notify_ch0 {
            self.notify_irq0_reprogrammed();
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
    fn mode2_rate_generator_fires_periodic_irq0_edges_and_latches_count_with_clock() {
        let clock = Arc::new(FakePitClock::new(0));
        let mut pit = Pit8254::with_clock(Arc::clone(&clock) as Arc<dyn PitClock>);
        // Channel 0, Lo+Hi byte (0x30), Mode 2 (0x04), Binary -> 0x34.
        pit.port_write(3, 1, 0x34);
        pit.port_write(0, 1, 1193 & 0xFF);
        pit.port_write(0, 1, 1193 >> 8);
        assert_eq!(pit.channel_reload(0), Some(1193));
        assert_eq!(pit.channel_count(0), Some(1193));
        assert_eq!(pit.channel_mode(0), Some(PitMode::RateGenerator));

        clock.advance_ticks(500);
        // Latch command on channel 0 syncs clock lazily and freezes 693 while timer keeps running.
        pit.port_write(3, 1, 0x00);
        clock.advance_ticks(100);
        let lo = pit.port_read(0, 1) as u8;
        let hi = pit.port_read(0, 1) as u8;
        assert_eq!(u16::from_le_bytes([lo, hi]), 693);
        // Unlatched read after latch completes observes the advanced counter (1193 - 600 = 593).
        assert_eq!(pit.channel_count(0), Some(593));
        assert_eq!(pit.take_pending_irq0_edges(), 0);

        clock.advance_ticks(593);
        assert_eq!(pit.take_pending_irq0_edges(), 1);
        assert_eq!(pit.channel_count(0), Some(1193));

        clock.advance_ticks(1193 * 3);
        assert_eq!(pit.take_pending_irq0_edges(), 3);
    }

    #[test]
    fn mode0_terminal_count_fires_once_and_zero_reload_means_65536() {
        let clock = Arc::new(FakePitClock::new(0));
        let mut pit = Pit8254::with_clock(Arc::clone(&clock) as Arc<dyn PitClock>);
        // Channel 0, Lo+Hi byte, Mode 0 -> 0x30.
        pit.port_write(3, 1, 0x30);
        pit.port_write(0, 1, 0x00);
        assert_eq!(pit.channel_out(0), Some(false));
        pit.port_write(0, 1, 0x00);
        assert_eq!(pit.channel_count(0), Some(65_536));

        clock.advance_ticks(65_535);
        assert_eq!(pit.take_pending_irq0_edges(), 0);
        assert_eq!(pit.channel_out(0), Some(false));

        clock.advance_ticks(1);
        assert_eq!(pit.take_pending_irq0_edges(), 1);
        assert_eq!(pit.channel_out(0), Some(true));

        clock.advance_ticks(1_000);
        assert_eq!(pit.take_pending_irq0_edges(), 0);
        assert!(pit.next_irq0_delay().is_none());
    }

    #[test]
    fn mode3_square_wave_and_bcd_countdown_work() {
        let clock = Arc::new(FakePitClock::new(0));
        let mut pit = Pit8254::with_clock(Arc::clone(&clock) as Arc<dyn PitClock>);
        // Channel 0, Lo+Hi, Mode 3, Binary -> 0x36, divisor 100.
        pit.port_write(3, 1, 0x36);
        pit.port_write(0, 1, 100);
        pit.port_write(0, 1, 0);
        assert_eq!(pit.channel_out(0), Some(true));

        clock.advance_ticks(60);
        assert_eq!(pit.take_pending_irq0_edges(), 0);
        assert_eq!(pit.channel_out(0), Some(false));

        clock.advance_ticks(40);
        assert_eq!(pit.take_pending_irq0_edges(), 1);
        assert_eq!(pit.channel_out(0), Some(true));

        // Channel 0, Lo byte only, Mode 2, BCD -> 0x15, reload 0x25 (= 25 decimal ticks).
        pit.port_write(3, 1, 0x15);
        pit.port_write(0, 1, 0x25);
        assert_eq!(pit.channel_count(0), Some(25));
        clock.advance_ticks(13);
        assert_eq!(pit.port_read(0, 1), 0x12);
        clock.advance_ticks(12);
        assert_eq!(pit.take_pending_irq0_edges(), 1);
    }

    #[test]
    fn channel2_respects_gate_and_lazy_word_reads_and_readback_status() {
        let clock = Arc::new(FakePitClock::new(0));
        let mut pit = Pit8254::with_clock(Arc::clone(&clock) as Arc<dyn PitClock>);
        assert!(!pit.channel2_gate());

        // Channel 2, Lo+Hi, Mode 0 -> 0xB0, divisor 500.
        pit.port_write(3, 1, 0xB0);
        pit.port_write(2, 1, 500 & 0xFF);
        pit.port_write(2, 1, 500 >> 8);
        assert_eq!(pit.channel_out(2), Some(false));

        // With gate low, advancing clock does not count down Channel 2.
        clock.advance_ticks(1_000);
        assert_eq!(pit.port_read(2, 1), 500 & 0xFF);
        assert_eq!(pit.port_read(2, 1), 500 >> 8);
        assert_eq!(pit.channel_out(2), Some(false));

        // Raising gate lets Channel 2 count down to terminal count and drive OUT2 high.
        pit.set_channel2_gate(true);
        clock.advance_ticks(499);
        let _ = pit.sync_to_clock();
        assert_eq!(pit.channel_out(2), Some(false));
        assert_eq!(pit.channel_count(2), Some(1));

        // Read-back Channel 2 status + count (0xC8 = ch2 bit 3, status=0 active, count=0 active).
        pit.port_write(3, 1, 0xC8);
        let status = pit.port_read(2, 1) as u8;
        assert_eq!(status & 0x80, 0x00); // OUT2 still low
        let count_lo = pit.port_read(2, 1) as u8;
        let count_hi = pit.port_read(2, 1) as u8;
        assert_eq!(u16::from_le_bytes([count_lo, count_hi]), 1);

        clock.advance_ticks(1);
        let _ = pit.sync_to_clock();
        assert_eq!(pit.channel_out(2), Some(true));
    }

    #[test]
    fn reprogramming_channel0_bumps_epoch_and_updates_next_delay() {
        let clock = Arc::new(FakePitClock::new(0));
        let mut pit = Pit8254::with_clock(Arc::clone(&clock) as Arc<dyn PitClock>);
        let epoch = pit.irq0_epoch();
        let initial = epoch.load(Ordering::SeqCst);

        assert!(pit.next_irq0_delay().is_none());

        pit.port_write(3, 1, 0x34);
        pit.port_write(0, 1, 11932 & 0xFF);
        pit.port_write(0, 1, 11932 >> 8);
        assert!(epoch.load(Ordering::SeqCst) > initial);

        let full_delay = pit.next_irq0_delay().expect("armed mode 2 has delay");
        assert!(full_delay >= Duration::from_millis(9) && full_delay <= Duration::from_millis(11));

        clock.advance_ticks(5966);
        let half_delay = pit.next_irq0_delay().expect("half delay");
        assert!(half_delay >= Duration::from_millis(4) && half_delay <= Duration::from_millis(6));
    }

    #[test]
    fn instant_pit_clock_advances_monotonically_under_lazy_reads() {
        let clock = InstantPitClock::new();
        let t0 = clock.now_ticks();
        std::thread::sleep(Duration::from_millis(20));
        let t1 = clock.now_ticks();
        assert!(
            t1 > t0,
            "expected InstantPitClock ticks to advance ({t0} -> {t1})"
        );
    }
}
