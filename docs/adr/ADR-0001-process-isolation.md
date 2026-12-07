# ADR-0001: Multi-Process Isolation Boundary (`romid`, `romi-vmm`, `romi`, `romictl`, `romi-helper`)

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

A monolithic hypervisor-plus-GUI process exposes the user desktop session, host credentials, and every other running virtual machine if a single virtual device model suffers a memory-safety or logic defect. Additionally, closing or crashing the desktop UI must never stop running VMs.

## Decision

Split Romi into five distinct binaries with strict privilege boundaries:

1. `romid`: Per-user unprivileged background daemon owning the VM library, scheduling, virtual networks, FD brokering, and control API. Never runs as root/Administrator.
2. `romi-vmm`: One OS-sandboxed process per running VM containing the vCPU run loop, guest memory map, device models, storage engine, and vTPM state.
3. `romi`: Separate Qt 6 Widgets (C++17) GUI client communicating with `romid` over local IPC.
4. `romictl`: Rust CLI with full feature parity to `romi`.
5. `romi-helper`: Narrow privileged helper invoked exclusively for bridged networking (TAP/NDIS), USB device binding, and installer/driver operations. No shell execution.

## Alternatives Considered

- **Monolithic GUI + VMM process**: Rejected because any UI crash terminates VMs and widens the guest-reachable attack surface.
- **Root-owned central daemon**: Rejected because a daemon bug escalates directly to host root/SYSTEM.

## Security Impact

A guest escape from a device model lands inside an unprivileged, per-VM sandbox (`userns` + `seccomp-bpf` + Landlock + cgroups v2 on Linux; AppContainer/low-integrity token + Job Object + CFG/CET/ACG on Windows) with pre-opened descriptors only.

## Consequences

- Requires a versioned local IPC protocol (`ADR-0004`) and OS shared-memory handles for zero-copy framebuffer presentation.
- Adds process spawn/lifecycle coordination in `romid`, tested from M1 onward.
