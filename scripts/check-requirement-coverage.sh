#!/usr/bin/env bash
# TRP-023: fail if a requirement in docs/spec/requirements.md has no test
# named after it in tests/tests/. Run manually for now; wired into
# program.yml as a non-blocking step until the spec reaches 50/50 (Sprint 4).
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

missing=0
for id in $(grep -oE 'REQ-[0-9]+' docs/spec/requirements.md | sort -u); do
  number=$(echo "$id" | grep -oE '[0-9]+')
  # Matches a test named e.g. req_12_... as well as one covering several
  # requirements at once, e.g. req_11_12_... or req_22_23_...: the number
  # must appear as its own underscore-delimited segment in a test's name,
  # not merely as a substring (so REQ-1 doesn't false-match req_12_...).
  if ! grep -rhoE '^(pub )?fn req_[0-9_]+' tests/tests/*.rs 2>/dev/null \
      | grep -qE "(^|_)${number}(_|$)"; then
    echo "missing test for $id"
    missing=1
  fi
done

if [ "$missing" -ne 0 ]; then
  echo "Some requirements have no matching test." >&2
  exit 1
fi
echo "Every requirement has at least one test."