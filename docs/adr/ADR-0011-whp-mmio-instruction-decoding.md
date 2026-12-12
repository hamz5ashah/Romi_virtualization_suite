# ADR-0011: WHP MMIO Instruction Decoding Strategy (`WinHvEmulation` vs. In-House Decoder)

- **Status**: Accepted (2026-12-11, Syed Hamza Ali Shah — Option 2 adopted for `M1-03`)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

Under Windows Hypervisor Platform (`WHP`), `WHvRunVirtualProcessor` reports unmapped guest memory accesses via `WHvRunVpExitReasonMemoryAccess` (`WHV_MEMORY_ACCESS_CONTEXT`). Unlike Linux KVM (`kvm_run.mmio.len` and `kvm_run.mmio.data`, which KVM decodes and populates in kernel space before exiting to userspace), `WHV_MEMORY_ACCESS_CONTEXT` provides only:

- `AccessInfo` (read/write/execute type)
- `Gpa` and `Gva`
- `InstructionByteCount` (`0..=16`) and `InstructionBytes: [u8; 16]`

It does **not** directly decode the transfer width (`1`, `2`, `4`, or `8` bytes), write operand value, or destination GP register for reads. To remove the M0 `STUB(romi):hv-whp-mmio-size` and `STUB(romi):hv-whp-mmio-value` placeholders cleanly in `M1-03`, `crates/romi-hv` must decode WHP MMIO exits.

## Options Evaluated

### Option 1: Delegate Every `MemoryAccess` Exit to `WinHvEmulation.dll` (`WHvEmulatorCreateEmulator` / `WHvEmulatorTryMmioEmulation`)

- **Mechanism**: Dynamically load `WinHvEmulation.dll` alongside `WinHvPlatform.dll`, register five `extern "system"` callback functions (`IoPortCallback`, `MemoryCallback`, `GetVirtualProcessorRegisters`, `SetVirtualProcessorRegisters`, `TranslateGvaPage`), and invoke `WHvEmulatorTryMmioEmulation`.
- **Strengths**:
  - Broad x86/x64 instruction coverage maintained by Microsoft (including string operations such as `movs`/`stos`, `xchg`, and `cmp` directly against MMIO).
- **Weaknesses**:
  - Adds an extra Windows-only `unsafe` FFI DLL surface with raw `*mut c_void` context pointers and recursive VM-exit callback reentry.
  - **Zero cross-platform unit testability on Linux**: `WinHvEmulation.dll` cannot execute in `cargo test` on Linux hosts (`ubuntu-24.04`), pushing decoder bugs solely onto Windows CI runs.
  - Larger opaque parser inside the hypervisor boundary.

### Option 2 (ACCEPTED): Minimal In-House `#![forbid(unsafe_code)]` Rust `MOV` Decoder in `crates/romi-hv`

- **Mechanism**: Implement a focused, bounded x86/x86-64 `MOV`-instruction decoder (`crates/romi-hv/src/mmio_decode.rs`) using `#![forbid(unsafe_code)]`, decoding only the `MOV` forms used by x86/x86-64 device drivers (I/O APIC, PCIe ECAM/BARs, virtio-mmio, firmware MMIO):
  - `0x88` / `0x89`: `MOV r/m{8,16,32,64}, r` (MMIO write from GP register)
  - `0x8A` / `0x8B`: `MOV r, r/m{8,16,32,64}` (MMIO read into GP register)
  - `0xC6 /0` / `0xC7 /0`: `MOV r/m{8,16,32,64}, imm{8,16,32}` (MMIO immediate write, including 64-bit sign-extended `imm32` under `REX.W`)
  - `0xA0..0xA3`: `MOV AL/AX/EAX/RAX, moffs` and `MOV moffs, AL/AX/EAX/RAX` (MMIO accumulator read/write)
  - Legacy prefixes (`0x66` operand-size override, `0x67` address-size override, segment overrides) and x86-64 `REX` prefixes (`REX.W`, `REX.R`), across CS widths `16-bit`, `32-bit`, and `64-bit`, supporting transfer sizes **`1`, `2`, `4`, and `8`**.
- **Strengths**:
  - **`#![forbid(unsafe_code)]` pure Rust**: Zero new `unsafe` code, zero new FFI callbacks, zero new external crates.
  - **Tested on every OS**: Decoding behavior, operand sizes, `REX` extension bits, high-byte legacy registers (`AH`/`CH`/`DH`/`BH`), immediate sign extension, and error paths are unit-tested on both Linux and Windows, plus verified end-to-end across `1/2/4/8`-byte reads and writes on both KVM and WHP in CI.
  - **Fail-closed surface**: Any unsupported opcode returns `HvError::BackendFailure` loudly instead of silently emulating unexpected MMIO patterns.
- **Weaknesses**:
  - Guest software using non-`MOV` instructions on unmapped MMIO pages (e.g., `rep movs` during `M2` UEFI/OS drivers, `xchg`, or `cmp [mmio], imm`) will trigger `HvError::BackendFailure` until explicitly added or `WinHvEmulation` is adopted behind a follow-up ADR.

## Decision

Adopt **Option 2 (Minimal In-House `#![forbid(unsafe_code)]` `MOV` Decoder in `crates/romi-hv/src/mmio_decode.rs`)** for `M1`.

If future UEFI (`M2`) or Windows (`M3`) drivers rely on `rep movs`, `xchg`, or arithmetic instructions directly on MMIO pages, Romi can extend the decoder or revisit Option 1 (`WinHvEmulation.dll`) via a subsequent ADR once a concrete guest instruction requires it.

## Security Impact

- Decoding untrusted `InstructionBytes` (`<= 16` bytes) in pure `#![forbid(unsafe_code)]` Rust with strict bounds checks prevents out-of-bounds reads/UB in the hypervisor boundary (`ADR-0001`).
- Returning explicit `HvError::BackendFailure` for unsupported opcodes ensures corrupted instruction streams fail closed.

## Consequences

- `STUB(romi):hv-whp-mmio-size` and `STUB(romi):hv-whp-mmio-value` are removed from `crates/romi-hv/src/whp.rs` and `STATUS.md`.
- `Vcpu::complete_mmio_read(value)` supplies MMIO read responses into the decoded target register on WHP (and into `kvm_run.exit.mmio.data` on KVM).
- Both KVM and WHP pass the shared `1`/`2`/`4`/`8`-byte MMIO read/write conformance test under `ROMI_REQUIRE_HV=1`.
