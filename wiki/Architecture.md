# Architecture

## Components

### `RecoveryManager` (`src/recovery.rs`)

Central coordinator. Owns the snapshot directory path and exposes methods for all lifecycle operations:

| Method | Description |
|--------|-------------|
| `create_snapshot` | Back up config (and optionally user data + packages), write `metadata.json` |
| `list_snapshots` | Scan snapshot dir, deserialise metadata, sort newest-first |
| `restore_snapshot` | Optionally pre-backup, then restore config / user data / packages |
| `delete_snapshot` | Move to trash (soft) or `remove_dir_all` (force) |
| `purge_trash` | Delete all dirs under the trash sibling directory |
| `get_status` | Return `RecoveryStatus` with count, total size, and list |

### `RestoreManager` (`src/restore.rs`)

Lightweight validator. `verify_snapshot` checks that a directory contains a parseable `metadata.json` whose `id` matches the directory name, plus at least one payload file.

### `Snapshot` (`src/snapshot.rs`)

Serialisable struct: `id`, `name`, `description`, `created_at`, `size`, `include_user_data`, `include_packages`.

### `RecoveryError` (`src/error.rs`)

`thiserror`-derived enum covering IO, JSON, WalkDir, StripPrefix, and domain errors (`Recovery`, `SnapshotNotFound`, `InvalidSnapshot`, `RestoreFailed`, `BackupFailed`).

## Snapshot layout on disk

```
<snapshot_dir>/
  <snapshot-id>/          # mode 0700
    metadata.json         # mode 0600, written atomically via .tmp + rename
    config/               # sigmaos config dir backup
    system-config/        # /etc/sigmaos backup (if present)
    user-data/            # user data backup (optional)
    packages.txt          # installed package list (optional)

<parent>/
  trash/                  # soft-deleted snapshots
    <snapshot-id>/
```

## Env-var overrides

| Variable | Affects |
|----------|---------|
| `SIGMAOS_LOG` | Log level (tracing-subscriber EnvFilter) |
| `SIGMA_PKG_BIN` | Package manager binary for list/install |
| `SIGMA_PKG_INSTALL_BIN` | Full installer path; replaces `sudo` when set |

## ID generation

`generate_snapshot_id` returns `snapshot-<unix_seconds>-<8_hex_digits>` where the suffix is `pid XOR monotonic_counter`. This guarantees uniqueness within the same process even if two snapshots are created within the same second.
