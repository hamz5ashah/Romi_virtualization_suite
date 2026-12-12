#![forbid(unsafe_code)]

use std::sync::Arc;

use crate::error::HvResult;
use crate::memory::{HostMemory, MemoryPermissions};
use crate::regs::{SpecialRegs, StandardRegs};

/// Port I/O transfer direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoDirection {
    /// Guest read from an I/O port (`IN`).
    In,
    /// Guest write to an I/O port (`OUT`).
    Out,
}

/// Virtual machine creation configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VmConfig {
    /// Enables the in-hypervisor Local APIC at VM creation
    /// (`KVM_CAP_SPLIT_IRQCHIP` with 24 I/O APIC routes on KVM;
    /// `WHvX64LocalApicEmulationModeXApic` set before `WHvSetupPartition` on WHP).
    pub enable_lapic: bool,
}

impl VmConfig {
    /// Convenience configuration enabling the in-hypervisor Local APIC and LAPIC timer.
    #[must_use]
    pub const fn with_lapic() -> Self {
        Self { enable_lapic: true }
    }
}

/// LAPIC / MSI delivery mode (`ADR-0009`: `M1` supports Fixed, LowestPriority, and NMI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptDeliveryMode {
    Fixed,
    LowestPriority,
    Nmi,
}

/// Destination addressing mode for [`InterruptMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptDestinationMode {
    Physical,
    Logical,
}

/// Trigger mode for [`InterruptMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptTriggerMode {
    Edge,
    Level,
}

/// Platform-neutral MSI / Local APIC interrupt message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptMessage {
    pub vector: u8,
    pub destination: u32,
    pub destination_mode: InterruptDestinationMode,
    pub delivery_mode: InterruptDeliveryMode,
    pub trigger_mode: InterruptTriggerMode,
    pub level_assert: bool,
}

impl InterruptMessage {
    /// Constructs a standard edge-triggered Fixed interrupt to `destination` APIC ID.
    #[must_use]
    pub const fn edge_fixed(vector: u8, destination: u32) -> Self {
        Self {
            vector,
            destination,
            destination_mode: InterruptDestinationMode::Physical,
            delivery_mode: InterruptDeliveryMode::Fixed,
            trigger_mode: InterruptTriggerMode::Edge,
            level_assert: true,
        }
    }

    /// Encodes this interrupt as a standard x86 MSI `(address_lo, data)` pair for `KVM_SIGNAL_MSI`.
    #[must_use]
    pub const fn to_x86_msi_pair(self) -> (u32, u32) {
        let dm_bit = match self.destination_mode {
            InterruptDestinationMode::Physical => 0,
            InterruptDestinationMode::Logical => 1 << 2,
        };
        let address_lo = 0xFEE0_0000_u32 | ((self.destination & 0xFF) << 12) | dm_bit;
        let delivery = match self.delivery_mode {
            InterruptDeliveryMode::Fixed => 0b000 << 8,
            InterruptDeliveryMode::LowestPriority => 0b001 << 8,
            InterruptDeliveryMode::Nmi => 0b100 << 8,
        };
        let level = if self.level_assert { 1 << 14 } else { 0 };
        let trigger = match self.trigger_mode {
            InterruptTriggerMode::Edge => 0,
            InterruptTriggerMode::Level => 1 << 15,
        };
        let data = (self.vector as u32) | delivery | level | trigger;
        (address_lo, data)
    }
}

/// Typed vCPU execution exits returned by [`Vcpu::run`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmExit {
    /// Port I/O instruction (`IN` or `OUT`).
    Pio {
        direction: IoDirection,
        port: u16,
        size: u8,
        /// Payload for `Out`, or `0` for `In` (caller returns read data via `rax`).
        value: u32,
    },
    /// Memory-mapped I/O access to an unmapped GPA device window.
    Mmio {
        is_write: bool,
        addr: u64,
        size: u8,
        value: u64,
    },
    /// Guest executed `HLT` (when in-hypervisor LAPIC halt handling does not consume it).
    Hlt,
    /// In-hypervisor LAPIC forwarded an I/O APIC EOI for `vector`.
    IoapicEoi { vector: u8 },
    /// Guest entered shutdown (e.g., triple fault).
    Shutdown,
    /// Any platform exit not yet translated to a structured variant.
    Unhandled { reason: u32, detail: &'static str },
}

/// Top-level host hypervisor abstraction (`KVM` on Linux, `WHP` on Windows).
pub trait Hypervisor {
    type Vm: VirtualMachine;

    /// Human-readable backend identifier (e.g., `"kvm"`, `"whp"`).
    fn name(&self) -> &'static str;

    /// Allocates and initializes a new empty virtual machine partition with default configuration.
    fn create_vm(&self) -> HvResult<Self::Vm> {
        self.create_vm_with_config(VmConfig::default())
    }

    /// Allocates and initializes a new empty virtual machine partition using `config`.
    fn create_vm_with_config(&self, config: VmConfig) -> HvResult<Self::Vm>;
}

/// Thread-safe handle for asynchronous interrupt injection from timer/device threads.
pub trait InterruptInjector: Send + Sync {
    /// Injects an MSI or I/O APIC [`InterruptMessage`] into the in-hypervisor Local APIC.
    fn inject_interrupt(&self, msg: InterruptMessage) -> HvResult<()>;
}

/// Isolated guest virtual machine partition.
pub trait VirtualMachine {
    type Vcpu: Vcpu;

    /// Maps a host memory backing into guest physical address space at `guest_addr`.
    fn map_memory(
        &mut self,
        slot: u32,
        guest_addr: u64,
        backing: HostMemory,
        perms: MemoryPermissions,
    ) -> HvResult<()>;

    /// Removes the guest physical memory mapping identified by `slot`.
    fn unmap_memory(&mut self, slot: u32) -> HvResult<()>;

    /// Creates virtual processor `id` attached to this VM.
    fn create_vcpu(&mut self, id: u32) -> HvResult<Self::Vcpu>;

    /// Injects an MSI or I/O APIC [`InterruptMessage`] into the in-hypervisor Local APIC.
    fn inject_interrupt(&mut self, msg: InterruptMessage) -> HvResult<()>;

    /// Returns a thread-safe [`InterruptInjector`] handle for this VM partition.
    fn interrupt_injector(&self) -> Arc<dyn InterruptInjector>;
}

/// Virtual processor execution handle.
pub trait Vcpu {
    /// Returns the numeric vCPU identifier.
    fn id(&self) -> u32;

    /// Runs the vCPU until a typed [`VmExit`] occurs.
    fn run(&mut self) -> HvResult<VmExit>;

    /// Supplies the read result for the most recent [`VmExit::Mmio`] read exit (`size` `1/2/4/8`).
    fn complete_mmio_read(&mut self, value: u64) -> HvResult<()>;

    /// Reads general-purpose registers, `RIP`, and `RFLAGS`.
    fn get_regs(&self) -> HvResult<StandardRegs>;

    /// Writes general-purpose registers, `RIP`, and `RFLAGS`.
    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()>;

    /// Reads segment, descriptor table, and control registers.
    fn get_sregs(&self) -> HvResult<SpecialRegs>;

    /// Writes segment, descriptor table, and control registers.
    fn set_sregs(&mut self, sregs: &SpecialRegs) -> HvResult<()>;
}
