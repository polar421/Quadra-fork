# Fluent icon mapping

Source: [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)
at revision `a3de63245b4fa49c30e20d9838593a105affe774`.

Every asset below is an unmodified official 24 px SVG from
`assets/<Icon Name>/SVG/` in that revision. Quadra bundles one Regular and one
Filled file for every semantic identifier: 30 identifiers, 60 SVG files, 248 KiB
total. The asset path column is relative to
`overlay/assets/icons/fluent/`. The registry itself is `overlay/src/icons.rs`;
application code refers only to `Icon::*`, never to an SVG filename.

## Registry

| UI purpose | Semantic identifier | Fluent asset (24 px) | Variant(s) | Display sizes | Filled counterpart / active use |
| --- | --- | --- | --- | --- | --- |
| Servers panel, server status | `Servers` | `ic_fluent_server_24_regular.svg` | Regular + Filled | 16, 20, 36 | Filled when the panel is focused or pinned |
| Badges panel, badge fallback, badge toast | `Badges` | `ic_fluent_ribbon_24_regular.svg` | Regular + Filled | 16, 20, 24, 34 | Filled in the badge toast and for a focused/pinned panel |
| Games panel, game fallback | `Games` | `ic_fluent_games_24_regular.svg` | Regular + Filled | 16, 20, 30 | Filled for a focused/pinned panel |
| Notes panel | `Notes` | `ic_fluent_notebook_24_regular.svg` | Regular + Filled | 20 | Filled for a focused/pinned panel |
| History panel | `History` | `ic_fluent_history_24_regular.svg` | Regular + Filled | 20 | Filled for a focused/pinned panel |
| Settings panel | `Settings` | `ic_fluent_settings_24_regular.svg` | Regular + Filled | 20 | Filled for a focused/pinned panel |
| Browser panel | `Browser` | `ic_fluent_globe_24_regular.svg` | Regular + Filled | 20, 48 | Filled for a focused/pinned panel |
| Pin / unpin a panel | `Pin` | `ic_fluent_pin_24_regular.svg` | Regular + Filled | 16 | Filled and accent-colored when the panel is pinned |
| Close a panel, hide overlay, dismiss toast, hide a history row | `Close` | `ic_fluent_dismiss_24_regular.svg` | Regular + Filled | 16 | Same semantic dismiss glyph in every close context; filled only through the active helper where a filled state is meaningful |
| Reload browser, retry data, refresh panel | `Refresh` | `ic_fluent_arrow_rotate_clockwise_24_regular.svg` | Regular + Filled | 16, 20 | Filled only while representing an active control |
| Search games | `Search` | `ic_fluent_search_24_regular.svg` | Regular + Filled | 16 | Filled search input affordance is not used; Regular is the field icon |
| Add a friend | `Plus` | `ic_fluent_add_24_regular.svg` | Regular + Filled | 16 | Filled only if the add action becomes an active state |
| Privacy visibility, restore hidden history | `Eye` | `ic_fluent_eye_24_regular.svg` | Regular + Filled | 16 | Filled + accent while the privacy popover is open |
| Player count, friend invites | `People` | `ic_fluent_people_24_regular.svg` | Regular + Filled | 16, 24 | Filled in the friend-invite toast |
| Server FPS / performance | `Performance` | `ic_fluent_data_bar_vertical_24_regular.svg` | Regular + Filled | 16 | Filled only for an active state; normally a metadata glyph |
| Server ping / latency | `Ping` | `ic_fluent_gauge_24_regular.svg` | Regular + Filled | 16 | Gauge replaced the old clock, which read as duration rather than latency |
| Server uptime (preview card) | `Uptime` | `ic_fluent_timer_24_regular.svg` | Regular + Filled | 16 | Timer is distinct from latency; preview uptime no longer borrows the ping gauge |
| Hide badge, clear history, clear notes | `Delete` | `ic_fluent_delete_24_regular.svg` | Regular + Filled | 16 | Filled only for an active destructive state; destructive color is used where applicable |
| More overlay actions | `More` | `ic_fluent_more_horizontal_24_regular.svg` | Regular + Filled | 16 | Filled only for an active state |
| Closest available server, Roblox privacy settings, open link | `External` | `ic_fluent_open_24_regular.svg` | Regular + Filled | 12–16 | Filled only for an active state |
| Private server | `Lock` | `ic_fluent_lock_closed_24_regular.svg` | Regular + Filled | 18 | Filled only when an active/locked state needs emphasis |
| General toast / hint | `Sparkle` | `ic_fluent_sparkle_24_regular.svg` | Regular + Filled | 16, 24 | Filled in the main toast badge |
| Favorite filter and favorite tile | `Star` | `ic_fluent_star_24_regular.svg` | Regular + Filled | 16 | Filled + warning color when the filter or tile is active |
| Server card / rejoin | `Play` | `ic_fluent_play_24_regular.svg` | Regular + Filled | 16 | Filled only for an active play affordance |
| Browser back | `Back` | `ic_fluent_arrow_left_24_regular.svg` | Regular + Filled | 16 | Regular; the old downward chevron was semantically wrong |
| Browser forward | `Forward` | `ic_fluent_arrow_right_24_regular.svg` | Regular + Filled | 16 | Regular; the old downward chevron was semantically wrong |
| Load error / caution | `Warning` | `ic_fluent_warning_24_regular.svg` | Regular + Filled | 16, 36 | Filled when used as an active alert; also the runtime fallback glyph |
| Closest server action | `Location` | `ic_fluent_location_24_regular.svg` | Regular + Filled | 16 | Regular location pin; distinct from the generic external/open glyph |
| Test notification / notifications | `Notification` | `ic_fluent_alert_24_regular.svg` | Regular + Filled | 16 | Filled in the notification toast badge |
| Privacy confirmation | `Check` | `ic_fluent_checkmark_24_regular.svg` | Regular + Filled | 16 | Regular checkmark in the privacy option preview |

No approximate fallback artwork was needed: every control above has a fitting
official Fluent asset. The same `Close` asset is deliberately reused for panel
close, overlay hide, toast dismiss and history-row hide because they are all
dismiss actions. There are no minimize/maximize, download/upload, context-menu
or disabled icon controls in this overlay, so no asset was invented for them.

## Usage rules

- **Regular is the default.** `icon()` always selects Regular.
- **Filled is a state, not decoration.** `icon_active(kind, active, …)` selects
  Filled when `active` is true and accents the glyph through the calling widget.
  Active panel headings, pinned pin controls, the favorite filter/tile, the
  open privacy eye and toast badges use Filled deliberately.
- **No random mixing.** A control does not switch between unrelated Fluent
  families; Filled/Regular pairs are always the same upstream icon.
- **Sizes are logical design sizes**, passed through `sized()` and rounded to
  whole pixels. The normal groups are 16 px for secondary/action glyphs, 20 px
  for panel headings and title-bar controls, 24 px for a prominent toast badge,
  36 px for empty states and 48 px for the browser empty state.
- **No stretched artwork.** All assets are square 24×24 and rendered with
  `ContentFit::Contain` in a square box, preserving the upstream proportions.
- **Content imagery is exempt.** Roblox experience thumbnails, avatars, badge
  images and game artwork are not UI icons and are not replaced by this
  registry.
- **Light variants are not used.** The upstream family offers Light artwork,
  but at the overlay's 16–20 px control sizes its thinner strokes reduce
  legibility. Regular/Filled already provide a clear default/active pairing; no
  unrelated outline family is mixed in.

## Intentional semantic corrections

| Before | After | Why |
| --- | --- | --- |
| Clock for ping | `Ping` = gauge | A clock communicates duration; a gauge communicates latency/measurement |
| `Signal` for FPS, ping and errors | `Performance` = vertical bars; `Ping` = gauge; `Warning` = triangle | One glyph no longer has three unrelated meanings |
| Same downward chevron for Back and Forward | `Back` = left arrow; `Forward` = right arrow | Direction matches the actual browser action |
| Sparkle for favorites and generic sparkle | `Star` = favorite; `Sparkle` = hint/toast | Favorites now read as favorites |
| `External` for closest-server action | `Location` = closest; `External` = open external settings/link | Location conveys server selection rather than leaving the app |
| Generic trash for three destructive actions | `Delete` = discard/hide/clear | Same semantic asset is reused consistently across all destructive controls |
