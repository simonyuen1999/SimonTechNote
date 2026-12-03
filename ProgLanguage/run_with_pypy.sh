#!/usr/bin/env bash
# Run primes_1_to_100.py with PyPy instead of CPython.
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
pypy_bin="${PYPY_BIN:-pypy3}"

if ! command -v "$pypy_bin" >/dev/null 2>&1; then
    echo "PyPy not found. Install it with: brew install pypy3" >&2
    exit 1
fi

exec "$pypy_bin" "$script_dir/primes_1_to_100.py" "$@"
