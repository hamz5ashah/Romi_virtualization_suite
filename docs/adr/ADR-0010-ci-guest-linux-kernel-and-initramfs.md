# ADR-0010: CI Guest Linux Kernel & Tiny Initramfs Acquisition (M1)

- **Status**: Proposed (M1 — awaiting Syed Hamza Ali Shah approval before adding any download/build step or kernel loader code)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

After `M1-01` (64-bit long mode) and `M1-02` (16550A serial UART + shared `PortIoBus`), upcoming M1 deliverables boot an unmodified Linux x86-64 guest kernel (`bzImage` / `vmlinux`) with a minimal `initramfs` (`initramfs.cpio.gz`) to an automated serial-console (`ttyS0`) banner on **both** `ubuntu-24.04` (KVM) and `windows-2025` (WHP) inside GitHub Actions.

This introduces four hard governance, licensing, and engineering constraints (`CHARTER.md`, `docs/third-party.md`, `ADR-0006`):

1. **No binaries in Git**: Kernel images (`bzImage`, `vmlinux`), initramfs archives (`*.cpio*`), or precompiled ELF/BusyBox binaries must never be committed to the repository.
2. **Cryptographic provenance & pinning**: Every upstream tarball, package, or test fixture fetched by CI must originate from an authentic upstream source and be verified against an exact pinned **SHA-256** digest before use.
3. **GPL-2.0 separation & notices**: The Linux kernel is licensed under `GPL-2.0-only` (with `Linux-syscall-note`), and BusyBox (if used) is `GPL-2.0-only`. Romi is proprietary (see `LICENSE`). The Linux kernel and any GPL initramfs content are external CI test inputs, never distributed with Romi; if Romi ever ships a kernel or guest image, `GPL-2.0` obligations apply to that component and need separate review. CI guest test images must remain cleanly isolated external test inputs — never linked into, statically embedded (`include_bytes!`) inside, or redistributed with Romi binaries — while still preserving accurate `GPL-2.0` license notices and exact source correspondence.
4. **Identical artifact on both OS runners**: `ubuntu-24.04` (KVM) and `windows-2025` (WHP) must boot the **exact same kernel + initramfs bytes** (verified by the same SHA-256 digests) so any CI divergence exposes hypervisor/VMM bugs rather than kernel build differences.

## Candidate Sources Evaluated

### Option A: Distribution Prebuilt Kernel & Initramfs (e.g., Alpine Linux `linux-virt`, Debian `linux-image-cloud-amd64`, Ubuntu Cloud Kernel)

- **Mechanism**: Fetch an upstream distribution kernel package (`.apk` / `.deb`) plus distro `initramfs` over HTTPS, verify package index/tarball SHA-256, and extract `vmlinuz`/`initrd`.
- **Strengths**:
  - Zero kernel compile time in CI (~5 seconds to fetch and extract).
  - Signed by distribution release keys.
- **Weaknesses**:
  - Distro mirrors frequently drop older patch releases (`6.12.x-r0 -> 6.12.y-r0`), causing pinned SHA-256 URLs to 404 unexpectedly.
  - Generic distro kernels enable hundreds of modules, ACPI/PCI assumptions, and initramfs scripts (`udev`, filesystem probes) that slow down M1 boot tests and bloat failure surface before full PCI/ACPI emulation is implemented.
  - Windows runners lack native `apk`/`dpkg` extraction tools unless extra MSYS/tar tooling is scripted per OS.

### Option B: External MicroVM CI Blobs (e.g., Firecracker / Cloud Hypervisor S3 Guest Kernel Buckets)

- **Mechanism**: Download prebuilt microVM `vmlinux` binaries from third-party S3 buckets (e.g., `s3.amazonaws.com/spec.ccfc.min`).
- **Strengths**:
  - Small footprint and instant download.
- **Weaknesses**:
  - **Unclear GPL-2.0 provenance**: Some prebuilt S3 blobs are hosted separately from the exact source tarball and `.config` needed to reproduce them cleanly.
  - External third-party bucket retention is outside Romi's control.
  - Several microVM images strip the x86 `bzImage` setup header and legacy 16550 serial assumptions (expecting ELF direct boot + PVH / `virtio-mmio` or ACPI-less boot), limiting flexibility for testing standard x86 Linux boot protocols.

### Option C: Canonical `kernel.org` LTS Source Build in a Linux CI Prep Job + Tiny Proprietary/`0BSD` Static `/init` Initramfs, Shared as an Identical CI Artifact (with `actions/cache` / Optional Signed Release Cache)

- **Mechanism**:
  1. Pin an official upstream Linux LTS source tarball (`https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.12.<N>.tar.xz`) by exact **SHA-256** digest (cross-checked against `kernel.org` `sha256sums.asc`) plus a minimal text kernel config fragment (`tools/guest-kernel/romi-m1-x86_64.config`, enabling `CONFIG_64BIT`, `CONFIG_SERIAL_8250`, `CONFIG_SERIAL_8250_CONSOLE`, `CONFIG_PRINTK`, `CONFIG_BLK_DEV_INITRD`, `CONFIG_DEVTMPFS`, `CONFIG_BINFMT_ELF`).
  2. Build `initramfs.cpio.gz` using either a tiny zero-dependency static `/init` binary compiled from in-repo proprietary source (using `syscall`/`sys_reboot(POWER_OFF)` after printing `"ROMI INIT OK\n"` to `/dev/console`) or an audited `0BSD` Toybox static binary pinned by SHA-256 — avoiding BusyBox `GPL-2.0` userland entirely unless an interactive shell is later required.
  3. Run a single **`prepare-guest-kernel`** (`ubuntu-24.04`) CI job keyed by `actions/cache` (cache key = SHA-256 of upstream source URL/hash + kconfig text + init source + initramfs script), and upload the deterministic output bundle (`romi-m1-guest-kernel`: `bzImage`, `initramfs.cpio.gz`, `KERNEL_CONFIG`, `SHA256SUMS`, `NOTICE.GPL-2.0.txt`) via pinned `actions/upload-artifact`.
  4. Both **`rust-hv (ubuntu-24.04)`** and **`rust-hv (windows-2025)`** declare `needs: prepare-guest-kernel`, pull the **identical** `romi-m1-guest-kernel` artifact via pinned `actions/download-artifact`, verify `SHA256SUMS` independently on each OS (`sha256sum -c` on Ubuntu, `Get-FileHash -Algorithm SHA256` on PowerShell), and pass the file paths to the Rust boot tests via environment variable (e.g. `ROMI_TEST_KERNEL`, `ROMI_TEST_INITRAMFS`).

## Recommendation

Adopt **Option C (Canonical `kernel.org` LTS Source + Text Kconfig + Minimal Static `/init` Initramfs Built Once per Recipe Hash and Shared Identically to Linux & Windows CI Jobs)**.

*(Once validated, the immutable `romi-m1-guest-kernel` tarball produced by this workflow may optionally be mirrored to a tagged GitHub Release on `hamz5ashah/Romi_virtualization_suite` with a pinned output `SHA-256` in `.github/workflows/ci.yml` so PR builds skip even the ~2-minute compile cache miss while keeping 100% end-to-end verifiable build provenance.)*

### Summary of How Every Requirement Is Satisfied

| Requirement | Concrete Mechanism |
| :--- | :--- |
| **Provenance** | Official `https://cdn.kernel.org/pub/linux/kernel/v6.x/` LTS source tarball + in-repo text `kconfig` fragment + in-repo proprietary `/init` source (no opaque third-party prebuilt kernel blobs). |
| **SHA-256 Pinning** | Workflow pins upstream `linux-<ver>.tar.xz` SHA-256 at fetch time and generates/checks `SHA256SUMS` for `bzImage` and `initramfs.cpio.gz` before every KVM and WHP test execution. |
| **Zero Committed Binaries** | Only text files (`.config` fragment, tiny `/init` source, workflow manifest, and `SHA-256` constants) live in Git. `.gitignore` explicitly blocks `bzImage`, `vmlinux`, and `*.cpio*`, enforced by Studio tests. |
| **Identical Bytes Across OSes** | Single `prepare-guest-kernel` artifact (`romi-m1-guest-kernel`) uploaded once and downloaded by both `ubuntu-24.04` and `windows-2025`, ensuring bit-identical guest execution under KVM and WHP. |
| **GPL-2.0 Compliance & Notices** | `bzImage` and any GPL initramfs content are external CI test inputs passed via runtime path (`ROMI_TEST_KERNEL`), never `include_bytes!`-embedded or distributed with Romi. Every `romi-m1-guest-kernel` artifact bundles `NOTICE.GPL-2.0.txt` (full `GPL-2.0` license reference, exact upstream `kernel.org` version, source URL, tarball SHA-256, and `.config`), `docs/third-party.md` documents the CI-only boundary, and if Romi ever ships a kernel or guest image, `GPL-2.0` obligations apply to that component and need separate review. |

## Security Impact

- Rejecting unsigned/unverified external blobs eliminates supply-chain tampering of guest test kernels before parsing untrusted kernel headers or booting inside CI runners.
- Enforcing `ROMI_REQUIRE_HV=1` plus mandatory `SHA256SUMS` verification ensures CI fails loudly on corrupted downloads, missing artifacts, or missing KVM/WHP hardware virtualization.

## Consequences

- **Gate**: **No CI download/build step, kernel config, or kernel loader code is added until Syed Hamza Ali Shah explicitly approves this ADR.**
- **Implementation after approval**: Once approved, CI gains `prepare-guest-kernel` (or pinned Release artifact fetch after first reproducible build), `.gitignore` guards against binary commits, `docs/third-party.md` adds the CI-only GPL-2.0 fixture note, and the M1 kernel loader reads paths supplied by `ROMI_TEST_KERNEL` / `ROMI_TEST_INITRAMFS`.
