#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
node tests/capture-policy.test.mjs
node --input-type=module --check < extension/extension.js
node --input-type=module --check < extension/prefs.js
glib-compile-schemas --strict --dry-run extension/schemas
echo 'Contrôles automatiques terminés ; voir docs/manual-tests.md pour GNOME.'
