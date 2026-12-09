#![allow(unsafe_code)]

use crate::error::{HvError, HvResult};
use crate::memory::{HostMemory, MemoryPermissions};
use crate::regs::{SpecialRegs, StandardRegs};
use crate::traits::{Hypervisor, Vcpu, VirtualMachine, VmExit};

/// Linux KVM hypervisor backend (`/dev/kvm`).
///
/// `unsafe` FFI is permitted only inside this module and [`crate::whp`].
/// Every `STUB(romi)` method remains unimplemented until `virt-probe.yml`
/// confirms `/dev/kvm` availability and `ADR-0008` is approved.
#[derive(Debug, Default)]
pub struct KvmHypervisor {
    _private: (),
}

impl KvmHypervisor {
    /// Opens `/dev/kvm` and verifies `KVM_API_VERSION == 12`.
    pub fn open() -> HvResult<Self> {
        // STUB(romi):hv-kvm-open
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-open",
            detail: "Awaiting virt-probe.yml KVM confirmation and ADR-0008 FFI approval",
        })
    }
}

impl Hypervisor for KvmHypervisor {
    type Vm = KvmVm;

    fn name(&self) -> &'static str {
        "kvm"
    }

    fn create_vm(&self) -> HvResult<Self::Vm> {
        // STUB(romi):hv-kvm-create-vm
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-create-vm",
            detail: "KVM_CREATE_VM ioctl pending M0-09 and ADR-0008 approval",
        })
    }
}

/// Linux KVM virtual machine partition.
#[derive(Debug)]
pub struct KvmVm {
    _private: (),
}

impl VirtualMachine for KvmVm {
    type Vcpu = KvmVcpu;

    fn map_memory(
        &mut self,
        _slot: u32,
        _guest_addr: u64,
        _backing: HostMemory,
        _perms: MemoryPermissions,
    ) -> HvResult<()> {
        // STUB(romi):hv-kvm-map-memory
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-map-memory",
            detail: "KVM_SET_USER_MEMORY_REGION pending M0-09 and ADR-0008 approval",
        })
    }

    fn unmap_memory(&mut self, _slot: u32) -> HvResult<()> {
        // STUB(romi):hv-kvm-unmap-memory
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-unmap-memory",
            detail: "KVM_SET_USER_MEMORY_REGION (size=0) pending M0-09 and ADR-0008 approval",
        })
    }

    fn create_vcpu(&mut self, _id: u32) -> HvResult<Self::Vcpu> {
        // STUB(romi):hv-kvm-create-vcpu
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-create-vcpu",
            detail: "KVM_CREATE_VCPU + mmap(kvm_run) pending M0-09 and ADR-0008 approval",
        })
    }
}

/// Linux KVM virtual processor handle.
#[derive(Debug)]
pub struct KvmVcpu {
    id: u32,
}

impl Vcpu for KvmVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        // STUB(romi):hv-kvm-vcpu-run
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-vcpu-run",
            detail: "KVM_RUN loop pending M0-09 and ADR-0008 approval",
        })
    }

    fn get_regs(&self) -> HvResult<StandardRegs> {
        // STUB(romi):hv-kvm-get-regs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-get-regs",
            detail: "KVM_GET_REGS pending M0-09 and ADR-0008 approval",
        })
    }

    fn set_regs(&mut self, _regs: &StandardRegs) -> HvResult<()> {
        // STUB(romi):hv-kvm-set-regs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-set-regs",
            detail: "KVM_SET_REGS pending M0-09 and ADR-0008 approval",
        })
    }

    fn get_sregs(&self) -> HvResult<SpecialRegs> {
        // STUB(romi):hv-kvm-get-sregs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-get-sregs",
            detail: "KVM_GET_SREGS pending M0-09 and ADR-0008 approval",
        })
    }

    fn set_sregs(&mut self, _sregs: &SpecialRegs) -> HvResult<()> {
        // STUB(romi):hv-kvm-set-sregs
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-kvm-set-sregs",
            detail: "KVM_SET_SREGS pending M0-09 and ADR-0008 approval",
        })
    }
}
