# ADR-0003: Native `.rvd` Sparse Copy-on-Write Disk Format v1

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

To outperform Workstation Pro by >= 10x on snapshots, reverts, and clones while guaranteeing crash safety and cross-OS portability between Windows (NTFS) and Linux (ext4/btrfs/XFS), Romi requires an original native virtual disk format.

## Decision

Implement `.rvd` v1 in `crates/romi-disk` with:

- Immutable 4 KiB superblock with explicit format version, feature flags, and UUID.
- Dual A/B atomic metadata roots verified by BLAKE3 digests for crash-safe updates without journal replay ambiguity.
- 64 KiB default clusters indexed by two-level L1/L2 allocation tables, supporting sparse allocation, TRIM/UNMAP, online grow, and offline shrink/compact.
- Optional per-cluster `zstd` compression and per-cluster BLAKE3 integrity checksums.
- Constant-time Copy-on-Write (CoW) parent chains for snapshots and linked/instant clones, plus changed-block tracking (CBT) bitmaps for incremental backup.
- Optional cluster encryption using AES-256-XTS with data keys wrapped via Argon2id passphrase derivation and OS key stores (DPAPI / `libsecret`).

## Alternatives Considered

- **Using QCOW2 natively**: Rejected to avoid inheriting legacy format quirks and to keep CoW CBT, lazy memory coordination, and fuzzing cleanly owned in Rust.
- **Raw sparse host files**: Rejected because filesystem sparse behavior and snapshot primitives diverge across Windows and Linux.

## Security Impact

Every header, L1/L2 entry, and parent path is treated as untrusted input: canonical parent-path containment inside the VM directory, hard chain-depth cap (64), hard decompressed cluster cap, and continuous `cargo-fuzz` coverage in `crates/romi-fuzz`.

## Consequences

- Disk-only snapshot creation is an O(1) metadata fork targeting `< 200 ms`.
- VMDK, VHD/VHDX, VDI, QCOW2, raw, and OVF/OVA remain clean public-spec converters implemented in M6.
