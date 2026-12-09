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
        }
    }
}

impl std::error::Error for HvError {}
