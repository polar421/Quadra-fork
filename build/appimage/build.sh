#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

tools="$PWD/tools"
appdir="$PWD/AppDir"
gtk_hook="$appdir/apprun-hooks/linuxdeploy-plugin-gtk.sh"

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

cargo build --release --locked --manifest-path ../../Cargo.toml \
    -p quadra -p quadra-overlay

export PATH="$tools:$PATH"
export DEPLOY_GTK_VERSION=4

icon_files=()
for icon in ../../data/icons/hicolor/*/apps/org.quadrahq.Quadra.png; do
    icon_files+=(--icon-file "$icon")
done

rm -rf "$appdir"
licenses="$appdir/usr/share/licenses/quadra"
install -Dm755 ../../target/release/quadra-overlay \
    "$appdir/usr/bin/quadra-overlay"
install -Dm644 ../../overlay/THIRD_PARTY_NOTICES.md \
    "$licenses/THIRD_PARTY_NOTICES.md"
install -Dm644 ../../overlay/assets/icons/fluent/LICENSE \
    "$licenses/Microsoft-Fluent-MIT.txt"
install -Dm644 ../../overlay/assets/icons/fluent/LICENSE \
    "$licenses/assets/icons/fluent/LICENSE"
install -Dm644 ../../overlay/licenses/Fishstrap-MIT.txt \
    "$licenses/licenses/Fishstrap-MIT.txt"
install -Dm644 ../../overlay/licenses/WPFUI-MIT.txt \
    "$licenses/licenses/WPFUI-MIT.txt"
install -Dm644 ../../overlay/assets/Inter-OFL.txt \
    "$licenses/assets/Inter-OFL.txt"
install -Dm644 ../../assets/fonts/JetBrainsMono-OFL.txt \
    "$licenses/assets/fonts/JetBrainsMono-OFL.txt"
install -Dm644 ../flatpak/org.quadrahq.Quadra.metainfo.xml \
    "$appdir/usr/share/metainfo/org.quadrahq.Quadra.appdata.xml"
linuxdeploy-x86_64.AppImage \
    --appdir "$appdir" \
    --executable ../../target/release/quadra \
    --deploy-deps-only "$appdir/usr/bin/quadra-overlay" \
    --desktop-file ../../data/org.quadrahq.Quadra.desktop \
    "${icon_files[@]}" \
    --plugin gtk

sed -i '/^export GTK_THEME=/d; /^export GDK_BACKEND=/d' "$gtk_hook"

bundled_icons="$appdir/usr/share/icons/Adwaita"
mkdir -p "$bundled_icons"
cp -r /usr/share/icons/Adwaita/{index.theme,scalable,symbolic} "$bundled_icons/"
gtk4-update-icon-cache --force --quiet "$bundled_icons"

linuxdeploy-x86_64.AppImage --appdir "$appdir" --output appimage
