#!/usr/bin/env bash
# Run from the extracted x86-64 release archive, as the desktop user.
set -euo pipefail
cd -- "$(dirname -- "$0")"
if (( EUID == 0 )); then
    echo "Run this installer as your desktop user, without sudo." >&2
    exit 1
fi

bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
icons="$data/icons/hicolor"
apps="$data/applications"
mkdir -p "$bin" "$apps"
stage=$(mktemp -d "$bin/.sonora.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
install -m755 sonora "$stage/sonora"
"$stage/sonora" --version

# Quote the absolute executable path for launchers that lack ~/.local/bin in PATH.
while IFS= read -r line; do
    if [[ $line == Exec=* ]]; then
        printf 'Exec="%s/sonora" %%U\n' "${bin//%/%%}"
    else
        printf '%s\n' "$line"
    fi
done < assets/linux/sonora.desktop > "$stage/sonora.desktop"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$stage/sonora.desktop"
fi

for icon in assets/linux/icons/hicolor/*/apps/sonora.png; do
    install -Dm644 "$icon" "$icons/${icon#assets/linux/icons/hicolor/}"
done
install -Dm644 assets/linux/sonora.svg "$icons/scalable/apps/sonora.svg"
mv -fT "$stage/sonora" "$bin/sonora"
install -m644 "$stage/sonora.desktop" "$apps/sonora.desktop"
touch "$icons" "$data/icons"
if command -v gtk-update-icon-cache >/dev/null; then
    gtk-update-icon-cache --force --ignore-theme-index "$icons"
fi
if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$apps"
fi
echo "Installed $bin/sonora. Open Sonora from your application menu."
