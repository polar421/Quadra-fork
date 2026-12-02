# Layout system

Quadra has three application layouts. They change how navigation, pages and
settings are arranged; they do not change the launcher, the Roblox backend or
the colour theme.

| Layout | Identifier | Character |
| --- | --- | --- |
| Quadra | `quadra` | The original interface. Title-bar tabs, centred pages and the existing settings tab strip. This is the default, including for existing settings files. |
| Bootstrapper | `bootstrapper` | A compact desktop utility with a side navigation column, a page title, grouped settings cards and dense rows. Inspired by the organisation of Roblox bootstrappers, without their artwork or branding. |
| Modern | `modern` | A dashboard-oriented interface with a wider side navigation, a dashboard Home page, larger page headings, cards and more deliberate whitespace. |

## Changing layouts

Open **Settings › General › Appearance › Layout** and choose one of the three
preview cards.
The selection applies immediately, including while another settings page is
open. Nothing restarts, and no setting is reset.

The chosen identifier is saved under `layout` in Quadra's settings file. Invalid
or missing values fall back to `quadra`, so settings files written before this
feature and settings files edited by hand remain valid. The setting is saved by
the same debounced save path as every other `AppState` property.

Layouts and colour themes are independent. A layout only chooses composition
and which shell component wraps page content. Theme colours, fonts, backgrounds,
mods, FastFlags, VR settings, accounts, runtime settings and launch behaviour
come from the existing state and are never modified by `set_layout`.

## Architecture

```
AppState
├── layout: Layout                     persisted presentation choice
├── selected_client, running, theme …  launcher and visual state
└── pages
    ├── Home                           shared actions, layout-specific composition
    ├── Servers                        shared server data and rows
    └── Settings                       shared tabs, settings state and dialogs
```

`src/state/layout.rs` defines `Layout` with stable serde names only.
`components::layout` owns the display name, description, content width and
previews. `src/quadra.rs` reads `state.layout()` while building the main view.
For `quadra`, the existing title-bar tabs and `header::bar` are used unchanged.
For the other two layouts, `components::layout` supplies the shell:

- `layout::body` mounts page content in a sidebar shell, or a top navigation
  bar when the window is narrow.
- `layout::navigation` renders the main `Page` destinations. It collapses to an
  icon rail in Modern windows below 820 px and to top navigation below 600 px.
  Rail items have tooltips, and expanded items mark the active page with a
  check as well as the selected style.
- `layout::page_header` supplies the page title and supporting sentence.
- Home and Servers are wrapped in a scrollable content region by the shell;
  Settings keeps its own scroll region and its own settings navigation.
- `layout::preview` draws a miniature structural representation of each layout
  from ordinary iced containers. It is generated from the same names and
  palette as the application, not a stored screenshot.

The main window sends resize events to `Quadra`, which stores the width used by
the shell. No page has to know the layout to expose its actions.

### Adding a page

Add the destination to `Page` and to the `pages` list in `Quadra`. Quadra gets a
title-bar tab, and the sidebar and top navigation get an entry automatically.
Reuse an existing `components::preferences` page builder so settings search,
focus and shared controls continue to work.

### Adding a layout

1. Add a variant to `Layout::ALL` in `src/state/layout.rs`, with a stable
   identifier.
2. Add its title, description and content width beside the other presentation
   helpers in `components::layout`.
3. Add its shell branch in `components::layout::body` and any navigation
   behaviour it needs. Keep page content as the shared `Element<Message>`.
4. Add a preview branch in `components::layout::preview`.
5. If the layout needs a different settings composition, handle it in
   `Settings::view_at` while keeping `Settings::sections_of` as the single
   source of settings content.
6. Add a persistence test for the new identifier and a test for its fallback
   behaviour. Add the new layout to the Home, Servers and settings smoke tests.
   The picker is generated from `Layout::ALL`, so no settings page change is
   needed for the new card.

### Shared pieces

| Component | Responsibility |
| --- | --- |
| `state::Layout` | Stable persisted choice and parser fallback |
| `components::layout` | Layout names, descriptions, widths, shell, navigation, headers, responsive behaviour and previews |
| `components::preferences` | Page width, groups, rows, search and shared controls |
| `components::style` | All colours, radii and button states from the active `Look` |
| `quadra::Page` | The single navigation destination list |
| `Settings::sections_of` | The single source of every settings section |
| `pages::home`, `Servers` | Actions and page state independent of layout |

## Settings navigation

Quadra keeps the original horizontal tab strip. Bootstrapper and Modern use a
vertical settings column when there is room and otherwise wrap the tab strip
into rows using the same width estimate as Quadra, so no tab is clipped. Every
visible tab still comes from `shown_tabs`, including Advanced when it is
enabled. Search still searches every shown tab and labels matches by tab.
Dialogs, file pickers and destructive confirmations are the same widgets in
every layout.

## Responsive and accessibility rules

- `Alt+1`, `Alt+2` and `Alt+3` open Home, Servers and Settings from any layout.
  Escape closes the current dialog. This is the keyboard path because iced 0.14
  buttons do not expose a focusable state; text inputs keep their normal focus
  and editing behaviour.
- The main window minimum remains small. Below 600 px the main navigation moves
  above the content instead of clipping a sidebar.
- Modern collapses to an icon rail below 820 px and to top navigation below
  600 px. Bootstrapper keeps a labelled sidebar until the top-navigation break.
- Page content scrolls where it can be taller than the window. Settings keeps
  one scroll region.
- Selected navigation and picker states use a selected surface plus a check
  icon, not colour alone. Rail items have tooltips.
- Layout changes are immediate; there is no transition to disable. Existing
  `Animations`/reduced-motion handling therefore still applies to the rest of
  the interface.
- Layout previews use the active `Look`, so they remain readable in light,
  dark, imported and low-radius themes.

## Screenshots

These are captures of the running application at 800 × 600 with a clean
configuration:

| Layout | Home | Settings |
| --- | --- | --- |
| Quadra | ![Quadra Home](layout-screenshots/quadra-home.png) | ![Quadra Settings](layout-screenshots/quadra-settings.png) |
| Bootstrapper | ![Bootstrapper Home](layout-screenshots/bootstrapper-home.png) | ![Bootstrapper Settings](layout-screenshots/bootstrapper-settings.png) |
| Modern | ![Modern Home](layout-screenshots/modern-home.png) | ![Modern Settings](layout-screenshots/modern-settings.png) |

## Tests

`src/state/layout.rs` tests the stable identifiers and the default layout.
`src/state.rs` tests that missing settings receive `quadra`, that all three
identifiers load, that a saved settings file survives a serialization round
trip, and that an invalid identifier is reported while every other setting
survives. Home, Servers, every settings tab and every layout preview have
construction smoke tests across all layouts; the settings smoke test builds at
360, 800 and 1100 px. A keyboard mapping test covers all three page shortcuts.
The existing settings parsing, theme and page tests continue to run because
layout is outside the page state.

For visual verification, run the app and compare Home and a settings page in
all three layouts at a normal window size, a narrow window and a large window.
In Settings the three cards sit side by side while the content column is at
least 400 px wide and become two cards plus a full-width third card below that,
so the picker never leaves an empty grid cell or overflows a narrow window.

The preview cards in Settings are implementation previews; they are not the
verification screenshots.
