# Layout system

Quadra has three persisted shell layouts. The pages themselves are shared; a
layout changes only the navigation chrome around them.

| Key | Description |
| --- | --- |
| `quadra` | The default. Top `ViewSwitcher` over the themed/animated backdrop. |
| `bootstrapper` | A title bar plus a bottom `ViewSwitcherBar`, for a compact launcher feel. |
| `modern` | A permanent `ViewSwitcherSidebar` next to the content. |

## User-facing behaviour

`Settings → Appearance → Layout` is a `ComboRow` backed by the
`AppState::layout` property. Changing it:

1. Updates the GObject property immediately.
2. Notifies `src/quadra.rs`, which rebuilds the shell in the existing content
   host.
3. Keeps the shared page stack alive, so the selected page and the selected
   settings sub-page do not reset.
4. Schedules the normal 500 ms settings save.

In Modern a single permanent sidebar owns the main Home/Servers/Settings
navigation. The Settings page switches its own General/Roblox/Mods/Appearance/
VR navigation to a compact horizontal switcher, so two nested sidebars never
compete for the window width. Quadra and Bootstrapper keep the settings
sidebar.

The setting is written as `layout = "quadra" | "bootstrapper" | "modern"` in
`~/.config/quadra/config.toml`.

## Settings navigation

The settings stack is ordered:

1. General
2. Roblox
3. Mods
4. Appearance
5. VR

VR is deliberately last. The old Integration and Advanced entries below it were
removed, along with any Health/Backups entries. Roblox, Mods and VR still follow
the existing Player/Studio visibility rules.

## Fallback and invalid values

`Layout` derives `Default` with `Quadra` and is deserialized with lowercase
names. Settings are read field-by-field when one value is invalid. An unknown
layout is treated as an invalid field, so it is discarded and `Quadra` is used
without discarding the rest of the file. `state::tests::an_invalid_layout_falls_back_to_quadra_without_resetting_the_theme` covers this
explicitly, including preservation of the chosen theme.

## Implementation points

- `src/state/layout.rs`: enum, labels and descriptions.
- `src/state.rs`: `layout` property, defaults, validation and save/load.
- `src/pages/settings/appearance.rs`: the selector.
- `src/quadra.rs`: `apply_layout`, `quadra_shell`, `bootstrapper_shell`,
  `modern_shell`, and `with_backdrop`.

To add another shell, add a `Layout` variant, its label/description, a branch in
`apply_layout`, and keep using the shared `ViewStack` so persistence and page
state stay intact.
