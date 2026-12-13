#!/usr/bin/env bash
# Assemble a fresh release archive from the repository root.
set -euo pipefail
mkdir -p target/dist
stage=$(mktemp -d target/dist/stage.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
dir="$stage/sonora-linux-x86_64"
install -Dm755 target/release/sonora "$dir/sonora"
install -m755 packaging/linux/install.sh "$dir/"
cp --parents README.md COPYING docs/THIRD-PARTY.md assets/fonts/LICENSE.txt \
    assets/icons/*/LICENSE assets/linux/sonora.{desktop,svg} \
    assets/linux/icons/hicolor/*/apps/sonora.png "$dir/"
tar --owner=0 --group=0 --sort=name -czf target/dist/sonora-linux-x86_64.tar.gz \
    -C "$stage" sonora-linux-x86_64
(cd target/dist && sha256sum sonora-linux-x86_64.tar.gz > SHA256SUMS)
