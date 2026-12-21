# SigmaOS Recovery System

SigmaOS system recovery and snapshot management component.

## Overview

`SigmaOS-recovery-system` manages point-in-time snapshots of system configuration and user data. It supports creating, listing, restoring, verifying, deleting, and purging snapshots via a CLI and a Rust library API.

## Quick Start

```bash
# Create a full snapshot
sigmaos-recovery snapshot pre-update --include-user-data --include-packages

# List snapshots
sigmaos-recovery list --json

# Restore
sigmaos-recovery restore pre-update

# Purge trash
sigmaos-recovery purge
```

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`[cross_references]`, `[capabilities]`, maturity).

## Pages

- [Architecture](Architecture.md)
- [Development](Development.md)
- [Snapshot-Format](Snapshot-Format.md)
- [Restore-Flow](Restore-Flow.md)
- [Changelog](Changelog.md)
- [STATUS](STATUS.md)
- [AI Agent Status](AI-AGENT-STATUS.md)

## See Also

- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — configuration management
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — rolling-release update manager
