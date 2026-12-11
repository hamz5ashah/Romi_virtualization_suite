# ADR-0006: Third-Party Dependency Policy, Vendoring, and SBOM Gates

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

A desktop hypervisor processes hostile guest inputs and protects high-value developer environments. Unaudited transitive dependencies introduce supply-chain, memory-safety, and license compliance risk.

## Decision

Romi is proprietary software (`LICENSE`, all rights reserved, not open source). Implement the VMM, device models, `.rvd` storage engine, virtual switch/TCP-IP stack, ACPI/SMBIOS generation, snapshot engine, guest agents, GUI, installers, and updater in-house, with `publish = false` on every workspace crate.

Limit third-party dependencies strictly to the pre-approved exceptions documented in `docs/third-party.md` (Qt 6 LGPL dynamically linked, EDK II OVMF built from source, TPM 2.0 reference implementation, vetted AES-XTS/Argon2id/BLAKE3/zstd crates, short audited Rust std/crate allow-list, and OS APIs). Enforce:

- Pinned lockfiles and vendored dependencies for release builds.
- Automated `cargo-deny` (configured in `tools/deny.toml`, skipping unpublished proprietary workspace crates via `[licenses.private] ignore = true` while enforcing the third-party allow-list), `cargo-audit`, and CycloneDX SBOM generation in `.github/workflows/ci.yml`.
- Any crate outside the allow-list requires a new ADR; GPL/AGPL code requires explicit owner approval.

## Alternatives Considered

- **Unrestricted dependency adoption**: Rejected due to license contamination and CVE blast radius.

## Security Impact

Blocks unvetted transitive dependencies, catches advisories before merge, and produces a verifiable CycloneDX SBOM artifact per build.

## Consequences

- Maintainers must update `docs/third-party.md` and `tools/deny.toml` whenever an exception is approved.
