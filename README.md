Proprietary software. Source is publicly viewable for now; all rights reserved. Not open source.

# Romi

Desktop virtualization suite for Linux (KVM) and Windows (Windows Hypervisor Platform).

- **Owner & Maintainer:** Syed Hamza Ali Shah (`syedhamzaalishah31324@gmail.com`, `@hamz5ashah`)
- **License:** Proprietary — all rights reserved (see `LICENSE`). Not open source.

Copyright (c) 2026 Syed Hamza Ali Shah

## Repository Structure

- `crates/romi-hv` — Hypervisor trait abstraction, Linux KVM backend, Windows WHP stubs, and conformance test suite.
- `tools/design-studio` — Design tokens generator, annotated SVG wireframes, brand marks, and milestone ledger viewer.
- `ui/` — Native Qt 6 Widgets desktop shell boundary (held at the `M0-06` wireframe sign-off gate).
- `guest/` — Planned Linux and Windows guest tools and paravirtual drivers.
- `docs/` — Architecture Decision Records (`docs/adr/`), Threat Model v1 (`docs/threat-model/v1.md`), dependency policy (`docs/third-party.md`), and design specifications (`docs/design/`).
- `STATUS.md` & `FEATURES.md` — Honest progress ledger and deliverable acceptance matrix.
- `CHARTER.md` & `SECURITY.md` — Engineering charter, isolation model, and vulnerability disclosure policy.

## Building & Testing

### Rust Hypervisor Workspace

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace
```

When hardware `/dev/kvm` is available on Linux:

```bash
cargo test --workspace --test kvm_guest -- --ignored --exact kvm_real_mode_guest_prints_ok_and_halts --nocapture
```

### Design Studio

```bash
npm ci
npm run generate:tokens
npm run generate:wireframes
npm test
npm run lint
npm run build
```
