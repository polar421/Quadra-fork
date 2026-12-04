# GTK implementation

This branch is a native GTK 4 / libadwaita frontend. It is based on the official
GTK frontend at upstream `main` (`b020ee4f8ea74f6d8ecce28f432b73a000f3717c`),
not on the Iced frontend. The application window does not use Iced, wgpu,
WebKit, a WebView or a parallel Iced/GTK page tree. The optional Roblox web-page
helper remains a separate process used only for Roblox's own web content.

## What changed

- GTK settings gained a persisted **Appearance** page with the `quadra`,
  `bootstrapper` and `modern` shells. See `LAYOUT_SYSTEM.md`.
- The settings navigation was cleaned up. The old entries below VR
  (`Integration` and `Advanced`, plus any Health/Backups entries) are gone, and
  **VR is the final entry**. General, Roblox, Mods and the new Appearance page
  remain.
- Graphics selection is automatic by default: Vulkan for desktop, Mesa Zink
  only for a confirmed OpenXR session, and native OpenGL as the fallback. See
  `AUTOMATIC_GRAPHICS_SELECTION.md`.
- Seven animated GTK backgrounds were added with previews, presets, colours,
  intensity, speed, reduced motion and performance controls. See
  `BACKGROUND_EFFECTS_ARCHITECTURE.md`.
- All VR controls remain on the VR page: Play in VR, automatic setup, render
  scale, Zink and window mirroring. Automatic setup only applies to an actual
  headset session; it no longer rewrites the desktop renderer when VR is merely
  enabled.

## GTK module map

| Area | Files |
| --- | --- |
| Window and shells | `src/quadra.rs` |
| Settings stack and navigation | `src/pages/settings/mod.rs` |
| Appearance UI | `src/pages/settings/appearance.rs` |
| Background rendering | `src/components/animated_background.rs` |
| Shared settings state | `src/state.rs` |
| Layout/background models | `src/state/layout.rs`, `src/state/background.rs` |
| Graphics capability/report models | `src/state/graphics.rs` |
| Vulkan/OpenGL/Zink probes and policy | `src/backend/graphics.rs`, `src/backend/graphics/` |
| OpenXR headset preflight | `src/backend/vr/openxr.rs` |
| Launch selection and child environment | `src/backend.rs`, `src/backend/launch.rs` |

`AppState` is the single GObject settings model shared by every page and shell.
Saved properties use the existing delayed write and damaged-file recovery in
`src/state.rs`.

## Shells

The `ViewStack` containing Home, Servers and Settings is created once and
reused. Changing `layout` only replaces the surrounding shell:

- **Quadra**: a top `ViewSwitcher` toolbar over the themed backdrop.
- **Bootstrapper**: a classic title bar with a bottom `ViewSwitcherBar`.
- **Modern**: a permanent `ViewSwitcherSidebar` beside the page content. The
  Settings sub-navigation becomes a horizontal switcher so it does not add a
  second sidebar.

Each shell is wrapped in the same backdrop overlay (theme grid, animated
background and the monochrome line field), and the visible page is preserved
while switching. The property save path is the same, so a layout survives a
restart.

## Build and verification

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo build --release --locked
./build/appimage/build.sh
```

The AppImage builder writes `build/appimage/Quadra-x86_64.AppImage`. The normal
Git history does not contain generated AppImages.

## Limitations

- The automated suite exercises policy, persistence and software rendering.
  Full OpenXR sessions require a working headset/runtime on the test machine.
- Vulkan, OpenGL and Zink probes select from installed hardware; AMD/Intel and
  hybrid-GPU behaviour was not hardware-tested for this branch.
- The effects deliberately use GTK's software texture path. They do not depend
  on GLArea or a GPU widget, which keeps them compatible with the GTK frontend
  but makes them a compositing/CPU cost rather than a GPU shader pass.
