# ADR-0007: Lazy Memory Restore on Windows (File-Backed Sections vs. On-Demand GPA Mapping)

- **Status**: Proposed (M0 · Prototype Planned for M3/M6)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

Section 8 requires resuming or reverting an 8 GiB VM in **under 1 second** to a responsive guest and launching an instant clone in **under 2 seconds** — at least 10x faster than Workstation Pro. On Linux/KVM, `userfaultfd` (`UFFD_FEATURE_MINOR_SHMEM` / `UFFDIO_COPY`) provides a well-understood demand-paging hook for arbitrary compressed/encrypted snapshot blobs. Windows Hypervisor Platform (WHP) does **not** have `userfaultfd`, so Windows requires a deliberate memory-restore architecture that works cleanly with Hyper-V, VBS/HVCI, and AppContainer sandboxing without custom ring-0 drivers.

## Options Evaluated

### Option 1: File-Backed Win32 Section (`CreateFileMapping` + `MapViewOfFile(FILE_MAP_COPY)` -> `WHvMapGpaRange`)

- **Mechanism**: Store guest RAM snapshots in a page-aligned sparse file (`.rmem`) or aligned uncompressed region. On resume or instant clone, open the snapshot read-only, create a section via `CreateFileMappingW(PAGE_READONLY)`, map it into `romi-vmm` with `FILE_MAP_COPY` (Windows kernel Copy-on-Write), and register the host virtual address (HVA) range with `WHvMapGpaRange`.
- **Strengths**:
  - Zero userspace VMEXITs on cold guest page reads: the Windows kernel memory manager demand-pages 4 KiB / 64 KiB ranges directly from NTFS/NVMe into the SLAT/EPT table on hardware page fault.
  - Native OS-level Copy-on-Write (`FILE_MAP_COPY`) allows multiple instant clones to share clean physical pages with near-zero RAM duplication and sub-100 ms startup.
  - Works strictly in user mode under AppContainer with pre-opened section handles brokered by `romid`.
- **Trade-offs**:
  - Requires guest RAM pages on disk to be directly addressable (uncompressed, plaintext in the section file — or protected via host OS volume encryption / per-VM EFS, not custom per-cluster AES-256-XTS + zstd inside `.rvd`).

### Option 2: On-Demand GPA Mapping via WHP Unmapped-GPA Exits (`WHvRunVpExitReasonMemoryAccess`)

- **Mechanism**: Reserve guest RAM HVA space (`VirtualAlloc(MEM_RESERVE)`), leave GPA ranges initially unmapped in WHP (except the small hot working set: firmware/kernel vector tables + last-touched pages), and intercept `WHvRunVpExitReasonMemoryAccess` exits. On fault, decompress (`zstd`) and decrypt (`AES-256-XTS`) the enclosing 64 KiB chunk from `.rvd`, commit (`VirtualAlloc(MEM_COMMIT)`), map via `WHvMapGpaRange` (64 KiB–2 MiB granularity), and resume the vCPU while a background hydration thread streams remaining pages sequentially.
- **Strengths**:
  - Supports full end-to-end `.rvd` cluster encryption (AES-256-XTS), `zstd` compression, and BLAKE3 per-chunk verification on every faulted page.
  - Works uniformly across single-file `.romipkg` and encrypted snapshot trees.
- **Trade-offs**:
  - Higher per-fault overhead than kernel demand paging because each cold chunk incurs a WHP VMEXIT -> userspace decode -> `WHvMapGpaRange` syscall. Must batch faults (64 KiB–256 KiB chunks) and pre-populate the hot working set (~16–32 MiB recorded at suspend) to keep resume `< 1 s` without interactive stutter.

## Decision

Adopt a **Dual-Path Hybrid Architecture** behind a single `LazyMemoryBackend` trait in `crates/romi-vmm`:

1. **Unencrypted / Local Fast-Path (Default for local dev VMs & Instant Clones)**: Use **Option 1 (`CreateFileMapping` + `FILE_MAP_COPY`)** over a sparse page-aligned `.rmem` backing file paired with `.rvd` CoW disk layers. Instant clones share clean RAM pages across processes via OS CoW.
2. **Encrypted / Compressed Snapshots (`AES-256-XTS` + `zstd`)**: Use **Option 2 (64 KiB chunked on-demand `WHvMapGpaRange` + hot working-set pre-map + background hydration worker)** so encrypted VMs never write plaintext RAM to host storage while still achieving sub-second resume.

## Prototype & Verification Plan (Native Windows 11 + WHP + VBS)

Execute this 4-step spike in `crates/romi-bench` before finalizing M6:

1. **Phase 1 — Microbenchmark `WHvMapGpaRange` churn**: Measure latency of mapping 8 GiB in 64 KiB vs. 256 KiB vs. 2 MiB chunks under WHP with VBS/HVCI enabled, and verify `WHvRunVpExitReasonMemoryAccess` fault-handling latency per exit.
2. **Phase 2 — `FILE_MAP_COPY` CoW validation**: Verify that `MapViewOfFile(FILE_MAP_COPY)` + `WHvMapGpaRange` succeeds under Windows 10 22H2 and Windows 11 (23H2/24H2) WHP, that dirty guest writes trigger private CoW pages without mutating the backing snapshot file, and that two concurrent VMs share clean physical pages (verified via `QueryWorkingSetEx`).
3. **Phase 3 — Hot-set recording & background hydration**: Record dirty/accessed working set (~32 MiB) on suspend, pre-map it synchronously before vCPU resume, and measure time-to-first-responsive-input on an 8 GiB Linux desktop guest and an 8 GiB Windows 11 guest.
4. **Phase 4 — Go/No-Go Gate vs. Section 8**:
   - Target: 8 GiB resume `< 1.0 s` to responsive guest; instant clone `< 2.0 s`.
   - If Option 2 VMEXIT overhead exceeds the `< 1.0 s` budget on encrypted 8 GiB snapshots, evaluate increasing fault chunk size to 256 KiB and adding a dedicated Windows User-Mode Page Fault (`VirtualAlloc2` + guard/vectored handler) comparison before M6 freeze.

## Security Impact

- Option 1 pre-opens the read-only snapshot handle in `romid` and passes only the handle to the AppContainer-sandboxed `romi-vmm`; the VMM cannot open host paths or modify the immutable parent snapshot.
- Option 2 verifies BLAKE3 tags and decrypts AES-256-XTS pages in memory locked from paging (`VirtualLock` for keys, zeroize on drop); plaintext RAM is never written to disk.
