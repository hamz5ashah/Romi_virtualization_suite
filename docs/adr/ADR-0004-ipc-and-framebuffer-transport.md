# ADR-0004: Versioned Local IPC Protocol & Framebuffer Transport

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

Both `romi` (Qt 6 C++17) and `romictl` (Rust) must control `romid` with identical semantics while never blocking the UI main thread over 16 ms. Guest display output (4K/8K, high refresh rates) must add under one frame of latency.

## Decision

- **Control plane**: Length-prefixed, explicitly versioned binary RPC + event stream over user-only Unix domain sockets (`0600` on Linux) and DACL-restricted named pipes (Windows).
- **Display data plane**: OS shared-memory handles (`memfd` / DMA-BUF on Linux, DXGI / Win32 shared sections on Windows) with compact dirty-rectangle notifications over IPC so framebuffers are presented directly on the host GPU (Vulkan/OpenGL on Linux, Direct3D on Windows) without copying pixel buffers through `romid`.
- **Automation API (`romi-api`)**: Loopback-only (`127.0.0.1` / `::1`) REST + SSE stream authenticated with high-entropy bearer tokens, strict input validation, rate limiting, audit logging, and zero wildcard CORS.

## Alternatives Considered

- **HTTP/JSON for GUI display transport**: Rejected due to copy/serialization latency violating the `< 1 frame` budget.
- **Embedding Qt inside `romi-vmm`**: Rejected under `ADR-0001`.

## Security Impact

Every local socket/pipe connection verifies peer identity (`SO_PEERCRED` / `GetNamedPipeClientProcessId`). The UI process receives read-only framebuffer handles and never maps arbitrary guest RAM.

## Consequences

- Shared golden schema vectors test C++17 and Rust encoder/decoder parity in CI.
