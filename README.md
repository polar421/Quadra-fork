# Quadra GTK 4 overlay

This branch contains only the standalone GTK 4 in-game overlay. It does not
contain the Quadra launcher.

The overlay uses GTK 4, `gtk4-layer-shell` and the shared `overlay-config`
crate. It has the Servers, Badges, Games, Notes, Game history, Settings, Browser
and Privacy panels, the dock, live Roblox data, theme presets and the KWin
helper.

## Build and run

```sh
cargo build --release -p quadra-overlay
./target/release/quadra-overlay
./target/release/quadra-overlay --preview
```

`--preview` uses sample data. The live build reads the current Roblox session
and game data from Quadra's prefix.

Settings are stored in `~/.config/quadra/overlay.toml`. The KWin helper is
installed with:

```sh
./target/release/quadra-overlay --install-kwin-script
```

## AppImage

```sh
./build/appimage/build.sh
```

The script builds `quadra-overlay`, bundles GTK 4, `gtk4-layer-shell`, the GTK
icon theme and the Adwaita icons, and writes
`build/appimage/Quadra-Overlay-x86_64.AppImage`. It downloads linuxdeploy and
needs GTK 4, `gtk4-layer-shell`, `gtk4-update-icon-cache` and the Adwaita icon
theme on the build machine.

## License

GPL-3.0-or-later. The Inter font asset in `overlay/assets` is covered by
`overlay/assets/Inter-OFL.txt`.
