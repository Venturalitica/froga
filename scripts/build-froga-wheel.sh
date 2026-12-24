#!/usr/bin/env bash
# [impl->feat~C-776~1]
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 -I scripts/wheel.py build "$@"
