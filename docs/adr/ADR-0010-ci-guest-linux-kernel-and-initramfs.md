# ADR-0010: CI Guest Linux Kernel & Tiny Initramfs Acquisition (M1)

- **Status**: Accepted (2026-12-11, Syed Hamza Ali Shah) — Option C adopted with explicit M1-04 build, `/init`, `TODO` pin, and `.gitignore` conditions below *(CI download/kernel loader implementation begins in M1-04 only after M1-03)*
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

After `M1-01` (64-bit long mode, done), `M1-02` (16550A serial UART + `PortIoBus`, done), and `M1-03` (interrupts & timers), `M1-04` will boot an unmodified Linux x86-64 guest kernel (`bzImage` / `vmlinux`) with a minimal `initramfs` (`initramfs.cpio.gz`) to an automated serial-console (`ttyS0`) banner on **both** `ubuntu-24.04` (KVM) and `windows-2025` (WHP) inside GitHub Actions.

This introduces four hard governance, licensing, and engineering constraints (`CHARTER.md`, `docs/third-party.md`, `ADR-0006`):

1. **No binaries in Git**: Kernel images (`bzImage`, `vmlinux`), initramfs archives (`*.cpio`, `*.cpio.gz`), disk images (`*.img`), or precompiled ELF/BusyBox binaries must never be committed or tracked in the repository.
2. **Cryptographic provenance & pinning**: Every upstream tarball, package, or test fixture fetched by CI must originate from an authentic upstream source and be verified against an exact pinned **SHA-256** digest supplied by the owner from `kernel.org`'s signed `sha256sums.asc` before use; CI must fail on any digest mismatch.
3. **GPL-2.0 separation & notices**: The Linux kernel is licensed under `GPL-2.0-only` (with `Linux-syscall-note`). Romi is proprietary (see `LICENSE`). The Linux kernel and any GPL initramfs content are external CI test inputs, never distributed with Romi; if Romi ever ships a kernel or guest image, `GPL-2.0` obligations apply to that component and need separate review. CI guest test images must remain cleanly isolated external test inputs — never linked into, statically embedded (`include_bytes!`) inside, or redistributed with Romi binaries — while preserving accurate `GPL-2.0` license notices and exact source correspondence.
4. **Identical artifact on both OS runners**: `ubuntu-24.04` (KVM) and `windows-2025` (WHP) must boot the **exact same kernel + initramfs bytes** (verified by the same SHA-256 digests) so any CI divergence exposes hypervisor/VMM bugs rather than kernel build differences.

## Candidate Sources Evaluated

### Option A: Distribution Prebuilt Kernel & Initramfs (e.g., Alpine Linux `linux-virt`, Debian `linux-image-cloud-amd64`, Ubuntu Cloud Kernel)

- **Mechanism**: Fetch an upstream distribution kernel package (`.apk` / `.deb`) plus distro `initramfs` over HTTPS, verify package index/tarball SHA-256, and extract `vmlinuz`/`initrd`.
- **Weaknesses**:
  - Distro mirrors frequently drop older patch releases, causing pinned SHA-256 URLs to 404 unexpectedly.
  - Generic distro kernels enable hundreds of modules and PCI/ACPI assumptions that bloat M1 failure surface.

### Option B: External MicroVM CI Blobs (e.g., Firecracker / Cloud Hypervisor S3 Guest Kernel Buckets)

- **Mechanism**: Download prebuilt microVM `vmlinux` binaries from third-party S3 buckets.
- **Weaknesses**:
  - Third-party bucket retention is outside Romi's control and couples CI to external build configurations and source locations.

### Option C (ACCEPTED): Canonical `kernel.org` LTS Source (`make tinyconfig` + Fragment) in a Linux CI Prep Job + Zero-`libc` Static `/init` Initramfs

- **Mechanism**:
  1. **Pinned kernel version (`6.12.107`), kernel.org GPG verification, and optional SHA-256 pin (`TODO` until `KERNEL_SHA256` file is supplied)**:
     - Pinned Linux LTS version: **`6.12.107`** (`linux-6.12.107.tar.xz` and detached signature `linux-6.12.107.tar.sign` from `https://cdn.kernel.org/pub/linux/kernel/v6.x/`).
     - Cryptographic verification follows the official `kernel.org` signature procedure (`gpg --locate-keys torvalds@kernel.org gregkh@kernel.org`, then `xz -cd linux-6.12.107.tar.xz | gpg --verify linux-6.12.107.tar.sign -`), failing immediately unless GPG reports a valid signature.
     - Upstream tarball SHA-256 status: **`TODO(M1-04): owner may supply exact SHA-256 from kernel.org signed sha256sums.asc in tools/guest-kernel/KERNEL_SHA256`**. Never invent or guess a digest: when `tools/guest-kernel/KERNEL_SHA256` exists, CI verifies exact equality and must **fail immediately on mismatch**; while absent, CI prints a warning plus the verified tarball and output SHA-256 digests in `$GITHUB_STEP_SUMMARY`.
  2. **Deterministic kernel build (`make tinyconfig` + `merge_config.sh`)**:
     - Run `make tinyconfig`, then merge the in-repo fragment (`tools/guest-kernel/romi-m1-x86_64.config`) using `scripts/kconfig/merge_config.sh` and `make olddefconfig`.
     - Required config symbols enabled in the fragment: `CONFIG_64BIT`, `CONFIG_PRINTK`, **`CONFIG_TTY`**, `CONFIG_SERIAL_8250`, `CONFIG_SERIAL_8250_CONSOLE`, `CONFIG_EARLY_PRINTK`, `CONFIG_BLK_DEV_INITRD`, **`CONFIG_RD_GZIP`**, `CONFIG_DEVTMPFS`, `CONFIG_BINFMT_ELF`, `CONFIG_X86_LOCAL_APIC`, `CONFIG_X86_IO_APIC`, and `CONFIG_X86_MPPARSE`, built with deterministic `KBUILD_BUILD_TIMESTAMP`, `KBUILD_BUILD_USER`, and `KBUILD_BUILD_HOST`.
  3. **Zero-`libc` `/init` initramfs (`initramfs.cpio.gz`)**:
     - Build `/init` from in-repo proprietary source (`tools/guest-kernel/init.c`) with **zero `libc` dependency**: raw Linux x86-64 syscalls compiled with `-nostdlib -static`, or Rust `#![no_std]`. `/init` creates `/dev/console` via `mknod(c 5 1)`, writes `"ROMI INIT OK\n"` to `/dev/console`, and issues `sys_reboot(LINUX_REBOOT_CMD_RESTART)` cleanly (`VmExit::Shutdown`).
  4. **Identical shared CI artifact**:
     - A single **`prepare-guest-kernel`** (`ubuntu-24.04`) job keyed by `actions/cache` uploads `romi-m1-guest-kernel` (`bzImage`, `initramfs.cpio.gz`, `KERNEL_CONFIG`, `SHA256SUMS`, `NOTICE.GPL-2.0.txt`) via pinned `actions/upload-artifact`.
     - Both **`rust-hv (ubuntu-24.04)`** and **`rust-hv (windows-2025)`** download the identical artifact, verify `SHA256SUMS` independently on Linux (`sha256sum -c`) and Windows (`Get-FileHash -Algorithm SHA256`), and pass paths via `ROMI_TEST_KERNEL` / `ROMI_TEST_INITRAMFS`.

## Decision & Accepted Conditions

Adopt **Option C (Canonical `kernel.org` LTS Source `6.12.107` built via `make tinyconfig` + `merge_config.sh` + zero-`libc` `/init` initramfs, shared identically across Linux & Windows CI jobs)** under these binding conditions approved on `2026-12-11`:

1. **No invented kernel digests (`TODO` placeholder in `KERNEL_SHA256`)**: Kernel `6.12.107` is verified via kernel.org GPG signature (`linux-6.12.107.tar.sign`); `tools/guest-kernel/KERNEL_SHA256` remains a `TODO` placeholder until supplied by Syed Hamza Ali Shah from `kernel.org`'s signed `sha256sums.asc`. When `KERNEL_SHA256` is present, CI must verify the SHA-256 and **fail immediately on mismatch**.
2. **`tinyconfig` + `merge_config.sh` build recipe**: Build with `make tinyconfig` followed by `scripts/kconfig/merge_config.sh` applying `tools/guest-kernel/romi-m1-x86_64.config`, explicitly including `CONFIG_TTY` and `CONFIG_RD_GZIP`.
3. **No `libc` in `/init`**: `/init` must have zero `libc` linkage — implemented with raw syscalls (`-nostdlib -static`, or Rust `#![no_std]`).
4. **Repository ignore & tracking test**: `.gitignore` explicitly excludes `bzImage`, `vmlinux`, `*.cpio`, `*.cpio.gz`, and `*.img`, enforced by an automated Studio test that fails if any such file is tracked in Git.
5. **Milestone sequence**: Implemented in `M1-04` after `M1-03` (`48918779000`) passed on both OSes.

### Summary of How Every Requirement Is Satisfied

| Requirement | Concrete Mechanism |
| :--- | :--- |
| **Provenance** | Official `https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.12.107.tar.xz` verified via kernel.org GPG `.sign` (`torvalds@kernel.org`, `gregkh@kernel.org`) + in-repo text `kconfig` fragment + zero-`libc` proprietary `/init` source. |
| **SHA-256 Pinning** | `tools/guest-kernel/KERNEL_SHA256` (`TODO` until supplied by owner from `kernel.org` `sha256sums.asc`); CI fails immediately on mismatch when present and verifies `SHA256SUMS` for `bzImage` and `initramfs.cpio.gz` on both OSes. |
| **Zero Committed Binaries** | `.gitignore` blocks `bzImage`, `vmlinux`, `*.cpio`, `*.cpio.gz`, `*.img`, enforced by Studio tests checking tracked/repo files. |
| **Identical Bytes Across OSes** | Single `prepare-guest-kernel` artifact (`romi-m1-guest-kernel`) uploaded once and downloaded by both `ubuntu-24.04` and `windows-2025`. |
| **GPL-2.0 Compliance & Notices** | `bzImage` and any GPL initramfs content are external CI test inputs passed via runtime path (`ROMI_TEST_KERNEL`), never `include_bytes!`-embedded or distributed with Romi; if Romi ever ships a kernel or guest image, `GPL-2.0` obligations apply to that component and need separate review. |

## Security Impact

- Verifying upstream kernel.org PGP signatures (`linux-6.12.107.tar.sign`) plus optional pinned tarball SHA-256 eliminates supply-chain tampering before building or booting test kernels in CI runners.
- Enforcing `ROMI_REQUIRE_HV=1` plus mandatory `SHA256SUMS` verification ensures CI fails loudly on corrupted downloads, missing artifacts, or missing KVM/WHP hardware virtualization.

## Consequences

- **Immediate (`M1-04`)**: CI `prepare-guest-kernel` caches and builds `linux-6.12.107` + `initramfs.cpio.gz` and prints SHA-256 digests so the owner can verify against `kernel.org`'s `sha256sums.asc` and commit `tools/guest-kernel/KERNEL_SHA256`.
