# ADR-0009: Interrupts and Timers Architecture (KVM & WHP)

- **Status**: Accepted (2026-12-11, Syed Hamza Ali Shah) — Option 3 adopted with explicit M1 scope and APIC-mode conditions below
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

`M1-01` establishes 64-bit long-mode execution across both `crates/romi-hv` backends (`kvm` on Linux and `whp` on Windows) using `set_sregs`/`set_regs` without firmware or interrupts, and `M1-02` implements the shared `PortIoBus` + NS16550A UART (`Done (tested)`). `M1-03` implements interrupts and timers before `M1-04` boots an unmodified Linux kernel to a serial console (`ttyS0`), followed by UEFI + Windows 10/11 in `M2`/`M3`:

- **Interrupt routing & delivery**: Legacy dual-8259A PIC (real-mode/early boot), I/O APIC (edge-triggered IRQs in M1 such as COM1 IRQ4 and PIT IRQ0), Local APIC (`xAPIC` / `x2APIC`, ICR IPIs, LVT entries, TPR/`CR8`, EOI), and MSI / MSI-X for NVMe and `e1000e`.
- **Guest timekeeping & timer interrupts**: Local APIC timer (one-shot, periodic, TSC-deadline), 8254 PIT (channel 0 IRQ0 + channel 2 speaker gate calibration), CMOS/MC146818 RTC (IRQ8), HPET, and ACPI PM timer (`0x608`).
- **vCPU blocking & wakeup**: Waking a vCPU halted in `HLT` when an external device or timer raises an interrupt, without missed wakeups or spin-waiting CPU overhead.

Because Romi targets strict Linux (`KVM`) and Windows (`WHP`) parity under `ADR-0002` with `#![forbid(unsafe_code)]` across all device models, we decide where the interrupt and timer emulation boundary sits for `M1-03` and beyond.

## Options Evaluated

### Option 1: Hypervisor-Accelerated LAPIC + Kernel PIT (`KVM_CREATE_IRQCHIP` vs. WHP `LocalApicEmulationMode`)

- **Linux KVM (`KVM_CREATE_IRQCHIP` + `KVM_CREATE_PIT2`)**: Places Local APIC, I/O APIC, dual 8259 PIC, and 8254 PIT inside the Linux kernel (`KVM`). Devices inject IRQs via `KVM_IRQ_LINE`, `KVM_SIGNAL_MSI`, or `KVM_IRQFD`.
- **Windows WHP (`WHvPartitionPropertyCodeLocalApicEmulationMode`)**: Enables WHP's in-hypervisor Local APIC (`WHvX64LocalApicEmulationModeXApic` or `X2Apic`). **Crucially, WHP emulates ONLY the Local APIC** — Microsoft WHP provides **no** in-hypervisor I/O APIC, **no** 8259A PIC, and **no** 8254 PIT/HPET.
- **Strengths**:
  - Zero userspace VMEXITs on high-frequency guest LAPIC accesses (EOI, TPR/`CR8`, IPIs, LAPIC timer calibration/re-arming).
  - Hypervisor natively handles `HLT` wakeup and interrupt windowing (`KVM_RUN` / `WHvRunVirtualProcessor`) when an interrupt targets a halted vCPU.
- **Weaknesses (if using full `KVM_CREATE_IRQCHIP`)**:
  - **Severe Linux/Windows asymmetry**: Full `KVM_CREATE_IRQCHIP` hides I/O APIC, PIC, and PIT inside the Linux kernel while Windows **must** emulate I/O APIC, PIC, and PIT in userspace. That produces two divergent IRQ routing, EOI resampling, PIT calibration, and snapshot state schemas (`KVM_GET_IRQCHIP` / `KVM_GET_PIT2` vs. custom Rust device state).

### Option 2: Fully Userspace APIC, I/O APIC, PIC, PIT, and HPET (`LocalApicEmulationModeNone` + no `KVM_CREATE_IRQCHIP`)

- **Mechanism**: Disable hypervisor LAPIC emulation on both KVM and WHP. Intercept `0xFEE0_0000` MMIO and `x2APIC` MSR writes (`0x800..0x8FF`) in userspace, track IRR/ISR/TMR/TPR in pure `#![forbid(unsafe_code)]` Rust, run timer threads for LAPIC/PIT/HPET, kick halted vCPUs via signal (`pthread_kill` / `WHvCancelRunVirtualProcessor`), and inject single pending vectors via `KVM_INTERRUPT` (+ `request_interrupt_window`) on KVM and `WHvX64RegisterPendingInterruption` (+ `WHvRunVpExitReasonX64InterruptWindow`) on WHP.
- **Strengths**:
  - 100% identical Rust code path, device state, snapshot format, and deterministic debuggability across Linux and Windows.
  - Zero dependence on kernel `KVM_GET_LAPIC` or WHP `WHvGetVirtualProcessorInterruptControllerState` binary layouts.
- **Weaknesses**:
  - **High VMEXIT overhead**: Linux SMP IPIs and Windows kernel workloads (frequent LAPIC EOI, TPR, and one-shot LAPIC/TSC-deadline timer re-arms) exit to userspace on every APIC access.
  - **Timer accuracy & `HLT` race complexity**: Userspace cross-thread vCPU kicks (`cancel` + interrupt-window exit + vector injection) add microseconds of jitter per tick and invite lost-wakeup races under high load, threatening `M7` idle-overhead (`< 2%` of 1 core) and responsiveness targets.

### Option 3 (Hybrid — ACCEPTED): Split-IRQCHIP / In-Hypervisor LAPIC on Both OSes + Shared Userspace I/O APIC, PIC, and PIT

- **Mechanism**:
  - **In-hypervisor on BOTH platforms (LAPIC + LAPIC Timer)**:
    - Linux KVM: Enable **`KVM_CAP_SPLIT_IRQCHIP`** (`KVM_ENABLE_CAP` with **24 I/O APIC routes**) instead of full `KVM_CREATE_IRQCHIP`, keeping **only the LAPIC** (and LAPIC timer + `HLT` wakeup + `KVM_SIGNAL_MSI` / `KVM_IRQFD`) in KVM while keeping PIC/IOAPIC/PIT in userspace.
    - Windows WHP: Enable **`WHvPartitionPropertyCodeLocalApicEmulationMode = WHvX64LocalApicEmulationModeXApic`** before `WHvSetupPartition`, injecting interrupts via **`WHvRequestInterrupt`**.
  - **Shared `#![forbid(unsafe_code)]` Rust userspace on BOTH platforms**:
    - Emulate dual **8259A PIC**, **I/O APIC** (24 GSI pins + redirection table at `0xFEC0_0000`), and **8254 PIT** once in `crates/romi-devices` (followed by RTC, HPET, and ACPI PM timer in later milestones).
    - When I/O APIC asserts an active vector, userspace asks the backend (`VirtualMachine::inject_interrupt`) to deliver the structured interrupt message (`vector`, `destination`, `destination_mode`, `delivery_mode`, `trigger_mode`) to the hypervisor LAPIC (`KVM_SIGNAL_MSI` on KVM split-irqchip; `WHvRequestInterrupt` on WHP).

## Decision & Accepted Conditions

Adopt **Option 3 (In-Hypervisor LAPIC via `KVM_CAP_SPLIT_IRQCHIP` with 24 I/O APIC routes + WHP `WHvX64LocalApicEmulationModeXApic`, paired with Shared Userspace I/O APIC, PIC, and PIT)** under the following explicit conditions approved on `2026-12-11`:

1. **Milestone mapping**:
   - `M1-02` = UART (`crates/romi-devices` `PortIoBus` + `Uart16550`, `Done (tested)`).
   - `M1-03` = Interrupts & timers (WHP MMIO `MOV` decoding per `ADR-0011`, trait in-hypervisor LAPIC + `inject_interrupt` + `KVM_EXIT_IOAPIC_EOI`, userspace `Ioapic` + `Pit8254` + `Pic8259`, and `"IRQ\n"` / `"TICK\n"` conformance tests).
   - `M1-04` = Linux guest kernel boot (`ADR-0010`), started only after `M1-03` is verified green on CI.
2. **M1 edge & MSI scope only (no level-triggered INTx in M1)**:
   - `M1` supports **edge-triggered legacy IRQs and MSI only**.
   - **Level-triggered `INTx` is explicitly out of scope until WHP EOI handling (`WHvRunVpExitReasonX64ApicEoi` / EOI exit notification & resample) is proven by a dedicated cross-backend test.** KVM's `KVM_EXIT_IOAPIC_EOI` exit is still wired cleanly in `traits.rs`/`kvm.rs` for readiness, and level-triggered mode writes to I/O APIC redirection entries are rejected or ignored during M1 until tested on WHP.
3. **APIC mode on both backends (`WHV_INTERRUPT_TYPE` check + MADT plan)**:
   - Guests run in **APIC mode** (I/O APIC + LAPIC) on **both** Linux KVM and Windows WHP rather than PIC `ExtINT` passthrough.
   - **Verified against Microsoft Windows Hypervisor Platform documentation (`WinHvPlatformDefs.h` / Microsoft Learn `WHV_INTERRUPT_TYPE`)**: `WHV_INTERRUPT_TYPE` defines only `WHvInterruptTypeFixed` (`0`), `WHvInterruptTypeLowestPriority` (`1`), `WHvInterruptTypeNmi` (`4`), `WHvInterruptTypeInit` (`5`), `WHvInterruptTypeSipi` (`6`), and `WHvInterruptTypeLocalInt1` (`9`) — **there is no `ExtINT` variant in `WHV_INTERRUPT_TYPE`**. Routing guest IRQs through the userspace I/O APIC (`Fixed`/`LowestPriority`) guarantees identical delivery semantics on KVM and WHP.
   - When `M1-04` / `M2` emits ACPI tables for guest OS boot, the **ACPI MADT (APIC table) will declare the I/O APIC (`0xFEC0_0000`) and the `IRQ0 -> GSI2` Interrupt Source Override** so guest kernels wire timer and UART IRQs cleanly in APIC mode.

### Rationale

1. **Performance without splitting device logic**: The latency-critical hot path — LAPIC EOI, TPR, IPIs, LAPIC timer interrupts, and `HLT` sleep/wakeup — stays inside the hypervisor on both Linux and Windows, avoiding userspace VMEXIT storms.
2. **Unified platform devices**: I/O APIC GSI routing, 8259 PIC state, and 8254 PIT channels live once in `#![forbid(unsafe_code)]` Rust and are unit-tested identically on Linux and Windows.
3. **Future `irqfd` / Virtio readiness**: `KVM_CAP_SPLIT_IRQCHIP` cleanly supports `KVM_IRQFD` + `KVM_IOEVENTFD` in `M7`, while WHP maps the same `InterruptMessage` abstraction directly to `WHvRequestInterrupt`.

## Windows / Linux Parity Cost

Choosing Option 3 keeps parity high while introducing four explicit, bounded cross-platform costs that `crates/romi-hv` absorbs:

1. **Backend interrupt-injection shim (`M1-03`)**:
   - Enables in-hypervisor LAPIC at VM creation (`KVM_CAP_SPLIT_IRQCHIP` with 24 routes on Linux; `WHvPartitionPropertyCodeLocalApicEmulationMode = WHvX64LocalApicEmulationModeXApic` set before `WHvSetupPartition` on Windows) and exposes `VirtualMachine::inject_interrupt(msg)` (`KVM_SIGNAL_MSI` on Linux; `WHvRequestInterrupt` on Windows), plus `VmExit::IoapicEoi { vector }` handling for `KVM_EXIT_IOAPIC_EOI` and `WHvRunVpExitReasonX64ApicEoi`.
2. **LAPIC snapshot state normalization (`M6`)**:
   - Suspend/resume (`M6`) must serialize and restore LAPIC architectural state into a single OS-neutral `LapicState` struct (`1024`-byte xAPIC register page + internal timer remaining count).
3. **Host timer precision & wake jitter (`M1`+)**:
   - Userspace PIT/RTC/HPET rely on monotonic host timers where active; M1-03 begins with deterministic PIT counter logic + hypervisor LAPIC timer.
4. **Dual-OS CI conformance gate (`M1-03`)**:
   - Both `ubuntu-24.04` (KVM) and `windows-2025` (WHP) execute the shared conformance tests under `ROMI_REQUIRE_HV=1`: UART THRE interrupt on IRQ4 via `Ioapic` (`"IRQ\n"`) and LAPIC one-shot timer wakeup from `HLT` (`"TICK\n"`).

## Security Impact

- Removing PIC/PIT/IOAPIC from KVM (`KVM_CAP_SPLIT_IRQCHIP`) eliminates historical Linux kernel attack surface in legacy in-kernel PIT/PIC emulators, moving those device models into `#![forbid(unsafe_code)]` Rust in `crates/romi-devices`.
- In-hypervisor LAPIC keeps only the Microsoft WHP / Linux KVM LAPIC state machine at hypervisor privilege, with bounded MMIO/MSI inputs validated in userspace before `KVM_SIGNAL_MSI` or `WHvRequestInterrupt`.

## Consequences

- **Accepted (`2026-12-11`)**: `M1-03` proceeds with `KVM_CAP_SPLIT_IRQCHIP` (24 routes) + WHP `LocalApicEmulationMode = XApic`, edge-triggered legacy IRQs and MSI only, and APIC-mode guest delivery matching `WHV_INTERRUPT_TYPE`.
- **Gate on level-triggered INTx**: No PCI level-triggered `INTx` delivery is enabled until WHP EOI handling is proven by an automated cross-OS test.
