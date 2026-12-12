#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::pio::{PortIoBus, PortIoDevice, PortIoError, PortRange};

/// Intel 8042 keyboard controller data (`0x0060`) and status/command (`0x0064`) ports.
pub const KBD_DATA_PORT: u16 = 0x0060;
pub const KBD_CMD_PORT: u16 = 0x0064;

const STATUS_OBF: u8 = 0x01;
const STATUS_SYS: u8 = 0x04;
const STATUS_INH: u8 = 0x10;

/// Minimal `#![forbid(unsafe_code)]` Intel 8042 PS/2 controller (`0x0060` and `0x0064`).
///
/// Implements non-blocking controller status/self-test responses and CPU reset (`0xFE`)
/// signaling so unmodified Linux kernels reboot cleanly through `VmExit::Shutdown`.
#[derive(Debug)]
pub struct Kbd8042 {
    out_buf: VecDeque<u8>,
    config_byte: u8,
    pending_data_cmd: Option<u8>,
    reset_requested: bool,
}

impl Default for Kbd8042 {
    fn default() -> Self {
        Self::new()
    }
}

impl Kbd8042 {
    pub fn new() -> Self {
        Self {
            out_buf: VecDeque::new(),
            config_byte: 0x00,
            pending_data_cmd: None,
            reset_requested: false,
        }
    }

    pub fn take_reset_requested(&mut self) -> bool {
        let was = self.reset_requested;
        self.reset_requested = false;
        was
    }

    pub fn is_reset_requested(&self) -> bool {
        self.reset_requested
    }

    pub fn read_status(&self) -> u8 {
        let mut status = STATUS_INH | STATUS_SYS;
        if !self.out_buf.is_empty() {
            status |= STATUS_OBF;
        }
        status
    }

    pub fn read_data(&mut self) -> u8 {
        self.out_buf.pop_front().unwrap_or(0)
    }

    pub fn write_data(&mut self, value: u8) {
        match self.pending_data_cmd.take() {
            Some(0x60) => {
                self.config_byte = value;
            }
            Some(0xD1) => {
                // Bit 0 == 0 pulses CPU reset line low.
                if (value & 0x01) == 0 {
                    self.reset_requested = true;
                }
            }
            Some(_) | None => {}
        }
    }

    pub fn write_command(&mut self, cmd: u8) {
        self.pending_data_cmd = None;
        match cmd {
            0x20 => {
                self.out_buf.push_back(self.config_byte);
            }
            0x60 | 0xD1 => {
                self.pending_data_cmd = Some(cmd);
            }
            0xAA => {
                // Controller self-test passed.
                self.out_buf.push_back(0x55);
            }
            0xAB => {
                // First PS/2 port interface test passed.
                self.out_buf.push_back(0x00);
            }
            0xFE => {
                self.reset_requested = true;
            }
            _ => {}
        }
    }
}

/// Port `0x0060` wrapper for shared [`Kbd8042`].
#[derive(Debug, Clone)]
pub struct Kbd8042DataPort(pub Arc<Mutex<Kbd8042>>);

impl PortIoDevice for Kbd8042DataPort {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        if offset != 0 {
            return 0xFF;
        }
        u32::from(self.0.lock().unwrap_or_else(|e| e.into_inner()).read_data())
    }

    fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
        if offset == 0 {
            self.0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .write_data((value & 0xFF) as u8);
        }
    }
}

/// Port `0x0064` wrapper for shared [`Kbd8042`].
#[derive(Debug, Clone)]
pub struct Kbd8042CmdPort(pub Arc<Mutex<Kbd8042>>);

impl PortIoDevice for Kbd8042CmdPort {
    fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
        if offset != 0 {
            return 0xFF;
        }
        u32::from(
            self.0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .read_status(),
        )
    }

    fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
        if offset == 0 {
            self.0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .write_command((value & 0xFF) as u8);
        }
    }
}

/// Registers both non-contiguous 8042 ports (`0x0060` and `0x0064`) on `bus`.
pub fn register_kbd8042(bus: &mut PortIoBus, kbd: Arc<Mutex<Kbd8042>>) -> Result<(), PortIoError> {
    bus.register(
        PortRange::new(KBD_DATA_PORT, 1)?,
        Box::new(Kbd8042DataPort(Arc::clone(&kbd))),
    )?;
    bus.register(
        PortRange::new(KBD_CMD_PORT, 1)?,
        Box::new(Kbd8042CmdPort(kbd)),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kbd8042_handles_self_test_status_and_0xfe_reset() {
        let kbd = Arc::new(Mutex::new(Kbd8042::new()));
        let mut bus = PortIoBus::new();
        register_kbd8042(&mut bus, Arc::clone(&kbd)).expect("register 8042");

        // Self-test sets OBF and returns 0x55 on port 0x60.
        bus.write(KBD_CMD_PORT, 1, 0xAA);
        assert_ne!(bus.read(KBD_CMD_PORT, 1) & u32::from(STATUS_OBF), 0);
        assert_eq!(bus.read(KBD_DATA_PORT, 1), 0x55);
        assert_eq!(bus.read(KBD_CMD_PORT, 1) & u32::from(STATUS_OBF), 0);

        // Pulse CPU reset command (0xFE) sets reset_requested.
        bus.write(KBD_CMD_PORT, 1, 0xFE);
        assert!(kbd
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take_reset_requested());
        assert!(!kbd
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take_reset_requested());
    }
}
