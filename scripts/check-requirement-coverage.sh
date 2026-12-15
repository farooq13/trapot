#!/usr/bin/env bash
# TRP-023: fail if a requirement in docs/spec/requirements.md has no test
# named after it in tests/tests/. Run manually for now; wired into
# program.yml as a non-blocking step until the spec reaches 50/50 (Sprint 4).
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

missing=0
for id in $(grep -oE 'REQ-[0-9]+' docs/spec/requirements.md | sort -u); do
  lower=$(echo "$id" | tr 'A-Z' 'a-z' | tr '-' '_')
  if ! grep -riq "${lower}_" tests/tests/*.rs 2>/dev/null; then
    echo "missing test for $id"
    missing=1
  fi
done

if [ "$missing" -ne 0 ]; then
  echo "Some requirements have no matching test." >&2
  exit 1
fi
echo "Every requirement has at least one test."
