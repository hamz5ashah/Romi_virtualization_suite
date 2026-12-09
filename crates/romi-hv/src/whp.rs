#![allow(unsafe_code)]

use crate::error::{HvError, HvResult};
use crate::memory::{HostMemory, MemoryPermissions};
use crate::regs::{SpecialRegs, StandardRegs};
use crate::traits::{Hypervisor, Vcpu, VirtualMachine, VmExit};

/// Windows Hypervisor Platform backend (`WinHvPlatform.dll`).
///
/// `unsafe` FFI is permitted only inside this module and [`crate::kvm`].
/// Every `STUB(romi)` method remains unimplemented until `virt-probe.yml`
/// confirms WHP capability and `ADR-0008` is approved.
#[derive(Debug, Default)]
pub struct WhpHypervisor {
    _private: (),
}

impl WhpHypervisor {
    /// Checks `WHvGetCapability` (`WHvCapabilityCodeHypervisorPresent`).
    pub fn open() -> HvResult<Self> {
        // STUB(romi):hv-whp-probe
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-probe",
            detail: "Awaiting virt-probe.yml WHP confirmation and ADR-0008 FFI approval",
        })
    }
}

impl Hypervisor for WhpHypervisor {
    type Vm = WhpVm;

    fn name(&self) -> &'static str {
        "whp"
    }

    fn create_vm(&self) -> HvResult<Self::Vm> {
        // STUB(romi):hv-whp-create-partition
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-create-partition",
            detail: "WHvCreatePartition + WHvSetupPartition pending M0-10 and ADR-0008 approval",
        })
    }
}

/// Windows Hypervisor Platform partition.
#[derive(Debug)]
pub struct WhpVm {
    _private: (),
}

impl VirtualMachine for WhpVm {
    type Vcpu = WhpVcpu;

    fn map_memory(
        &mut self,
        _slot: u32,
        _guest_addr: u64,
        _backing: HostMemory,
        _perms: MemoryPermissions,
    ) -> HvResult<()> {
        // STUB(romi):hv-whp-map-gpa-range
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-map-gpa-range",
            detail: "WHvMapGpaRange pending M0-10 and ADR-0008 approval",
        })
    }

    fn unmap_memory(&mut self, _slot: u32) -> HvResult<()> {
        // STUB(romi):hv-whp-unmap-gpa-range
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-unmap-gpa-range",
            detail: "WHvUnmapGpaRange pending M0-10 and ADR-0008 approval",
        })
    }

    fn create_vcpu(&mut self, _id: u32) -> HvResult<Self::Vcpu> {
        // STUB(romi):hv-whp-create-vp
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-create-vp",
            detail: "WHvCreateVirtualProcessor pending M0-10 and ADR-0008 approval",
        })
    }
}

/// Windows Hypervisor Platform virtual processor handle.
#[derive(Debug)]
pub struct WhpVcpu {
    id: u32,
}

impl Vcpu for WhpVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        // STUB(romi):hv-whp-run-vp
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-run-vp",
            detail: "WHvRunVirtualProcessor pending M0-10 and ADR-0008 approval",
        })
    }

    fn get_regs(&self) -> HvResult<StandardRegs> {
        // STUB(romi):hv-whp-get-regs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-get-regs",
            detail: "WHvGetVirtualProcessorRegisters pending M0-10 and ADR-0008 approval",
        })
    }

    fn set_regs(&mut self, _regs: &StandardRegs) -> HvResult<()> {
        // STUB(romi):hv-whp-set-regs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-set-regs",
            detail: "WHvSetVirtualProcessorRegisters pending M0-10 and ADR-0008 approval",
        })
    }

    fn get_sregs(&self) -> HvResult<SpecialRegs> {
        // STUB(romi):hv-whp-get-sregs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-get-sregs",
            detail: "WHvGetVirtualProcessorRegisters (segment/control) pending M0-10 and ADR-0008 approval",
        })
    }

    fn set_sregs(&mut self, _sregs: &SpecialRegs) -> HvResult<()> {
        // STUB(romi):hv-whp-set-sregs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-set-sregs",
            detail: "WHvSetVirtualProcessorRegisters (segment/control) pending M0-10 and ADR-0008 approval",
        })
    }
}
