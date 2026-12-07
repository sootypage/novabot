#!/usr/bin/env bash
set -e

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

if ! command -v cargo >/dev/null 2>&1; then
    printf '%s\n' 'Cargo was not found. Install Rust from https://rustup.rs/ and reopen your terminal.' >&2
    exit 1
fi

exec cargo run "$@"
