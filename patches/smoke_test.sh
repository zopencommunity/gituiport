#!/bin/bash
# gitui smoke test - run with: smoke_test.sh <path-to-gitui-binary>
GITUI="$1"
[ -x "$GITUI" ] || { echo "SMOKE_TOTAL=1 FAIL (binary missing)"; exit 1; }
"$GITUI" --version > /dev/null 2>&1 || { echo "SMOKE_TOTAL=1 FAIL (--version exited non-zero)"; exit 1; }
V=$("$GITUI" --version 2>/dev/null | head -1)
case "$V" in
  gitui*) echo "SMOKE_TOTAL=1 ok"; exit 0;;
  *) echo "SMOKE_TOTAL=1 FAIL (bad version output: '$V')"; exit 1;;
esac
