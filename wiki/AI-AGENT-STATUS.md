# AI Agent Status — SigmaOS Recovery System

## Component identity

- **Repository:** `SigmaOS-recovery-system`
- **Domain:** Snapshot / recovery management
- **Language:** Rust
- **Binary:** `sigmaos-recovery`

## Rules for AI agents working in this repo

1. `#![forbid(unsafe_code)]` must remain at the crate root. Never remove it.
2. Use `tracing::info!`, `tracing::warn!`, `tracing::debug!` — not `log::`, `eprintln!`, or `println!` for log output.
3. Set log level via `SIGMAOS_LOG` env-var, not `RUST_LOG`.
4. Write all state files atomically: write to `.tmp` path, then `fs::rename`.
5. All new external binary invocations must have an env-var override (follow the `SIGMA_PKG_INSTALL_BIN` pattern).
6. No plaintext credentials anywhere in source, tests, or CI config.
7. SigmaOS identity only in user-facing output — no references to external project names.
8. Keep `CHANGELOG.md` updated under `## [Unreleased]` or the next version heading.
9. All tests follow the AAA pattern. Property tests run 256 iterations minimum.
10. `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must all pass before committing.
11. Never create release tags. Push directly to `main`.
12. `COMPONENT.toml` is the machine-readable contract — keep `[cross_references]` and `[capabilities]` current.

## Current implementation state

See [STATUS.md](STATUS.md) for capability matrix and test coverage summary.
