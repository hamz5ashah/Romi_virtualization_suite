# ADR-0008: KVM & Windows Hypervisor Platform (WHP) FFI Strategy

- **Status**: Partially Accepted (Option W1 `windows-sys` active for `M0-10`; Linux KVM crate choice `K1`/`K2` open while interim zero-crate FFI runs `M0-09`)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

`crates/romi-hv` (`ADR-0002`) defines the unified `Hypervisor`, `VirtualMachine`, and `Vcpu` traits implemented by `kvm` (`#[cfg(target_os = "linux")]`) and `whp` (`#[cfg(target_os = "windows")]`). All non-backend modules enforce `#![forbid(unsafe_code)]`, while only the two backend modules interact with OS hypervisor APIs.

Per Charter Section 6 and `docs/third-party.md`, any crate outside the pre-approved table requires an ADR with a license and security review before entering `Cargo.toml`. Therefore, M0-08 creates `crates/romi-hv` with **zero third-party crates** and `STUB(romi)` backend stubs until Syed Hamza Ali Shah approves the FFI dependency choice below.

## Options Evaluated — Linux KVM (`/dev/kvm`)

### Option K1: Raw `ioctl`s via minimal `libc` crate

- **Mechanism**: Add `libc` (`MIT OR Apache-2.0`, `cfg(target_os = "linux")`-only) for `open`, `close`, `ioctl`, `mmap`, and `munmap`, paired with ~150 lines of in-house `#[repr(C)]` KVM ABI structs (`kvm_userspace_memory_region`, `kvm_run`, `kvm_regs`, `kvm_sregs`) verified against Linux UAPI headers.
- **Pros**: Single leaf dependency (`libc`), minimal supply-chain footprint, exact control over `ioctl` error paths and `KVM_RUN` mmap lifetime invariants, zero transitive macro/trait bloat.
- **Cons**: Requires maintaining ~150 lines of in-house `#[repr(C)]` KVM ABI struct definitions and compile-time size/offset assertions.

### Option K2: `rust-vmm` crates (`kvm-ioctls` + `kvm-bindings` + `vmm-sys-util`)

- **Mechanism**: Depend on `rust-vmm/kvm-ioctls` and `kvm-bindings` (`Apache-2.0` / `BSD-3-Clause`).
- **Pros**: Battle-tested UAPI bindings generated from Linux kernel headers; covers edge ioctls (`KVM_GET_SUPPORTED_CPUID`, `KVM_CREATE_IRQCHIP`) out of the box.
- **Cons**: Pulls a wider transitive graph (`kvm-ioctls`, `kvm-bindings`, `vmm-sys-util`, `libc`, `bitflags`), wraps its own `VmFd`/`VcpuFd` abstractions that duplicate parts of `romi-hv`, and increases audit/SBOM surface.

### Option K3: Zero-crate inline `extern "C"` glibc symbols

- **Mechanism**: Declare `extern "C" { fn open(...); fn ioctl(...); fn mmap(...); }` directly inside `crates/romi-hv/src/kvm.rs` without `libc`.
- **Cons**: Fragile across C types (`c_ulong` ioctl request signatures, `off_t`, `O_CLOEXEC` flags) if musl or non-glibc Linux targets are ever introduced.

## Options Evaluated — Windows Hypervisor Platform (`WinHvPlatform.dll`)

### Option W1: `windows-sys` (`MIT OR Apache-2.0`, strictly scoped features)

- **Mechanism**: Add `windows-sys` under `[target.'cfg(target_os = "windows")'.dependencies]` with ONLY `Win32_Foundation` and `Win32_System_Hypervisor` features enabled. Load or link `WinHvPlatform.dll` functions (`WHvGetCapability`, `WHvCreatePartition`, `WHvSetupPartition`, `WHvMapGpaRange`, `WHvUnmapGpaRange`, `WHvCreateVirtualProcessor`, `WHvRunVirtualProcessor`, `WHvGetVirtualProcessorRegisters`, `WHvSetVirtualProcessorRegisters`).
- **Pros**: Official Microsoft-generated pure FFI bindings (structs, `HRESULT` constants, and `extern "system"` prototypes only — no runtime wrappers or COM layers), permissive `MIT OR Apache-2.0` license.
- **Cons**: Brings in `windows-targets` + arch import lib crates (`windows_x86_64_msvc` / `windows_x86_64_gnu`) inside `Cargo.lock` and SBOM.

### Option W2: Zero-crate in-house `#[repr(C)]` + dynamic `LoadLibraryW("WinHvPlatform.dll")`

- **Mechanism**: Declare the ~12 WHP structs and `extern "system"` function pointers directly in `crates/romi-hv/src/whp.rs` using `kernel32.dll` `LoadLibraryExW` / `GetProcAddress`, allowing Romi to report a clean diagnostic even on older Windows builds lacking `WinHvPlatform.dll`.
- **Pros**: Zero third-party Windows crates; delay-loads cleanly when WHP is disabled.
- **Cons**: Hand-maintaining large packed/aligned WHP union structs (`WHV_RUN_VP_EXIT_CONTEXT`, `WHV_REGISTER_VALUE`) risks subtle ABI drift unless cross-checked against `WinHvPlatform.h`.

## Decision (Proposed for Approval)

1. **Linux KVM (`Option K1` proposed vs `Option K2`, interim `Option K3`)**: Recommend **`libc`** (`MIT OR Apache-2.0`, Linux target-only) with an audited in-house `kvm_abi` module and static layout assertions (`size_of` / `offset_of`). Currently `crates/romi-hv/src/kvm.rs` uses `Option K3` (validated in CI run `48307294230`) until Syed Hamza Ali Shah explicitly switches to `Option K1` (`libc`) or `Option K2` (`rust-vmm`).
2. **Windows WHP (`Option W1`, active for `M0-10`)**: Use **`windows-sys`** (`0.59`, `MIT OR Apache-2.0`, Windows target-only, restricted strictly to `Win32_Foundation`, `Win32_System_Hypervisor`, and `Win32_System_LibraryLoader` features) for WHP ABI types/constants paired with dynamic `LoadLibraryW("WinHvPlatform.dll")` / `GetProcAddress` loading so `whp_guest` and `cargo test --workspace` never fail at PE load time (`STATUS_DLL_NOT_FOUND`) when `HypervisorPlatform` is disabled.
3. **Rule Enforcement**: Linux crates (`libc`/`rust-vmm`) remain excluded from `crates/romi-hv/Cargo.toml` until owner confirmation; Windows-only `windows-sys` is documented in `docs/third-party.md` and audited by `cargo-deny`, `cargo-audit`, and CycloneDX SBOM generation.

## Consequences

- `cargo-deny` (`tools/deny.toml`) and `cargo-audit` verify zero GPL/AGPL or vulnerable transitive crates once approved.
- `unsafe` stays isolated strictly inside `crates/romi-hv/src/kvm.rs` and `crates/romi-hv/src/whp.rs`, with mandatory `// SAFETY:` comments on every `unsafe` block and `#![forbid(unsafe_code)]` on every other module.
