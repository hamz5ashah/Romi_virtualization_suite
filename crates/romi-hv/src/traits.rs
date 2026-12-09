#![forbid(unsafe_code)]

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
    /// Guest executed `HLT`.
    Hlt,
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

    /// Allocates and initializes a new empty virtual machine partition.
    fn create_vm(&self) -> HvResult<Self::Vm>;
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
}

/// Virtual processor execution handle.
pub trait Vcpu {
    /// Returns the numeric vCPU identifier.
    fn id(&self) -> u32;

    /// Runs the vCPU until a typed [`VmExit`] occurs.
    fn run(&mut self) -> HvResult<VmExit>;

    /// Reads general-purpose registers, `RIP`, and `RFLAGS`.
    fn get_regs(&self) -> HvResult<StandardRegs>;

    /// Writes general-purpose registers, `RIP`, and `RFLAGS`.
    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()>;

    /// Reads segment, descriptor table, and control registers.
    fn get_sregs(&self) -> HvResult<SpecialRegs>;

    /// Writes segment, descriptor table, and control registers.
    fn set_sregs(&mut self, sregs: &SpecialRegs) -> HvResult<()>;
}
