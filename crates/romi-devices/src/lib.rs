#![forbid(unsafe_code)]

//! `romi-devices` — Platform-neutral virtual device models and shared I/O buses for Romi.

pub mod cmos;
pub mod ioapic;
pub mod kbd8042;
pub mod mmio;
pub mod pic;
pub mod pio;
pub mod pit;
pub mod sysctrl;
pub mod uart;

pub use cmos::{CmosRtc, CMOS_BASE_PORT, CMOS_PORT_LEN};
pub use ioapic::{
    Ioapic, IoapicDeliveryMode, IoapicDestinationMode, IoapicIrqMessage, IOAPIC_DEFAULT_BASE,
    IOAPIC_MMIO_LEN, IOAPIC_NUM_PINS,
};
pub use kbd8042::{
    register_kbd8042, Kbd8042, Kbd8042CmdPort, Kbd8042DataPort, KBD_CMD_PORT, KBD_DATA_PORT,
};
pub use mmio::{MmioBus, MmioDevice, MmioError, MmioRange};
pub use pic::{
    register_pic8259, Pic8259, Pic8259Chip, Pic8259MasterPort, Pic8259SlavePort, PIC1_BASE_PORT,
    PIC2_BASE_PORT, PIC_PORT_LEN,
};
pub use pio::{PortIoBus, PortIoDevice, PortIoError, PortRange};
pub use pit::{
    FakePitClock, InstantPitClock, Pit8254, PitAccessMode, PitClock, PitMode, PIT_BASE_PORT,
    PIT_FREQUENCY_HZ, PIT_PORT_LEN, PIT_REFRESH_HALF_PERIOD_TICKS,
};
pub use sysctrl::{
    FastA20ResetPort92, SystemControlPortB, PORT92_FAST_RESET_PORT, SYSTEM_CONTROL_B_PORT,
};
pub use uart::{InMemorySink, SerialSink, Uart16550};
