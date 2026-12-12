#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

tools="$PWD/tools"
appdir="$PWD/AppDir"
gtk_hook="$appdir/apprun-hooks/linuxdeploy-plugin-gtk.sh"
target_dir="${CARGO_TARGET_DIR:-../../target}"

download_tool() {
    local name="$1" url="$2"
    if [ ! -x "$tools/$name" ]; then
        curl -fsSL -o "$tools/$name" "$url"
        chmod +x "$tools/$name"
    fi
}

mkdir -p "$tools"
download_tool linuxdeploy-x86_64.AppImage \
    https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
download_tool linuxdeploy-plugin-gtk.sh \
    https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh

cargo build --release --locked --manifest-path ../../Cargo.toml -p quadra-overlay

export PATH="$tools:$PATH"
export DEPLOY_GTK_VERSION=4

library_args=()
layer_shell="$(ldd "$target_dir/release/quadra-overlay" | awk '/libgtk4-layer-shell\.so/ { print $3; exit }')"
if [ -n "$layer_shell" ]; then
    library_args+=(--library "$layer_shell")
fi

rm -rf "$appdir"
linuxdeploy-x86_64.AppImage \
    --appdir "$appdir" \
    --executable "$target_dir/release/quadra-overlay" \
    --desktop-file "$PWD/org.quadrahq.QuadraOverlay.desktop" \
    --icon-file "$PWD/org.quadrahq.QuadraOverlay.png" \
    "${library_args[@]}" \
    --plugin gtk

sed -i '/^export GTK_THEME=/d; /^export GDK_BACKEND=/d' "$gtk_hook"

bundled_icons="$appdir/usr/share/icons/Adwaita"
mkdir -p "$bundled_icons"
cp -r /usr/share/icons/Adwaita/{index.theme,scalable,symbolic} "$bundled_icons/"
gtk4-update-icon-cache --force --quiet "$bundled_icons"

licenses="$appdir/usr/share/licenses/quadra-overlay"
mkdir -p "$licenses"
cp ../../LICENSE "$licenses/LICENSE"

linuxdeploy-x86_64.AppImage --appdir "$appdir" --output appimage

for output in Quadra_Overlay-x86_64.AppImage Quadra_Overlay*.AppImage; do
    if [ -f "$output" ] && [ "$output" != "Quadra-Overlay-x86_64.AppImage" ]; then
        mv "$output" Quadra-Overlay-x86_64.AppImage
        break
    fi
done
