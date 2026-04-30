#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

. "${HOME}/.cargo/env"

cd "${ROOT_DIR}/engine"
wasm-pack build --target web --out-dir ../web/src/lib/wasm/pkg
