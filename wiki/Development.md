# Development

## Prerequisites

- Rust stable (1.70+)
- `cargo`

## Build

```bash
cargo build
cargo build --release   # produces target/release/sigmaos-recovery
```

## Test

```bash
# Full test suite (unit + integration + property-based)
SIGMA_PKG_INSTALL_BIN=tests/mock_pkg_install.sh cargo test
```

## Lint

```bash
cargo fmt
cargo clippy -- -D warnings
```

## Mock installer

`tests/mock_pkg_install.sh` accepts `--yes <package>` and prints `installed <package>`. Set `SIGMA_PKG_INSTALL_BIN` to this path to run tests without root or a real package manager.

## Logging

Set `SIGMAOS_LOG=debug` (or `trace`) to see file-level tracing from `copy_directory` and backup methods.

## Principles

- `#![forbid(unsafe_code)]` at crate root — no unsafe code permitted
- Atomic writes for all state files: write `.tmp`, then `fs::rename`
- `tracing` for all logging; `SIGMAOS_LOG` env-var controls level
- AAA pattern in unit tests (Arrange / Act / Assert)
- FIRST properties for all test suites (Fast, Independent, Repeatable, Self-validating, Timely)

## CI

`.github/workflows/ci.yml` runs `fmt`, `clippy`, `build`, `test`, `audit` on every push and pull request to `main`. All jobs cache `~/.cargo/registry`, `~/.cargo/git`, and `target/` keyed on `Cargo.lock`.
