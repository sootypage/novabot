#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust/Cargo is missing. Install Rust from https://rustup.rs and reopen your terminal." >&2
    exit 1
fi

if [[ ! -f .env && -z "${DISCORD_TOKEN:-}" && "${1:-}" != --check-images ]]; then
    cp env.example .env
    echo "Created .env. Add your DISCORD_TOKEN, then run bash start.sh again."
    exit 1
fi

echo "Building NovaBot (release)..."
cargo build --release --locked
exec ./target/release/discord-bot "$@"
