---
name: sigmaos-recovery-system-maintenance
description: "Maintain SigmaOS-recovery-system (system): SigmaOS system recovery and rollback system"
---

# SigmaOS-recovery-system Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-recovery-system` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-recovery-system` · **Version:** `0.2.0` · **Category:** `system` · **Maturity:** `implemented`
- **Primary Language:** `Rust` · **Source Files:** 6 (882 non-empty LOC) · **Dedicated Test Files:** 3
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** None declared
- **Depends On:** None declared
- **Test Evidence:** 22 tests green: 12 unit (snapshot create/list/restore/delete/purge/verify/JSON/status), 6 integration (snapshot size, ordering, mock restore, delete-to-trash, purge-trash, verify), 4 property tests at 256 cases each (Snapshot JSON round-trip, parse_package_list no-panic, generate_snapshot_id format, RecoveryStatus JSON round-trip); cargo fmt --all -- --check clean, cargo clippy --all-targets -- -D warnings clean, cargo build --release produces sigmaos-recovery
- **Next Milestone:** Maintain test parity and close open competitor gaps

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/error.rs`, `src/lib.rs`, `src/main.rs`, `src/recovery.rs`, `src/restore.rs`, `src/snapshot.rs`

## 3. Domain Rules & Open-Source OS Parity (CLI Utilities, Coreutils, Developer Tools & Libraries)

- **Competitor Parity Benchmarks (Internal Reference Only):** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Provide fast startup, deterministic exit codes, clean stdin/stdout/stderr separation, and `--json` output where applicable.
  - Stream large inputs incrementally without unbounded memory allocation.
  - Keep library logic (`src/lib.rs`) decoupled from CLI argument parsing (`src/main.rs`).
  - Test valid flags, invalid arguments, stdin/stdout pipes, and non-zero failure paths using AAA + FIRST.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- [ ] Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
