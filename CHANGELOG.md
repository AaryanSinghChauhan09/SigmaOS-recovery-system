# Changelog

All notable changes to SigmaOS recovery system are documented here.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) format and uses a rolling-release model — there are no release tags; every commit to `main` is immediately live.

## [0.2.0] - 2025-01-01

### Added
- `purge` CLI subcommand with `--dry-run` flag to delete trashed snapshots
- `--json` flag for `list` and `status` commands (pretty-printed JSON output)
- `SIGMA_PKG_INSTALL_BIN` environment variable override for package restore binary
- `tracing` / `tracing-subscriber` logging with `SIGMAOS_LOG` env-var level control
- `debug!` tracing spans in `copy_directory` and `backup_*` methods
- Snapshot directory created with mode `0700` on Unix systems
- `metadata.json` written atomically with mode `0600` (`.tmp` + rename)
- Snapshot `size` field now reflects actual disk usage (calculated after all backup operations)
- `[[bin]]` section in `Cargo.toml` so `cargo build --release` produces `sigmaos-recovery`
- Integration tests covering snapshot create, list, restore, delete, purge, and verify (8.1–8.6)
- Property-based tests (256 iterations) for `Snapshot` JSON round-trip, `parse_package_list`, `generate_snapshot_id` format, and `RecoveryStatus` JSON round-trip
- CI pipeline (`.github/workflows/ci.yml`) with fmt, clippy, build, test, and audit jobs
- `proptest` and `regex` dev-dependencies
- Wiki pages: Home, Architecture, Development, Changelog, STATUS.md, AI-AGENT-STATUS.md
- `[cross_references]` and `[capabilities]` sections in `COMPONENT.toml`

### Changed
- Replaced `env_logger` / `log` with `tracing` / `tracing-subscriber`
- `generate_snapshot_id` now returns `String` directly (no `Result`)
- `restore_packages` logs `warn!` on per-package failure and continues (no early return)
- `delete_snapshot` without `--force` moves to trash via `trash_dir()` (always sibling of snapshot dir)
- Removed unused `rand`, `anyhow`, `hex`, `sha2` dependencies
- Bumped version to `0.2.0`

### Fixed
- Snapshot `size` was always `0` because `metadata.json` was written before `calculate_directory_size`
- `rand = "0.10.4"` dependency was incompatible; removed in favour of deterministic ID generation

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS recovery system component
