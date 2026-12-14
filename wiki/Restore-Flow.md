# Restore Flow

## Overview

`sigmaos-recovery restore <snapshot-id>` restores a system snapshot created by `create_snapshot`. The procedure is conservative: it optionally creates a pre-restore backup first, then overwrites the target paths from the snapshot.

## Step-by-step procedure

1. **Locate the snapshot** — look up `<snapshot-id>` in the configured snapshot directory; return `SnapshotNotFound` if absent.
2. **Verify the snapshot** — check that `metadata.json` is present and parseable and that at least one payload file exists; return `InvalidSnapshot` if not.
3. **Pre-restore backup** (unless `--force`) — call `create_snapshot` with a generated name like `pre-restore-<snapshot-id>` before overwriting anything, so the current state is always recoverable.
4. **Restore config** — copy `config/` from the snapshot over the sigmaos config directory.
5. **Restore system config** — if `system-config/` exists in the snapshot, copy it to `/etc/sigmaos` (requires appropriate privileges).
6. **Restore user data** — if `user-data/` exists and `include_user_data` is `true`, copy it back to the user home location.
7. **Restore packages** — if `packages.txt` exists and `include_packages` is `true`, invoke the package installer for each listed package. Per-package failures emit `warn!` and continue; the restore is not aborted.
8. **Log summary** — emit `info!` with the snapshot ID and the package restore summary `ok=N failed=M`.

## Package installer override

By default the package installer is `sudo <SIGMA_PKG_BIN>`. Set `SIGMA_PKG_INSTALL_BIN` to a full path (e.g. `tests/mock_pkg_install.sh`) to override the binary entirely without `sudo`. Setting it to an empty string returns `RecoveryError::Recovery("SIGMA_PKG_INSTALL_BIN is empty")`.

```bash
# Restore with the mock installer (for testing)
SIGMA_PKG_INSTALL_BIN=tests/mock_pkg_install.sh sigmaos-recovery restore snapshot-1734000000-0001a3b2
```

## Force restore

```bash
sigmaos-recovery restore <id> --force
```

Skips the pre-restore backup step. All other restore steps still run. Use this when disk space is insufficient for a pre-restore backup or when you are certain the current state does not need to be preserved.

## Error handling

| Situation | Behaviour |
|---|---|
| Snapshot not found | Exit 1: `sigmaos-recovery: snapshot <id> not found` |
| Invalid snapshot dir | Exit 1: `sigmaos-recovery: invalid snapshot` |
| Package install fails | Warn and continue; overall restore succeeds |
| `SIGMA_PKG_INSTALL_BIN` is empty | Exit 1 before attempting any install |
| Config copy fails | Exit 1: I/O error propagated |
