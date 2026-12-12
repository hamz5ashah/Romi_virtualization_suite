# ADR-0012: M1-04 Platform Discovery Tables (Minimal MP Table vs. Minimal ACPI) & Kernel Command Line

- **Status**: Accepted (2026-12-11, Syed Hamza Ali Shah) — Minimal Intel MP Table selected for `M1-04`; minimal ACPI MADT/XSDT deferred to `M2`
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

In `M1-04`, Romi boots an unmodified Linux `6.12.107` `x86-64` kernel via the x86 64-bit Linux boot protocol (`boot_params` / zero page + `load_addr + 0x200`) on **both** Linux KVM (`KVM_CAP_SPLIT_IRQCHIP`) and Windows WHP (`WHvX64LocalApicEmulationModeXApic`).

Per `ADR-0009`, `M1` guests run in **APIC mode** (in-hypervisor Local APIC at `0xFEE0_0000` + userspace I/O APIC at `0xFEC0_0000`) rather than PIC `ExtINT` mode because Microsoft WHP's `WHV_INTERRUPT_TYPE` has no `ExtINT` delivery variant. For the Linux kernel to discover the Local APIC, I/O APIC (`0xFEC0_0000`), and ISA interrupt routing (`IRQ0 -> GSI2`, `IRQ4 -> GSI4`) without a full UEFI/SeaBIOS firmware image, Romi must expose a platform discovery table in guest physical RAM.

## Options Evaluated

### Option 1: Minimal Intel MultiProcessor (MP) Specification 1.4 Table (ACCEPTED for `M1-04`)

- **Mechanism**: Populate an Intel MP Floating Pointer Structure (`"_MP_"`) in the BIOS read-only / EBDA scan window (`0xF0000` or `0x9FC00`) pointing to an MP Configuration Table (`"PCMP"`):
  - **1 Processor entry**: Local APIC ID `0`, LAPIC version `0x14`, BSP + usable flags.
  - **1 Bus entry**: Bus `0`, type `"ISA   "`.
  - **1 I/O APIC entry**: IOAPIC ID `1`, version `0x11`, usable, MMIO base `0xFEC0_0000`.
  - **I/O Interrupt Assignment entries**: edge-triggered ISA `IRQ0 -> IOAPIC pin 2` (timer override) and ISA `IRQ4 -> IOAPIC pin 4` (COM1 UART), plus optional standard ISA IRQs (`IRQ1 -> pin 1`, `IRQ3 -> pin 3`).
- **Kernel requirements**: `CONFIG_X86_LOCAL_APIC=y`, `CONFIG_X86_IO_APIC=y`, `CONFIG_X86_MPPARSE=y`, `CONFIG_ACPI=n`.
- **Strengths**:
  - ~140 bytes of deterministic table data with simple byte-sum checksums (`sum % 256 == 0`).
  - Zero AML interpreter, FADT, XSDT, or ACPI PM-timer port dependencies required in `M1-04`.
  - Keeps `tinyconfig` kernel build small and fast in CI (`prepare-guest-kernel`).

### Option 2: Minimal ACPI (`RSDP`, `XSDT`, `FADT`, `MADT`)

- **Mechanism**: Emit ACPI 2.0 `RSDP` (`0xE0000`..`0xFFFFF`), `XSDT`, minimal `FADT`, and `MADT` (`LAPIC`, `IOAPIC` at `0xFEC0_0000`, `IRQ0 -> GSI2` Interrupt Source Override) with `CONFIG_ACPI=y`.
- **Strengths**: Required for unmodified UEFI/Windows/generic distro kernels in `M2`/`M3`.
- **Weaknesses for `M1-04`**: Compiling `CONFIG_ACPI=y` pulls ACPICA and PCI/embedded-controller expectations into the minimal CI kernel and adds table surface unnecessary just to bring up `ttyS0` + `/init`.

## Decision

Adopt **Option 1 (Minimal Intel MP Specification 1.4 Table)** for **`M1-04`**, while keeping **Option 2 (ACPI MADT with `IRQ0 -> GSI2` override, per `ADR-0009`)** as the `M2` UEFI/OS milestone target.

### M1-04 Boot & Kernel Command Line Contract

- **Kernel entry**: Direct 64-bit protected/long-mode entry at `load_addr + 0x200` with `RSI = boot_params` GPA, `IF = 0`, GDT selectors `__BOOT_CS = 0x10` and `__BOOT_DS = 0x18`, and 4-level identity page tables covering guest RAM plus `0xFEC0_0000` (I/O APIC) and `0xFEE0_0000` (Local APIC).
- **Pinned kernel command line**:
  `console=ttyS0,115200 earlyprintk=serial,ttyS0,115200 panic=-1 reboot=t nokaslr tsc=reliable`
  - Any modification discovered during kernel bring-up must be recorded in this ADR before merging.
- **Clean reboot handling**: `/init` invokes `reboot(LINUX_REBOOT_CMD_RESTART)`. Both triple-fault (`reboot=t` -> `VmExit::Shutdown`) and 8042 keyboard reset (`0xFE` written to port `0x64` -> `VmExit::Shutdown`) terminate the M1-04 VMM run loop cleanly.

## Security Impact

- Bounds-checked `bzImage` setup-header parser (`0xAA55`, `"HdrS"`, protocol `>= 2.12`, `XLF_KERNEL_64`, `relocatable_kernel != 0`, `initrd_addr_max`) prevents malformed image headers from causing out-of-bounds guest memory writes in `#![forbid(unsafe_code)]` Rust.
- Static MP tables avoid exposing ACPI/AML surfaces during `M1`.

## Consequences

- `M1-04` emits the MP Floating Pointer Structure at `0xF0000` (with reserved BIOS ROM range in `e820_table`) and MP Config Table right beside it, verified by byte-sum checksum unit tests.
- `M2` will add ACPI `RSDP`/`XSDT`/`FADT`/`MADT` (including the `IRQ0 -> GSI2` override noted in `ADR-0009`) when EDK II UEFI boot begins.
