#![forbid(unsafe_code)]

use std::fmt;

/// Convenience result alias for hypervisor operations.
pub type HvResult<T> = Result<T, HvError>;

/// Errors returned by the `romi-hv` hypervisor abstraction layer.
#[derive(Clone, PartialEq, Eq)]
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
    /// Linux guest kernel image (`bzImage`) or boot layout validation failed.
    InvalidKernelImage(String),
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

fn code_as_u32(code: i32) -> u32 {
    u32::from_ne_bytes(code.to_ne_bytes())
}

impl fmt::Debug for HvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMemoryMapping(msg) => {
                f.debug_tuple("InvalidMemoryMapping").field(msg).finish()
            }
            Self::SlotAlreadyMapped(slot) => {
                f.debug_tuple("SlotAlreadyMapped").field(slot).finish()
            }
            Self::SlotNotMapped(slot) => f.debug_tuple("SlotNotMapped").field(slot).finish(),
            Self::MemoryOverlap { guest_addr, size } => f
                .debug_struct("MemoryOverlap")
                .field("guest_addr", &format_args!("0x{guest_addr:x}"))
                .field("size", size)
                .finish(),
            Self::VcpuAlreadyExists(id) => f.debug_tuple("VcpuAlreadyExists").field(id).finish(),
            Self::VcpuNotFound(id) => f.debug_tuple("VcpuNotFound").field(id).finish(),
            Self::MemoryAccessOutOfBounds { addr, size } => f
                .debug_struct("MemoryAccessOutOfBounds")
                .field("addr", &format_args!("0x{addr:x}"))
                .field("size", size)
                .finish(),
            Self::PermissionDenied { addr, access } => f
                .debug_struct("PermissionDenied")
                .field("addr", &format_args!("0x{addr:x}"))
                .field("access", access)
                .finish(),
            Self::InvalidKernelImage(msg) => {
                f.debug_tuple("InvalidKernelImage").field(msg).finish()
            }
            Self::NotImplemented { marker, detail } => f
                .debug_struct("NotImplemented")
                .field("marker", marker)
                .field("detail", detail)
                .finish(),
            Self::UnsupportedApiVersion { found, expected } => f
                .debug_struct("UnsupportedApiVersion")
                .field("found", found)
                .field("expected", expected)
                .finish(),
            Self::BackendFailure { code, context } => f
                .debug_struct("BackendFailure")
                .field(
                    "code",
                    &format_args!("0x{:08X} ({code})", code_as_u32(*code)),
                )
                .field("context", context)
                .finish(),
            Self::InvalidSpecialRegs {
                code,
                context,
                cr0,
                cr3,
                cr4,
                efer,
                cs_l,
            } => f
                .debug_struct("InvalidSpecialRegs")
                .field(
                    "code",
                    &format_args!("0x{:08X} ({code})", code_as_u32(*code)),
                )
                .field("context", context)
                .field("cr0", &format_args!("0x{cr0:016x}"))
                .field("cr3", &format_args!("0x{cr3:016x}"))
                .field("cr4", &format_args!("0x{cr4:016x}"))
                .field("efer", &format_args!("0x{efer:016x}"))
                .field("cs_l", cs_l)
                .finish(),
            Self::FailEntry {
                hardware_entry_failure_reason,
                cpu,
            } => f
                .debug_struct("FailEntry")
                .field(
                    "hardware_entry_failure_reason",
                    &format_args!("0x{hardware_entry_failure_reason:016x}"),
                )
                .field("cpu", cpu)
                .finish(),
            Self::InternalError {
                suberror,
                ndata,
                data,
            } => f
                .debug_struct("InternalError")
                .field("suberror", suberror)
                .field("ndata", ndata)
                .field("data", data)
                .finish(),
        }
    }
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
            Self::InvalidKernelImage(msg) => write!(f, "invalid kernel image: {msg}"),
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
                let hex = code_as_u32(*code);
                write!(
                    f,
                    "hypervisor backend error (0x{hex:08X} / {code}) in {context}"
                )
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
                let hex = code_as_u32(*code);
                write!(
                    f,
                    "hypervisor special-regs error (0x{hex:08X} / {code}) in {context}: \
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_failure_formats_hex_in_display_and_debug() {
        let err = HvError::BackendFailure {
            code: 0xC037_0008_u32 as i32,
            context: "ERROR_VID_PARTITION_ALREADY_EXISTS in WHvMapGpaRange",
        };
        assert_eq!(
            format!("{err}"),
            "hypervisor backend error (0xC0370008 / -1070137336) in ERROR_VID_PARTITION_ALREADY_EXISTS in WHvMapGpaRange"
        );
        assert!(format!("{err:?}").contains("0xC0370008"));

        let einval = HvError::BackendFailure {
            code: 22,
            context: "EINVAL in KVM_CREATE_VM",
        };
        assert!(format!("{einval}").contains("0x00000016"));
        assert!(format!("{einval:?}").contains("0x00000016"));

        let img_err = HvError::InvalidKernelImage(
            "bad magic; header[protocol_version=0x020f, relocatable_kernel=0]".to_owned(),
        );
        assert_eq!(
            format!("{img_err}"),
            "invalid kernel image: bad magic; header[protocol_version=0x020f, relocatable_kernel=0]"
        );
        assert!(format!("{img_err:?}").contains("InvalidKernelImage"));
    }
}
