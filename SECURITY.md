# Security Policy (`SECURITY.md`)

## Security Posture

Romi treats every byte originating from a guest virtual machine — MMIO writes, PIO accesses, DMA descriptors, virtual disk metadata, guest agent frames, clipboard payloads, and network packets — as untrusted and potentially hostile.

## Isolation Controls

- One sandboxed `romi-vmm` process per running VM.
- Linux sandbox: user namespaces, strict `seccomp-bpf` syscall allow-list, Landlock filesystem restrictions, and cgroups v2 resource limits.
- Windows sandbox: AppContainer / low-integrity token, Job Object resource/process caps, and process mitigations (CFG, CET shadow stacks, ACG where compatible with WHP).
- Core VMM crates enforce `#![forbid(unsafe_code)]`; unsafe FFI/hypervisor bindings are isolated to small audited crates with documented safety invariants.
- Secrets (disk encryption keys, API tokens, vTPM seeds) are zeroized on drop, stored in locked memory, and persisted exclusively via OS key stores (DPAPI / Windows Credential Manager, Linux `libsecret`).

Copyright (c) 2026 Syed Hamza Ali Shah

## Coordinated Vulnerability Disclosure

If you discover a security vulnerability in Romi (especially a VM escape, sandbox bypass, privilege escalation in `romi-helper`, or memory corruption in any device/disk/network parser):

1. Do not open a public issue with exploit details.
2. Contact the owner and maintainer, Syed Hamza Ali Shah (`syedhamzaalishah31324@gmail.com`, GitHub `@hamz5ashah`), privately.
3. Include reproduction steps, affected component (`romi-vmm`, `romi-devices`, `romi-disk`, `romi-net`, `romi-helper`, `romi-api`), and host OS details.
4. Target acknowledgment: within 72 hours; coordinated disclosure window: 90 days.
