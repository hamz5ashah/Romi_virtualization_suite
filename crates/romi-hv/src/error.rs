#![forbid(unsafe_code)]

use std::fmt;

/// Convenience result alias for hypervisor operations.
pub type HvResult<T> = Result<T, HvError>;

/// Errors returned by the `romi-hv` hypervisor abstraction layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HvError {
    /// Guest memory mapping parameters are invalid (e.g., zero length or address overflow).
    InvalidMemoryMapping(&'static str),
    /// The requested memory slot identifier is already mapped.
    SlotAlreadyMapped(u32),
    /// The requested memory slot identifier is not currently mapped.
    SlotNotMapped(u32),
    /// The requested GPA range overlaps an existing mapped region.
    MemoryOverlap { guest_addr: u64, size: usize },
    /// A vCPU with the requested identifier already exists on the VM.
    VcpuAlreadyExists(u32),
    /// The requested vCPU identifier does not exist on the VM.
    VcpuNotFound(u32),
    /// An access fell outside the valid bounds of a backing memory object.
    MemoryAccessOutOfBounds { addr: u64, size: usize },
    /// Memory permissions disallowed the attempted read, write, or execute access.
    PermissionDenied { addr: u64, access: &'static str },
    /// Backend method is an explicit `STUB(romi)` awaiting host/ADR activation.
    NotImplemented {
        marker: &'static str,
        detail: &'static str,
    },
    /// Hypervisor reported an unsupported kernel or platform API version.
    UnsupportedApiVersion { found: i32, expected: i32 },
    /// OS hypervisor API returned a platform error code.
    BackendFailure { code: i32, context: &'static str },
    /// Special register configuration failed kernel validation or `KVM_SET_SREGS`.
    InvalidSpecialRegs {
        code: i32,
        context: &'static str,
        cr0: u64,
        cr3: u64,
        cr4: u64,
        efer: u64,
        cs_l: bool,
    },
    /// KVM exited on hardware VM-entry failure (`KVM_EXIT_FAIL_ENTRY`).
    FailEntry {
        hardware_entry_failure_reason: u64,
        cpu: u32,
    },
    /// KVM exited on an internal hypervisor error (`KVM_EXIT_INTERNAL_ERROR`).
    InternalError {
        suberror: u32,
        ndata: u32,
        data: [u64; 4],
    },
}

impl fmt::Display for HvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMemoryMapping(msg) => write!(f, "invalid memory mapping: {msg}"),
            Self::SlotAlreadyMapped(slot) => write!(f, "memory slot {slot} is already mapped"),
            Self::SlotNotMapped(slot) => write!(f, "memory slot {slot} is not mapped"),
            Self::MemoryOverlap { guest_addr, size } => {
                write!(
                    f,
                    "memory range [0x{guest_addr:x}..+0x{size:x}] overlaps an existing slot"
                )
            }
            Self::VcpuAlreadyExists(id) => write!(f, "vCPU {id} already exists"),
            Self::VcpuNotFound(id) => write!(f, "vCPU {id} was not found"),
            Self::MemoryAccessOutOfBounds { addr, size } => {
                write!(
                    f,
                    "memory access of {size} byte(s) at 0x{addr:x} is out of bounds"
                )
            }
            Self::PermissionDenied { addr, access } => {
                write!(f, "guest {access} permission denied at 0x{addr:x}")
            }
            Self::NotImplemented { marker, detail } => {
                write!(f, "{marker} not implemented: {detail}")
            }
            Self::UnsupportedApiVersion { found, expected } => {
                write!(
                    f,
                    "unsupported hypervisor API version {found} (expected {expected})"
                )
            }
            Self::BackendFailure { code, context } => {
                write!(f, "hypervisor backend error ({code}) in {context}")
            }
            Self::InvalidSpecialRegs {
                code,
                context,
                cr0,
                cr3,
                cr4,
                efer,
                cs_l,
            } => {
                write!(
                    f,
                    "hypervisor special-regs error ({code}) in {context}: \
                     cr0=0x{cr0:016x}, cr3=0x{cr3:016x}, cr4=0x{cr4:016x}, \
                     efer=0x{efer:016x}, cs.l={cs_l}"
                )
            }
            Self::FailEntry {
                hardware_entry_failure_reason,
                cpu,
            } => {
                write!(
                    f,
                    "KVM_EXIT_FAIL_ENTRY on cpu {cpu}: \
                     hardware_entry_failure_reason=0x{hardware_entry_failure_reason:016x}"
                )
            }
            Self::InternalError {
                suberror,
                ndata,
                data,
            } => {
                let kind = match *suberror {
                    1 => "KVM_INTERNAL_ERROR_EMULATION",
                    2 => "KVM_INTERNAL_ERROR_SIMUL_INTP",
                    3 => "KVM_INTERNAL_ERROR_DELIVERY_EVT",
                    4 => "KVM_INTERNAL_ERROR_UNEXPECTED_VECTOR_ENTRY",
                    _ => "UNKNOWN_SUBERROR",
                };
                write!(
                    f,
                    "KVM_EXIT_INTERNAL_ERROR ({kind}, suberror={suberror}, ndata={ndata}, \
                     data=[0x{:x}, 0x{:x}, 0x{:x}, 0x{:x}])",
                    data[0], data[1], data[2], data[3]
                )
            }
        }
    }
}

impl std::error::Error for HvError {}
