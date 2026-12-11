# ADR-0009: Interrupts and Timers Architecture (KVM & WHP)

- **Status**: Proposed (M1 — awaiting Syed Hamza Ali Shah approval before writing any interrupt/timer code)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

`M1-01` establishes 64-bit long-mode execution across both `crates/romi-hv` backends (`kvm` on Linux and `whp` on Windows) using `set_sregs`/`set_regs` without firmware or interrupts. Moving forward to `M1-02+` (booting an unmodified Linux kernel to an interactive 16550 UART shell, followed by UEFI + Windows 10/11 in `M2`/`M3`) requires interrupt controllers and timers:

- **Interrupt routing & delivery**: Legacy dual-8259A PIC (real-mode/early boot), I/O APIC (level- and edge-triggered IRQs such as COM1 IRQ4, PIT IRQ0, PCI INTx), Local APIC (`xAPIC` / `x2APIC`, ICR IPIs, LVT entries, TPR/`CR8`, EOI), and MSI / MSI-X for NVMe and `e1000e`.
- **Guest timekeeping & timer interrupts**: Local APIC timer (one-shot, periodic, TSC-deadline), 8254 PIT (channel 0 IRQ0 + channel 2 speaker gate calibration), CMOS/MC146818 RTC (IRQ8), HPET, and ACPI PM timer (`0x608`).
- **vCPU blocking & wakeup**: Waking a vCPU halted in `HLT` (or idle-loop `MWAIT` fallback) when an external device or timer raises an interrupt, without missed wakeups or spin-waiting CPU overhead.

Because Romi targets strict Linux (`KVM`) and Windows (`WHP`) parity under `ADR-0002` with `#![forbid(unsafe_code)]` across all device models, we must decide where the interrupt and timer emulation boundary sits before implementing `M1-02`.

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

### Option 3 (Hybrid): Split-IRQCHIP / In-Hypervisor LAPIC on Both OSes + Shared Userspace I/O APIC, PIC, PIT, and HPET

- **Mechanism**:
  - **In-hypervisor on BOTH platforms (LAPIC + LAPIC Timer)**:
    - Linux KVM: Enable **`KVM_CAP_SPLIT_IRQCHIP`** (`KVM_ENABLE_CAP`) instead of full `KVM_CREATE_IRQCHIP`, keeping **only the LAPIC** (and LAPIC timer + `HLT` wakeup + `KVM_SIGNAL_MSI` / `KVM_IRQFD`) in KVM while disabling kernel PIC/IOAPIC/PIT.
    - Windows WHP: Enable **`WHvPartitionPropertyCodeLocalApicEmulationMode = WHvX64LocalApicEmulationModeXApic`** (or `X2Apic` where guest/CPUID enables it), injecting interrupts via **`WHvRequestInterrupt`**.
  - **Shared `#![forbid(unsafe_code)]` Rust userspace on BOTH platforms**:
    - Emulate dual **8259A PIC**, **I/O APIC** (24 GSI pins + redirection table), **8254 PIT**, **MC146818 RTC**, **HPET**, and **ACPI PM timer** once in `romi-devices` / `romi-vmm`.
    - When PIC or I/O APIC asserts an active vector (legacy ExtINT/edge IRQ or PCI INTx level-triggered GSI), userspace asks the backend to deliver the structured interrupt message (`vector`, `dest`, `dest_mode`, `delivery_mode`, `trigger_mode`) to the hypervisor LAPIC (`KVM_SIGNAL_MSI` on KVM split-irqchip; `WHvRequestInterrupt` on WHP).

## Recommendation

Adopt **Option 3 (In-Hypervisor LAPIC via `KVM_CAP_SPLIT_IRQCHIP` + WHP `LocalApicEmulationMode`, paired with Shared Userspace I/O APIC, PIC, PIT, RTC, and HPET)**.

### Rationale

1. **Performance without splitting device logic**: The latency-critical hot path — LAPIC EOI, TPR, IPIs, LAPIC timer / TSC-deadline interrupts, and `HLT` sleep/wakeup — stays inside the hypervisor on both Linux and Windows, avoiding userspace VMEXIT storms.
2. **Unified platform devices**: The complex ACPI/PCI interrupt wiring (I/O APIC GSI routing table, dual 8259 PIC cascade, 8254 PIT channels, HPET, and COM1/PCIe IRQ lines) is implemented once in safe Rust and shared 1:1 between Linux and Windows.
3. **Future `irqfd` / Virtio readiness**: `KVM_CAP_SPLIT_IRQCHIP` cleanly supports `KVM_IRQFD` + `KVM_IOEVENTFD` in `M7`, while WHP maps the same `InterruptSink` abstraction directly to `WHvRequestInterrupt`.

## Windows / Linux Parity Cost

Choosing Option 3 keeps parity high while introducing four explicit, bounded cross-platform costs that `crates/romi-hv` must absorb:

1. **Backend interrupt-injection shim (~150–250 LOC per backend)**:
   - A minimal trait extension (proposed for `M1-02` once this ADR is approved) must enable in-hypervisor LAPIC at VM creation and expose `inject_interrupt(msg: MsiMessage)` (`address`, `data`, or structured LAPIC destination/vector/trigger fields) mapped to `KVM_SIGNAL_MSI` on Linux and `WHvRequestInterrupt` (`WHV_INTERRUPT_CONTROL`) on Windows.
   - `KVM_CAP_SPLIT_IRQCHIP` also requires routing KVM's `KVM_EXIT_IOAPIC_EOI` exits back into the userspace I/O APIC so level-triggered PCI lines can resample/re-assert after guest EOI; on WHP, level-triggered IOAPIC lines require either WHP EOI exit notifications (`WHvRegisterPendingEvent` / apic EOI interception if exposed) or explicit userspace EOI/resample synchronization for level-triggered PCI INTx vs. edge/MSI.
2. **LAPIC snapshot state normalization (`M6`)**:
   - Suspend/resume (`M6`) must serialize and restore LAPIC architectural state into a single OS-neutral `LapicState` struct (`1024`-byte xAPIC register page + internal timer remaining count). Linux uses `KVM_GET_LAPIC` / `KVM_SET_LAPIC`; Windows uses `WHvGetVirtualProcessorInterruptControllerState` / `WHvSetVirtualProcessorInterruptControllerState` (and `WHvGetVirtualProcessorState` / `WHvSetVirtualProcessorState` on newer builds). Any vendor layout mismatch between the two opaque blobs must be translated field-by-field in `kvm.rs` and `whp.rs`.
3. **Host timer precision & wake jitter (PIT / RTC / HPET)**:
   - While LAPIC timers run inside the hypervisor, userspace PIT/RTC/HPET rely on host OS timers (`timerfd` / `clock_nanosleep` with `CLOCK_MONOTONIC` on Linux vs. `CreateWaitableTimerExW(..., CREATE_WAITABLE_TIMER_HIGH_RESOLUTION)` on Windows). Both backends must expose sub-millisecond timer tolerance and measure drift in `M1`/`M7` benchmarks.
4. **Dual-OS CI conformance gate**:
   - Every new interrupt/timer feature requires a shared `conformance.rs` test executed under `ROMI_REQUIRE_HV=1` on both `ubuntu-24.04` (KVM) and `windows-2025` (WHP): 8254 PIT IRQ0 delivery, COM1 16550 UART TX/RX IRQ4 via I/O APIC, LAPIC one-shot timer wakeup from `HLT`, and level-triggered EOI resampling.

## Security Impact

- Removing PIC/PIT/IOAPIC from KVM (`KVM_CAP_SPLIT_IRQCHIP`) eliminates known historical Linux kernel attack surface in legacy in-kernel PIT/PIC emulators (`CVE` history in kernel `i8254`/`i8259`), moving them into `#![forbid(unsafe_code)]` Rust inside the sandboxed `romi-vmm` process (`ADR-0001`).
- In-hypervisor LAPIC keeps only the Microsoft WHP / Linux KVM LAPIC state machine at ring-0/hypervisor privilege, with bounded MMIO/MSI inputs validated in userspace before `KVM_SIGNAL_MSI` or `WHvRequestInterrupt`.

## Consequences

- **Gate**: No interrupt, APIC, I/O APIC, PIC, or PIT code is written until Syed Hamza Ali Shah approves this ADR.
- **Next step after approval (`M1-02`)**: Extend `crates/romi-hv` traits cleanly for split-irqchip / WHP `LocalApicEmulationModeXApic` setup and interrupt injection, and verify LAPIC timer + I/O APIC COM1 IRQ conformance on both `ubuntu-24.04` and `windows-2025`.
