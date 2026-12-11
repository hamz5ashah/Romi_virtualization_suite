#![forbid(unsafe_code)]

//! `romi-devices` — Platform-neutral virtual device models and shared I/O buses for Romi.

pub mod pio;
pub mod uart;

pub use pio::{PortIoBus, PortIoDevice, PortIoError, PortRange};
pub use uart::{InMemorySink, SerialSink, Uart16550};
