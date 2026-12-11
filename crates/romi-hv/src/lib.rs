#![deny(unsafe_code)]

//! `romi-hv` — Unified hypervisor trait over Linux KVM and Windows Hypervisor Platform (WHP).
//!
//! Non-backend modules enforce `#![forbid(unsafe_code)]`. Only OS backend modules
//! (`kvm` on Linux, `whp` on Windows) permit `unsafe` FFI with mandatory `// SAFETY:` comments.

pub mod conformance;
pub mod error;
pub mod memory;
pub mod regs;
pub mod traits;

#[cfg(target_os = "linux")]
pub mod kvm;

#[cfg(target_os = "windows")]
pub mod whp;

#[cfg(test)]
mod mock;

pub use error::{HvError, HvResult};
#[cfg(target_os = "linux")]
pub use kvm::{KvmHypervisor, KvmVcpu, KvmVm};
pub use memory::{validate_mapping, HostMemory, MemoryPermissions, MemoryRegion};
pub use regs::{check_sregs_kernel_rules, DescriptorTable, SegmentReg, SpecialRegs, StandardRegs};
pub use traits::{Hypervisor, IoDirection, Vcpu, VirtualMachine, VmExit};
#[cfg(target_os = "windows")]
pub use whp::{WhpHypervisor, WhpVcpu, WhpVm};
