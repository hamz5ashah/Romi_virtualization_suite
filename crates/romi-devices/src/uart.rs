#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::pio::PortIoDevice;

/// Standard PC COM1 I/O port base and register bank size.
pub const COM1_BASE_PORT: u16 = 0x03F8;
pub const UART_PORT_LEN: u16 = 8;

/// IER bit definitions.
pub const IER_ERBFI: u8 = 0x01;
pub const IER_ETBEI: u8 = 0x02;
pub const IER_ELSI: u8 = 0x04;
pub const IER_EDSSI: u8 = 0x08;
const IER_MASK: u8 = 0x0F;

/// FCR bit definitions.
pub const FCR_FIFO_ENABLE: u8 = 0x01;
pub const FCR_CLEAR_RX: u8 = 0x02;
pub const FCR_CLEAR_TX: u8 = 0x04;

/// IIR bit definitions.
pub const IIR_NO_INT: u8 = 0x01;
pub const IIR_MODEM_STATUS: u8 = 0x00;
pub const IIR_THRE: u8 = 0x02;
pub const IIR_RDA: u8 = 0x04;
pub const IIR_FIFO_16550A: u8 = 0xC0;

/// LCR bit definitions.
pub const LCR_DLAB: u8 = 0x80;

/// MCR bit definitions.
pub const MCR_DTR: u8 = 0x01;
pub const MCR_RTS: u8 = 0x02;
pub const MCR_OUT1: u8 = 0x04;
pub const MCR_OUT2: u8 = 0x08;
pub const MCR_LOOP: u8 = 0x10;
const MCR_MASK: u8 = 0x1F;

/// LSR bit definitions.
pub const LSR_DR: u8 = 0x01;
pub const LSR_THRE: u8 = 0x20;
pub const LSR_TEMT: u8 = 0x40;

/// MSR bit definitions.
pub const MSR_DCTS: u8 = 0x01;
pub const MSR_DDSR: u8 = 0x02;
pub const MSR_TERI: u8 = 0x04;
pub const MSR_DDCD: u8 = 0x08;
pub const MSR_CTS: u8 = 0x10;
pub const MSR_DSR: u8 = 0x20;
pub const MSR_RI: u8 = 0x40;
pub const MSR_DCD: u8 = 0x80;

/// Output destination for transmitted UART bytes.
pub trait SerialSink {
    fn write_byte(&mut self, byte: u8);
    fn flush(&mut self) {}
}

impl SerialSink for Vec<u8> {
    fn write_byte(&mut self, byte: u8) {
        self.push(byte);
    }
}

/// Thread-safe, cloneable in-memory serial capture buffer for tests.
#[derive(Debug, Clone, Default)]
pub struct InMemorySink {
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl InMemorySink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> Vec<u8> {
        self.bytes.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn take(&self) -> Vec<u8> {
        let mut guard = self.bytes.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *guard)
    }
}

impl SerialSink for InMemorySink {
    fn write_byte(&mut self, byte: u8) {
        self.bytes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(byte);
    }
}

/// NS16550A-compatible serial controller (`0x03F8..=0x03FF`).
#[derive(Debug)]
pub struct Uart16550<S: SerialSink> {
    sink: S,
    rx_queue: VecDeque<u8>,
    ier: u8,
    fifo_enabled: bool,
    fcr_trigger: u8,
    lcr: u8,
    mcr: u8,
    scr: u8,
    dll: u8,
    dlm: u8,
    external_msr_high: u8,
    msr_delta: u8,
    thre_ipending: bool,
}

impl<S: SerialSink + Default> Default for Uart16550<S> {
    fn default() -> Self {
        Self::new(S::default())
    }
}

impl<S: SerialSink> Uart16550<S> {
    pub fn new(sink: S) -> Self {
        Self {
            sink,
            rx_queue: VecDeque::new(),
            ier: 0,
            fifo_enabled: false,
            fcr_trigger: 0,
            lcr: 0,
            mcr: 0,
            scr: 0,
            dll: 0,
            dlm: 0,
            external_msr_high: MSR_DCD | MSR_DSR | MSR_CTS,
            msr_delta: 0,
            thre_ipending: false,
        }
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }

    pub fn sink_mut(&mut self) -> &mut S {
        &mut self.sink
    }

    pub fn push_input(&mut self, byte: u8) {
        self.rx_queue.push_back(byte);
    }

    pub fn push_input_bytes(&mut self, bytes: &[u8]) {
        self.rx_queue.extend(bytes.iter().copied());
    }

    pub fn input_len(&self) -> usize {
        self.rx_queue.len()
    }

    pub fn fifo_enabled(&self) -> bool {
        self.fifo_enabled
    }

    pub fn rx_fifo_trigger_bits(&self) -> u8 {
        self.fcr_trigger
    }

    pub fn divisor(&self) -> u16 {
        u16::from_le_bytes([self.dll, self.dlm])
    }

    pub fn irq_pending(&self) -> bool {
        (self.peek_iir() & IIR_NO_INT) == 0
    }

    fn dlab(&self) -> bool {
        (self.lcr & LCR_DLAB) != 0
    }

    fn effective_msr_high_for(&self, mcr: u8) -> u8 {
        if (mcr & MCR_LOOP) != 0 {
            let mut high = 0_u8;
            if (mcr & MCR_RTS) != 0 {
                high |= MSR_CTS;
            }
            if (mcr & MCR_DTR) != 0 {
                high |= MSR_DSR;
            }
            if (mcr & MCR_OUT1) != 0 {
                high |= MSR_RI;
            }
            if (mcr & MCR_OUT2) != 0 {
                high |= MSR_DCD;
            }
            high
        } else {
            self.external_msr_high
        }
    }

    fn lsr(&self) -> u8 {
        let mut val = LSR_THRE | LSR_TEMT;
        if !self.rx_queue.is_empty() {
            val |= LSR_DR;
        }
        val
    }

    fn peek_iir(&self) -> u8 {
        let fifo_bits = if self.fifo_enabled {
            IIR_FIFO_16550A
        } else {
            0
        };
        if (self.ier & IER_ERBFI) != 0 && !self.rx_queue.is_empty() {
            fifo_bits | IIR_RDA
        } else if (self.ier & IER_ETBEI) != 0 && self.thre_ipending {
            fifo_bits | IIR_THRE
        } else if (self.ier & IER_EDSSI) != 0 && (self.msr_delta & 0x0F) != 0 {
            fifo_bits | IIR_MODEM_STATUS
        } else {
            fifo_bits | IIR_NO_INT
        }
    }

    fn read_reg(&mut self, offset: u16) -> u8 {
        match offset {
            0 => {
                if self.dlab() {
                    self.dll
                } else {
                    self.rx_queue.pop_front().unwrap_or(0)
                }
            }
            1 => {
                if self.dlab() {
                    self.dlm
                } else {
                    self.ier
                }
            }
            2 => {
                let iir = self.peek_iir();
                if (iir & 0x0F) == IIR_THRE {
                    self.thre_ipending = false;
                }
                iir
            }
            3 => self.lcr,
            4 => self.mcr,
            5 => self.lsr(),
            6 => {
                let msr = self.effective_msr_high_for(self.mcr) | (self.msr_delta & 0x0F);
                self.msr_delta = 0;
                msr
            }
            7 => self.scr,
            _ => 0xFF,
        }
    }

    fn write_reg(&mut self, offset: u16, val: u8) {
        match offset {
            0 => {
                if self.dlab() {
                    self.dll = val;
                } else {
                    if (self.mcr & MCR_LOOP) != 0 {
                        self.rx_queue.push_back(val);
                    } else {
                        self.sink.write_byte(val);
                    }
                    self.thre_ipending = (self.ier & IER_ETBEI) != 0;
                }
            }
            1 => {
                if self.dlab() {
                    self.dlm = val;
                } else {
                    let prev_etbei = (self.ier & IER_ETBEI) != 0;
                    self.ier = val & IER_MASK;
                    let next_etbei = (self.ier & IER_ETBEI) != 0;
                    if !prev_etbei && next_etbei {
                        self.thre_ipending = true;
                    } else if !next_etbei {
                        self.thre_ipending = false;
                    }
                }
            }
            2 => {
                self.fifo_enabled = (val & FCR_FIFO_ENABLE) != 0;
                self.fcr_trigger = if self.fifo_enabled { val & 0xC0 } else { 0 };
                if (val & FCR_CLEAR_RX) != 0 {
                    self.rx_queue.clear();
                }
                // TX is transmitted synchronously into the sink; clearing TX FIFO is a no-op.
            }
            3 => {
                self.lcr = val;
            }
            4 => {
                let old_high = self.effective_msr_high_for(self.mcr);
                self.mcr = val & MCR_MASK;
                let new_high = self.effective_msr_high_for(self.mcr);
                if ((old_high ^ new_high) & MSR_CTS) != 0 {
                    self.msr_delta |= MSR_DCTS;
                }
                if ((old_high ^ new_high) & MSR_DSR) != 0 {
                    self.msr_delta |= MSR_DDSR;
                }
                if (old_high & MSR_RI) != 0 && (new_high & MSR_RI) == 0 {
                    self.msr_delta |= MSR_TERI;
                }
                if ((old_high ^ new_high) & MSR_DCD) != 0 {
                    self.msr_delta |= MSR_DDCD;
                }
            }
            5 | 6 => {
                // LSR and MSR are read-only status registers in standard operation.
            }
            7 => {
                self.scr = val;
            }
            _ => {}
        }
    }
}

impl<S: SerialSink> PortIoDevice for Uart16550<S> {
    fn port_read(&mut self, offset: u16, size: u8) -> u32 {
        let width = usize::from(size.min(4));
        let mut acc = 0_u32;
        for byte_idx in 0..width {
            let b = self.read_reg(offset.saturating_add(byte_idx as u16));
            acc |= u32::from(b) << (byte_idx * 8);
        }
        acc
    }

    fn port_write(&mut self, offset: u16, size: u8, value: u32) {
        let width = usize::from(size.min(4));
        for byte_idx in 0..width {
            let b = ((value >> (byte_idx * 8)) & 0xFF) as u8;
            self.write_reg(offset.saturating_add(byte_idx as u16), b);
        }
    }
}

impl<S: SerialSink> PortIoDevice for Arc<Mutex<Uart16550<S>>> {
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
    fn lsr_defaults_to_thre_and_temt_and_tracks_dr() {
        let mut uart = Uart16550::new(Vec::<u8>::new());
        assert_eq!(uart.port_read(5, 1), u32::from(LSR_THRE | LSR_TEMT));

        uart.push_input(b'K');
        assert_eq!(
            uart.port_read(5, 1),
            u32::from(LSR_DR | LSR_THRE | LSR_TEMT)
        );
        assert_eq!(uart.port_read(0, 1), u32::from(b'K'));
        assert_eq!(uart.port_read(5, 1), u32::from(LSR_THRE | LSR_TEMT));
        assert_eq!(uart.port_read(0, 1), 0);

        // Writes to LSR do not clobber hardware status flags.
        uart.port_write(5, 1, 0x00);
        assert_eq!(uart.port_read(5, 1), u32::from(LSR_THRE | LSR_TEMT));
    }

    #[test]
    fn thr_and_rbr_handle_output_sink_and_input_queue() {
        let sink = InMemorySink::new();
        let mut uart = Uart16550::new(sink.clone());

        for &b in b"ROMI\n" {
            uart.port_write(0, 1, u32::from(b));
        }
        assert_eq!(sink.snapshot(), b"ROMI\n");

        uart.push_input_bytes(b"xy");
        assert_eq!(uart.input_len(), 2);
        assert_eq!(uart.port_read(0, 1), u32::from(b'x'));
        assert_eq!(uart.port_read(0, 1), u32::from(b'y'));
        assert_eq!(uart.input_len(), 0);
    }

    #[test]
    fn dlab_selects_dll_and_dlm_without_overwriting_thr_or_ier() {
        let mut uart = Uart16550::new(Vec::<u8>::new());
        uart.port_write(1, 1, u32::from(IER_ERBFI | IER_ELSI));
        uart.port_write(0, 1, u32::from(b'A'));

        uart.port_write(3, 1, u32::from(LCR_DLAB | 0x03));
        assert_eq!(uart.port_read(3, 1), u32::from(LCR_DLAB | 0x03));

        uart.port_write(0, 1, 0x0C);
        uart.port_write(1, 1, 0x01);
        assert_eq!(uart.port_read(0, 1), 0x0C);
        assert_eq!(uart.port_read(1, 1), 0x01);
        assert_eq!(uart.divisor(), 0x010C);

        // Clear DLAB and confirm IER and sink remain intact.
        uart.port_write(3, 1, 0x03);
        assert_eq!(uart.port_read(1, 1), u32::from(IER_ERBFI | IER_ELSI));
        assert_eq!(uart.sink(), b"A");

        // Writing IER masks reserved upper bits 7..4.
        uart.port_write(1, 1, 0xFF);
        assert_eq!(uart.port_read(1, 1), u32::from(IER_MASK));
    }

    #[test]
    fn fcr_and_iir_report_16550a_fifo_id_and_interrupt_priority() {
        let mut uart = Uart16550::new(Vec::<u8>::new());
        assert_eq!(uart.port_read(2, 1), u32::from(IIR_NO_INT));
        assert!(!uart.irq_pending());

        // Enabling FIFO switches IIR bits 7..6 to 0b11 (16550A identification).
        uart.port_write(2, 1, u32::from(0xC0 | FCR_FIFO_ENABLE));
        assert!(uart.fifo_enabled());
        assert_eq!(uart.rx_fifo_trigger_bits(), 0xC0);
        assert_eq!(
            uart.port_read(2, 1),
            u32::from(IIR_FIFO_16550A | IIR_NO_INT)
        );

        // Enabling ETBEI asserts THRE interrupt once until IIR read acknowledges it.
        uart.port_write(1, 1, u32::from(IER_ETBEI));
        assert!(uart.irq_pending());
        assert_eq!(uart.port_read(2, 1), u32::from(IIR_FIFO_16550A | IIR_THRE));
        assert_eq!(
            uart.port_read(2, 1),
            u32::from(IIR_FIFO_16550A | IIR_NO_INT)
        );

        // RDA takes priority over THRE when input is queued.
        uart.port_write(1, 1, u32::from(IER_ERBFI | IER_ETBEI));
        uart.port_write(0, 1, u32::from(b'T'));
        uart.push_input(b'R');
        assert_eq!(uart.port_read(2, 1), u32::from(IIR_FIFO_16550A | IIR_RDA));
        assert_eq!(uart.port_read(0, 1), u32::from(b'R'));
        assert_eq!(uart.port_read(2, 1), u32::from(IIR_FIFO_16550A | IIR_THRE));

        // FCR clear RX drains queued input; disabling FCR clears IIR FIFO ID bits.
        uart.push_input(b'Q');
        uart.port_write(2, 1, u32::from(FCR_FIFO_ENABLE | FCR_CLEAR_RX));
        assert_eq!(uart.input_len(), 0);
        uart.port_write(2, 1, 0x00);
        assert!(!uart.fifo_enabled());
        assert_eq!(uart.port_read(2, 1) & u32::from(IIR_FIFO_16550A), 0);
    }

    #[test]
    fn mcr_loopback_routes_outputs_to_msr_and_tx_to_rx() {
        let mut uart = Uart16550::new(Vec::<u8>::new());

        // Verify upper 3 reserved MCR bits mask cleanly to zero.
        uart.port_write(4, 1, 0xFF);
        assert_eq!(uart.port_read(4, 1), u32::from(MCR_MASK));

        // Enter loopback with all modem control lines low.
        uart.port_write(4, 1, u32::from(MCR_LOOP));
        let first_msr = uart.port_read(6, 1);
        assert_eq!(first_msr & 0xF0, 0x00);
        // Delta bits clear on readback.
        assert_eq!(uart.port_read(6, 1), 0x00);

        // DTR -> DSR (0x20), RTS -> CTS (0x10), OUT1 -> RI (0x40), OUT2 -> DCD (0x80).
        uart.port_write(4, 1, u32::from(MCR_LOOP | MCR_DTR));
        assert_eq!(uart.port_read(6, 1), u32::from(MSR_DSR | MSR_DDSR));

        uart.port_write(4, 1, u32::from(MCR_LOOP | MCR_RTS));
        assert_eq!(
            uart.port_read(6, 1),
            u32::from(MSR_CTS | MSR_DCTS | MSR_DDSR)
        );

        uart.port_write(4, 1, u32::from(MCR_LOOP | MCR_OUT1));
        assert_eq!(uart.port_read(6, 1) & 0xF0, u32::from(MSR_RI));

        // Falling edge on RI latches TERI.
        uart.port_write(4, 1, u32::from(MCR_LOOP | MCR_OUT2));
        assert_eq!(
            uart.port_read(6, 1),
            u32::from(MSR_DCD | MSR_DDCD | MSR_TERI)
        );

        // Loopback TX writes route internally to RBR instead of external sink.
        uart.port_write(0, 1, u32::from(b'L'));
        assert!(uart.sink().is_empty());
        assert_eq!(uart.port_read(5, 1) & u32::from(LSR_DR), u32::from(LSR_DR));
        assert_eq!(uart.port_read(0, 1), u32::from(b'L'));
    }

    #[test]
    fn scratch_register_and_typical_8250_16550a_probe() {
        let mut uart = Uart16550::new(Vec::<u8>::new());

        // 1. Scratch register (SCR at offset 7) persists independent of DLAB.
        uart.port_write(7, 1, 0xAA);
        assert_eq!(uart.port_read(7, 1), 0xAA);
        uart.port_write(3, 1, u32::from(LCR_DLAB));
        uart.port_write(7, 1, 0x55);
        assert_eq!(uart.port_read(7, 1), 0x55);
        uart.port_write(3, 1, 0x03);
        assert_eq!(uart.port_read(7, 1), 0x55);

        // 2. Classic 8250/16550A driver probe: MCR loopback + MSR readback.
        uart.port_write(4, 1, u32::from(MCR_LOOP));
        assert_eq!(uart.port_read(6, 1) & 0xF0, 0x00);

        uart.port_write(4, 1, u32::from(MCR_LOOP | MCR_OUT2 | MCR_OUT1 | MCR_RTS));
        assert_eq!(uart.port_read(6, 1) & 0xF0, 0xD0);

        uart.port_write(
            4,
            1,
            u32::from(MCR_LOOP | MCR_OUT2 | MCR_OUT1 | MCR_RTS | MCR_DTR),
        );
        assert_eq!(uart.port_read(6, 1) & 0xF0, 0xF0);

        // 3. FIFO enable & IIR 16550A identification bits (bits 7..6 = 0b11).
        uart.port_write(
            2,
            1,
            u32::from(FCR_FIFO_ENABLE | FCR_CLEAR_RX | FCR_CLEAR_TX),
        );
        let iir = uart.port_read(2, 1);
        assert_eq!(iir & 0xC0, u32::from(IIR_FIFO_16550A));

        // 4. Exit loopback, enable DTR/RTS/OUT2, confirm external transmit works.
        uart.port_write(4, 1, u32::from(MCR_DTR | MCR_RTS | MCR_OUT2));
        uart.port_write(0, 1, u32::from(b'!'));
        assert_eq!(uart.sink(), b"!");
    }
}
