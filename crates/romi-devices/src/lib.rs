#![forbid(unsafe_code)]

//! `romi-devices` — Platform-neutral virtual device models and shared I/O buses for Romi.

pub mod ioapic;
pub mod mmio;
pub mod pic;
pub mod pio;
pub mod pit;
pub mod uart;

pub use ioapic::{
    Ioapic, IoapicDeliveryMode, IoapicDestinationMode, IoapicIrqMessage, IOAPIC_DEFAULT_BASE,
    IOAPIC_MMIO_LEN, IOAPIC_NUM_PINS,
};
pub use mmio::{MmioBus, MmioDevice, MmioError, MmioRange};
pub use pic::{Pic8259, Pic8259Chip, PIC1_BASE_PORT, PIC2_BASE_PORT, PIC_PORT_LEN};
pub use pio::{PortIoBus, PortIoDevice, PortIoError, PortRange};
pub use pit::{Pit8254, PitAccessMode, PitMode, PIT_BASE_PORT, PIT_FREQUENCY_HZ, PIT_PORT_LEN};
pub use uart::{InMemorySink, SerialSink, Uart16550};
