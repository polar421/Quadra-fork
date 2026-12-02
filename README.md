<p align="center">
  <img src="data/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png" alt="Quadra logo" width="160">
</p>

<h1 align="center">
 Quadra
</h1>

 <p align="center">
    <a href="https://discord.gg/W8jXfngc8z">
      <img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" width="140">
   </a>
 </p>

<p align="center">
  A bootstrapper for the macOS Roblox Player & Studio client, running on Linux through <a href="https://github.com/microlift/rosemary">Rosemary</a>.
</p>

> **This repository is a personal fork of
> [QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra), not an official
> Quadra release.** The active branch is `iced-ui`, which replaces the GTK4
> interface with iced and adds the native overlay in [`overlay/`](overlay/).

## Developer Resources

**Building extensions or integrating with Quadra?**

Read the [Quadra Developer Wiki](DEV_WIKI.md) for the public API, hooks,
extension development, permissions, examples and compatibility limits. It is the
single authoritative reference for the extension platform.

## What this fork adds

- **iced user interface** — the GTK4 interface is replaced by a native Rust/
  iced UI with the existing launcher, settings, accounts, mods and VR paths.
- **Native in-game overlay** — a Fishstrap-style overlay with Servers, Badges,
  Games, Notes, History, Settings and a bottom dock. It runs as the
  `quadra-overlay` workspace crate and uses KWin for keep-above and the global
  shortcut.
- **Built-in Fishstrap overlay theme** — the native overlay ships with a permanent
  graphite/jade Fluent preset alongside its existing themes. Pick it in
  Settings › Overlay › Overlay Appearance; it needs no CSS import or setup. See
  [FISHSTRAP_OVERLAY_THEME.md](FISHSTRAP_OVERLAY_THEME.md).
- **Live Roblox data** — the overlay reads Quadra's existing authenticated
  session and Roblox/Quadra data for public and private servers, badges and
  earned dates, experience search, online friends, persisted favorites and
  local game history. Server and badge lists appear only for a confirmed game
  join.
- **One-click diagnostics and repair** — Settings → Health checks Rosemary, the
  Roblox install, Vulkan, OpenGL, zink, VR/OpenXR, missing libraries,
  permissions, Quadra's settings, unfinished updates and your sign-in. Each
  finding explains what is wrong and what a repair would change, keeps a copy
  of anything it replaces, verifies the result afterwards and never runs
  administrator commands.
- **Extensions** — Settings → Extensions installs third-party extensions that
  run in their own process, ask for explicit permissions, receive documented
  hooks and can add read-only panels. See [`DEV_WIKI.md`](DEV_WIKI.md).
- **Backups** — Settings → Backups writes one folder with your settings,
  FastFlags, mod configurations and files, graphics profiles, VR configuration,
  launcher preferences and the safe account details (preferred region and
  account names, never sign-in sessions). Any part can be restored on its own:
  the current settings are copied to the repair backups first, replaced mod
  files move aside, and Quadra checks the result afterwards.
- **Three application layouts** — Quadra keeps the original interface;
  Bootstrapper adds a compact side-navigation launcher layout and Modern adds a
  dashboard-oriented one. Switch in Settings › General › Appearance › Layout without
  restarting or changing the theme. See [LAYOUT_SYSTEM.md](LAYOUT_SYSTEM.md).
- **Animated shader backgrounds** — Warp, Rain, Lava, Silk, Snow, Petals,
  Horizon and nine older GPU scenes, with editable colours, speed, intensity,
  density, dimming, quality modes and saved presets. See
  [BACKGROUND_EFFECTS_ARCHITECTURE.md](BACKGROUND_EFFECTS_ARCHITECTURE.md).
- **Preview mode** — `--preview` keeps the original sample dataset for visual
  work; the normal build shows loading, empty and error states from live data.
- **Optional compatibility reports** — Settings › Diagnostics can keep a local,
  anonymous record of Roblox launch outcomes and share it with a community
  compatibility database when one is configured. It is off by default and
  never includes accounts, cookies, private server links, raw logs or file
  contents. See [COMPATIBILITY_REPORTS.md](COMPATIBILITY_REPORTS.md) and the
  deployable collector in [`compatibility-server/`](compatibility-server/).

See [`overlay/README.md`](overlay/README.md) for overlay status, privacy notes,
known limitations and build details.

## Install

The one-line installer installs upstream Quadra, not this fork. To try this
fork, build it from source with the instructions below.

```
curl -fsSL https://quadrahq.org/install.sh | bash
```

This installs the newest Quadra as an AppImage in `~/.local/bin` and adds it to the app menu. Run it again to update.
Options go after `bash -s --`, for example `curl -fsSL https://quadrahq.org/install.sh | bash -s -- --flatpak`:

- `--flatpak`: install the Flatpak bundle instead
- `--native`: build Quadra on this computer instead
- `--tarball`: same as native, but with pre-compiled binaries
- `--version TAG`: install a specific release, such as `v0.50.0-alpha.3`
- `--uninstall`: remove Quadra but keep its data and your Roblox sign-in; add `--purge` to delete those too

The installer checks every download against the release's `SHA256SUMS` before installing it.

## Build instructions

**Prerequisites:**

- Git
- Rust 1.92+
- A C compiler (Quadra's GUI, iced, loads Wayland/X11, xkbcommon and the GPU driver at runtime, so no GUI headers are needed)
- clang for VR support (optional; without it Quadra builds without VR)
- flatpak-builder for building Flatpaks
- curl for building AppImages

**Fetch source:**

```
git clone https://github.com/QuadraHQ/quadra && cd quadra
```

**Build directly from source:**

```
cargo build
```

### Build and run the overlay

```sh
cargo build -p quadra-overlay
cargo run -p quadra-overlay
cargo run -p quadra-overlay -- --preview   # sample data for visual work
```

The overlay expects a KDE Plasma Wayland session for its keep-above and global
shortcut integration. It is launched separately from Quadra and does not join
servers yet; use Quadra's existing join flow.

**Build Flatpak:**

```
cd build/flatpak && flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install build-dir org.quadrahq.Quadra.yml
```

**Build AppImage:**

```
./build/appimage/build.sh
```

The AppImage is written to `build/appimage/Quadra-x86_64.AppImage`.

**Nix:**

Try it without installing:

```sh
nix run github:QuadraHQ/quadra
```

Flake input:

```Nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    quadra.url = "github:QuadraHQ/quadra";
  };
}
```

```Nix
{
  environment.systemPackages = with pkgs; [
    inputs.quadra.packages.${pkgs.stdenv.hostPlatform.system}.quadra
  ];
}
```

## Relevant directories

- `~/.local/share/quadra`: Where Quadra stores its data
- `~/.local/share/quadra/prefix`: The Rosemary prefix Roblox runs in
- `~/.local/share/quadra/rosemary/<version>`: Installed Rosemary versions
- `~/.local/share/quadra/roblox`: The Roblox Player installation
- `~/.local/share/quadra/logs`: Quadra and Roblox logs
- `~/.local/share/quadra/modifications`: Your own files that Quadra overlays onto the Roblox client (see the Mods settings). A folder whose contents start with `sounds/`, `textures/`, `fonts/`, `models/`, `shaders/` or `materials/` is a mod, and its files replace the same paths inside the client; any other folder keeps its name in the path, so `textures/Cursors/...` works as it always has
- `~/.local/share/quadra/modifications/.versions`: The last five copies of each mod before it was replaced, imported or removed
- `~/.local/share/quadra/mods-backup`: The original Roblox files that mods replaced, so they can be put back
- `~/.local/share/quadra/repair-backups`: What each Health repair or backup restore replaced, kept in a folder named after the moment of the repair. Quadra keeps only the newest 10 folders; large before-repair copies sit beside the prefix, Roblox Player and Studio app they replaced, and Quadra keeps one for each repaired item
- `~/.local/share/quadra/backups`: Backups made in Settings → Backups, one folder per backup with a manifest, the settings and FastFlags files, the installed mods and the safe account details
- `~/.cache/quadra/downloads`: Downloaded files, such as Rosemary and Roblox packages
- `~/.cache/quadra/vr`: The VR library Rosemary loads into Roblox
- `~/.config/quadra/themes`: Themes you imported from CSS files
- `~/.config/quadra/fonts`: Fonts you imported for Quadra's own text
- `~/.local/share/butter/runners` and `~/.var/app/io.github.microlift.butter/data/butter/runners`: Butter runner directories that Quadra also detects runners from

## Layouts

Settings › General › Appearance › Layout offers three preview cards: **Quadra**, the original
title-bar interface and the default for existing installations;
**Bootstrapper**, a compact launcher with side navigation and grouped settings;
and **Modern**, a dashboard-oriented interface with a wider navigation column.
The choice applies immediately and is saved as `layout` in Quadra's settings
file. Missing or invalid values fall back to Quadra. Layouts only change
navigation and composition, so themes, mods, FastFlags, VR settings, accounts
and launch behaviour stay exactly as they were. `Alt+1`, `Alt+2` and `Alt+3`
switch pages from any layout.

See [LAYOUT_SYSTEM.md](LAYOUT_SYSTEM.md) for the component architecture and for
adding another layout.

## Background picture

Settings › General › Appearance › Background picture shows a PNG, JPEG or WebP picture behind Quadra instead of the theme's background. The chosen background animation plays over it, adding only its light, such as rain, petals or snow. Picture dimming shades the picture in the theme's window colour so text stays readable.

## Animated backgrounds

Settings › General › Background animation opens a gallery of real GPU-rendered scenes. The seven showcase effects are Warp, Rain, Lava, Silk, Snow, Petals and Horizon; the gallery also keeps the older scenes. Cards render their actual shader and animate while hovered.

Background effects adds colour fields for the selected scene, animation speed, effect intensity, particle density for particle scenes, effect dimming, quality (Automatic, Low, Balanced, High), reset, and saved presets. Presets can be renamed, duplicated, deleted, exported to JSON and imported. Built-in effects are never overwritten, and switching themes does not replace typed colours or saved presets. The background stays behind the whole main window; the native overlay keeps its own theme system.

- [Architecture and extension points](BACKGROUND_EFFECTS_ARCHITECTURE.md)
- [Preset reference](SHADER_PRESET_REFERENCE.md)
- [Customization and preset files](SHADER_CUSTOMIZATION.md)
- [Performance and fallback](BACKGROUND_PERFORMANCE.md)
- [Tests and visual evidence](BACKGROUND_EFFECT_TESTS.md)

## Diagnostics and compatibility reports

Settings › Diagnostics is opt-in and off by default. When enabled, Quadra records
one small report for each Roblox launch it completes or sees fail: the GPU and
driver, Linux distribution and desktop, graphics API, Quadra and Roblox versions,
whether Roblox launched, a broad outcome and error category, and a coarse session
length. Reports contain a date but no timestamp, account, hostname, private
server code, raw log, command line or file path.

Reports are stored under Quadra's data directory and can be exported or deleted
from the same page. **Send now** uploads pending reports to the endpoint set by
`QUADRA_COMPATIBILITY_ENDPOINT`; without an endpoint the page still shows local
trends, and nothing is uploaded. The endpoint must be HTTPS, or HTTP on loopback
for local development. Community overviews use the same endpoint.

See [COMPATIBILITY_REPORTS.md](COMPATIBILITY_REPORTS.md) for the exact payload,
overview schema and collector contract. A deployable Cloudflare Worker/D1
collector lives in [`compatibility-server/`](compatibility-server/).

## Font, text size and accent colour

Settings › General › Appearance › Font changes the font of Quadra's own text, whatever the theme. It offers Quadra's built-in fonts, the preset game fonts and any `.ttf` or `.otf` font you import; each one is shown in its own typeface. Text size makes Quadra's text from 80% to 150% of its usual size. Accent colour replaces the theme's accent with any colour you type.

## Theme Studio

Settings › General › Theme Studio builds a complete theme without writing CSS. It edits every theme colour, corner radius, border width, panel opacity, interface and monospace fonts, solid colour or gradient backdrops with up to eight editable stops, grid, line and scanline patterns, and every GPU shader background with up to three lights. The preview updates as you edit and shows the selected backdrop, transparency and shader.

Save & apply writes the theme to `~/.config/quadra/themes` and adds it to the theme gallery. Export CSS writes the same file to a location you choose, so you can share the preset or import it on another computer with the gallery's Import CSS theme card. Reload theme copies the theme you are using into the editor; saving with the same name replaces that custom theme. Importing a CSS theme while the studio is open loads the imported theme into the editor.

The studio's panel opacity makes cards and dialogs reveal the backdrop behind them. Quadra's top-level window stays opaque, and blur and alternate icon sets are not part of the CSS theme format because they depend on the desktop compositor and the icon renderer. Animation speed, intensity, particle density, quality and effect dimming remain app-wide settings under Background effects.

## Custom themes

Quadra's own themes are CSS files too: see [`data/themes/`](data/themes) for complete examples.

The Import CSS theme card in Settings › General › Appearance imports a theme from a CSS file. Quadra only reads custom properties, so a theme sets colours and a few other values, not selectors or layout:

```css
:root {
  --name: "Midnight";
  --window: #0d1520;
  --card: rgba(255, 255, 255, 0.05);
  --text: #e6edf3;
  --accent: #58a6ff;
  --radius: 12px;
  --font: "Inter";
  --background: linear-gradient(180deg, #0d1520, #10263d);
  --animation: waves;
  --animation-colors: #1d4f91, #2389c9, #7fd3f0;
}
```

- Colours: `--window`, `--card`, `--text`, `--dimmed`, `--accent`, `--on-accent`, `--accent-text`, `--border`, `--strong-border`, `--raised`, `--hovered`, `--pressed`, `--field`, `--dialog`, `--shade`, `--title-bar`, `--destructive`, `--success`, `--warning`. Use `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()` or `rgba()`.
- `--radius` in pixels, `--border-width` in pixels from 0 to 4, `--font` and `--mono-font` as the name of an installed font, `--font-weight` from 100 to 900 (or a name like `bold`), and `--name` for the name shown in Settings (the file name otherwise).
- `--background`: a colour or a `linear-gradient(…)` with up to 8 colours. It shows when the theme has no animation.
- `--pattern`: `grid`, `lines`, `scanlines` or `none`, drawn behind the window instead of `--background`, in `--pattern-color`.
- `--animation`: `aurora`, `embers`, `leaves`, `scanlines`, `waves`, `fireflies`, `bokeh`, `warp`, `rain`, `lava`, `silk`, `snow`, `petals`, `horizon`, `lines`, `facets` or `none`, with up to three `--animation-colors`. Most of them add light, so they look best on dark themes.

Anything left out comes from Adwaita's light or dark look, picked by how bright `--window` is. Values Quadra can't read are skipped and named in the log. The animation and its colours can also be changed for any theme under Background animation.

## Fonts

The preset fonts for the game's text are under the SIL Open Font License; each one's licence sits next to it in `data/mods/fonts/`.

## License

GPL-3.0-only.
