#!/bin/sh
# Mock package installer for testing.
# Usage: mock_pkg_install.sh --yes <package>
set -eu
if [ "${1:-}" = "--yes" ]; then
    pkg="${2:-}"
    echo "installed $pkg"
    exit 0
fi
echo "usage: mock_pkg_install.sh --yes <package>" >&2
exit 1
