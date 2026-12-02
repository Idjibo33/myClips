#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

output=${1:?Usage: bash scripts/package-release.sh OUTPUT_DIRECTORY}
binary="${CARGO_TARGET_DIR:-target}/release/myclips"
if [[ ! -x "$binary" || "$(uname -m)" != x86_64 ]]; then
    echo 'A Linux x86-64 release build is required.' >&2
    exit 1
fi

name=myclips-linux-x86_64
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
bundle="$stage/$name"
mkdir -p "$output" "$bundle/target/release" "$bundle/scripts" "$bundle/docs/images" \
    "$bundle/extension/schemas" "$bundle/.github/workflows"
install -m 755 "$binary" "$bundle/target/release/myclips"
install -m 755 scripts/install.sh "$bundle/scripts/install.sh"
install -m 644 README.md "$bundle/README.md"
install -m 644 extension/{extension.js,capture-policy.js,prefs.js,metadata.json} "$bundle/extension/"
install -m 644 extension/schemas/*.xml "$bundle/extension/schemas/"
install -m 644 docs/images/myclips-historique.png "$bundle/docs/images/"
install -m 644 docs/{design,manual-tests}.md "$bundle/docs/"
install -m 644 .github/workflows/release.yml "$bundle/.github/workflows/"
tar -C "$stage" -czf "$output/$name.tar.gz" "$name"
(cd "$output" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
