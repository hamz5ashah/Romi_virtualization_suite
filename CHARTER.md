# Romi — Project Charter

Owner: Syed Hamza Ali Shah
Draft 1 · December 2026
Source attachment: `public/assets/aistudio/Romi____Master_Build_Prompt_1a8097e9.txt`

## Summary

Romi is a professional desktop virtualization suite for Windows 10/11 (x64) and Linux (x86-64), built as original work from scratch.
Technical identifiers use plain ASCII `romi`. Visual brand lockups use the custom-drawn vector anatomical heart mark (never system emoji fonts).

## Core Architecture (Final Unless Amended by ADR)

- Process model: `romid` (unprivileged user daemon), `romi-vmm` (one sandboxed process per VM), `romi` (Qt 6 C++17 GUI), `romictl` (CLI with full GUI parity), `romi-api` (loopback REST + event stream), `romi-helper` (narrow privileged helper).
- Hypervisor layer: Unified `Hypervisor` trait over Linux KVM and Windows Hypervisor Platform (WHP) to guarantee coexistence with Hyper-V, Core Isolation (VBS), and WSL2.
- Languages: Stable Rust (`#![forbid(unsafe_code)]` outside audited FFI/syscall crates) for core/VMM/daemon/CLI/agent; Qt 6 Widgets (C++17) for the native desktop UI.

## Non-Negotiable Rules

1. Original work only — zero VMware assets, strings, drivers, or UI imitation.
2. No fake progress — every item is strictly `Done (tested)`, `In progress`, `Planned`, or `Blocked`. Stubs marked `STUB(romi)` and tracked in `STATUS.md`.
3. Honest scope — document blockers with options, trade-offs, and a recommendation.
4. Security first — treat every byte from a guest as hostile.
5. Professional UI only — Section 10 design system; wireframes approved before building screens.
6. Small verified steps — build, test, and run after every change.
7. Privacy — zero telemetry, zero unrequested network calls.
