#!/usr/bin/env bash
set -euo pipefail

# Usage: upgrade-rollback-test.sh <old-otti-server> <new-otti-server> <otti-cli> <work-dir>
#
# Expected arguments:
#   old otti-server binary  - server binary from the version being upgraded from
#   new otti-server binary  - server binary from the version being upgraded to
#   otti CLI                - CLI binary under test
#   work dir                - scratch directory for the test state

usage() {
  echo "usage: $0 <old-otti-server> <new-otti-server> <otti-cli> <work-dir>" >&2
}

echo "upgrade-rollback test unimplemented" >&2
exit 1
