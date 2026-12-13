#!/usr/bin/env bash
# Build for the current Linux CPU using one interactive training session.
set -euo pipefail

cd "$(dirname "$0")/.."
host=$(rustc -vV | awk '/^host:/ {print $2}')
profdata="$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-profdata"
if [[ ! -x "$profdata" ]]; then
    profdata=$(command -v llvm-profdata) || {
        echo 'Install the LLVM tools with rustup component add llvm-tools-preview.' >&2
        exit 1
    }
fi

# Keep the normal release target portable. A fresh profile path makes Cargo
# recompile even when the source is unchanged between training sessions.
out="$PWD/target/pgo"
mkdir -p "$out"
session=$(mktemp -d "$out/session.XXXXXXXX")
trap 'rm -rf -- "$session"' EXIT
export CARGO_TARGET_DIR="$out/build"
binary="$CARGO_TARGET_DIR/$host/release/sonora"
build=(cargo build --locked --release --package sonora --target "$host")
flags="${RUSTFLAGS:+$RUSTFLAGS }-Ctarget-cpu=native"

RUSTFLAGS="$flags -Cprofile-generate=$out/raw" "${build[@]}"
echo 'Use Sonora normally, then quit with Ctrl+Q to finish training.'
LLVM_PROFILE_FILE="$session/%p-%m.profraw" "$binary" "$@"
"$profdata" merge -o "$session/sonora.profdata" "$session"/*.profraw
RUSTFLAGS="$flags -Cprofile-use=$session/sonora.profdata" "${build[@]}"
install -m 755 "$binary" "$session/sonora"
mv -f "$session/sonora" "$out/sonora"
echo "Local build ready at $out/sonora"
