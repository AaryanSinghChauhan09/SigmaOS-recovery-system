# SigmaOS Recovery System

SigmaOS system recovery and snapshot management. Create, restore, delete, and verify snapshots of system configuration and user data.

## Subcommand Reference

### `snapshot` — Create a snapshot

```bash
sigmaos-recovery snapshot <name> [--description <text>] [--include-user-data] [--include-packages]
```

| Flag | Description |
|------|-------------|
| `--description`, `-d` | Optional human-readable description |
| `--include-user-data`, `-u` | Include user data directory in snapshot |
| `--include-packages`, `-p` | Record installed package list |

### `list` — List snapshots

```bash
sigmaos-recovery list [--detailed] [--json]
```

| Flag | Description |
|------|-------------|
| `--detailed`, `-d` | Show size, date, and description per entry |
| `--json` | Print snapshot array as pretty-printed JSON |

### `restore` — Restore from snapshot

```bash
sigmaos-recovery restore <snapshot> [--dry-run] [--force]
```

| Flag | Description |
|------|-------------|
| `--dry-run`, `-d` | Show what would be restored without making changes |
| `--force`, `-f` | Skip automatic pre-restore backup |

### `delete` — Delete a snapshot

```bash
sigmaos-recovery delete <snapshot> [--force]
```

| Flag | Description |
|------|-------------|
| `--force`, `-f` | Permanently delete; default moves to trash |

### `status` — Show recovery status

```bash
sigmaos-recovery status [--detailed] [--json]
```

| Flag | Description |
|------|-------------|
| `--detailed`, `-d` | List all snapshots with dates |
| `--json` | Print status object as pretty-printed JSON |

### `purge` — Remove trashed snapshots

```bash
sigmaos-recovery purge [--dry-run]
```

| Flag | Description |
|------|-------------|
| `--dry-run` | List trashed snapshot names without deleting |

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `SIGMAOS_LOG` | _(silent)_ | Log level passed to `tracing-subscriber` (`error`, `warn`, `info`, `debug`, `trace`) |
| `SIGMA_PKG_BIN` | `sigma-pkg` | Package manager binary used to list / install packages |
| `SIGMA_PKG_INSTALL_BIN` | `sudo` | Binary used to invoke the installer during `restore`; set to a mock script for testing |

## Build

```bash
cargo build --release
# produces target/release/sigmaos-recovery
```

## Test

```bash
SIGMA_PKG_INSTALL_BIN=tests/mock_pkg_install.sh cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — SigmaOS rolling release update system — channel/pocket-based update manager

## License

GPL-3.0-or-later
