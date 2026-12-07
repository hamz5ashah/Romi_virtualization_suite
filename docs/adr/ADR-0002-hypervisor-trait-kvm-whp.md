# ADR-0002: Unified `Hypervisor` Trait over KVM (Linux) and WHP (Windows)

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

Romi must run identically on Linux (x86-64) and Windows 10 22H2 / Windows 11 (x64). On modern Windows systems, Hyper-V, Core Isolation (VBS/HVCI), and WSL2 are enabled by default. Private ring-0 VT-x/AMD-V drivers conflict with VBS, require EV + Microsoft attestation signing, and expand the host kernel attack surface.

## Decision

Define one Rust `Hypervisor` trait inside `crates/romi-hv` with two first-class backends:

- **Linux**: KVM (`/dev/kvm`).
- **Windows**: Windows Hypervisor Platform (`WinHvPlatform.dll`).

Both backends must pass the exact same conformance suite starting in M0 (minimal x86-64 guest writing to serial port `0x3F8`), followed by interrupt, timer, SMP, and CPUID parity tests in M1. A private VT-x/AMD-V kernel driver is deferred to an optional post-M8 research track gated on a dedicated coexistence and signing ADR.

## Alternatives Considered

- **Private VT-x/AMD-V kernel driver in M0**: Rejected due to VBS/WSL2 incompatibility and driver-signing blockers.
- **Wrapping QEMU/VirtualBox internals**: Rejected under Rule 1 (original work only) and security surface goals.

## Security Impact

Eliminates custom host ring-0 virtualization code. `unsafe` FFI/ioctl code is strictly confined to `crates/romi-hv` with documented safety invariants; all other core crates enforce `#![forbid(unsafe_code)]`.

## Consequences

- `romi-hv` must normalize APIC virtualization, MSR filtering, MMIO/PIO exit decoding, and CPUID masking across KVM and WHP.
- CI requires hardware-virtualization-capable Linux and Windows runners.
