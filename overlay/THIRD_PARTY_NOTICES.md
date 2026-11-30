# Third-party notices

The Quadra overlay is an independent Linux port of an overlay design that
originated in Fishstrap. Quadra is not developed by, endorsed by or affiliated
with Fishstrap, WPF UI, RoValra or Roblox Corporation.

## Fishstrap

- Project: https://github.com/fishstrap/fishstrap
- Reference change set: https://github.com/fishstrap/fishstrap/pull/1507
- License: MIT — `licenses/Fishstrap-MIT.txt`
- Copyright (c) 2025 returnrqt and Fishstrap contributors.

Ported or adapted: panel layout and dimensions, title-bar controls, dock
composition, toast styles and animations, settings placement, notes behaviour,
privacy popover layout, and the general dark translucent visual language. The
code in `overlay/src` is a Rust/iced rewrite; no C# or XAML source is compiled
or shipped.

## WPF UI (fishstrap fork)

- Project: https://github.com/fishstrap/wpfui/tree/f869a7d23b47b47679e21f621ea3ec43b34ff6ea
- License: MIT — `licenses/WPFUI-MIT.txt`
- Copyright (c) 2021-2022 Leszek Pomianowski and WPF UI Contributors.

Inspected for typography, control geometry, acrylic-style surfaces and motion
semantics. It is not a runtime dependency and no WPF UI binaries are bundled.

## Microsoft Fluent System Icons

- Project: https://github.com/microsoft/fluentui-system-icons
- Revision: `a3de63245b4fa49c30e20d9838593a105affe774`
- License: MIT — `assets/icons/fluent/LICENSE`
- Copyright (c) 2020 Microsoft Corporation.

Quadra's overlay bundles 30 semantic control icons in the official 24 px
Regular and Filled variants (60 SVG files). The files are unmodified upstream
assets under `overlay/assets/icons/fluent/`; they are embedded at compile time
and require no network access at runtime. See `ICON_LICENSES.md` and
`FLUENT_ICON_MAPPING.md` for the complete mapping and provenance.

## Inter

- Project: https://github.com/rsms/inter
- License: SIL Open Font License 1.1 — `assets/Inter-OFL.txt`
- Bundled as `assets/Inter.ttf`.

## JetBrains Mono

The overlay registers the JetBrains Mono font already bundled by Quadra
(`assets/fonts/JetBrainsMono.ttf`) for instance IDs. See the repository's font
license notices.

## RoValra

Fishstrap displays server details attributed to RoValra. The preview dataset
keeps that layout label for visual comparison. The live build makes no RoValra
API requests and shows only Roblox and Quadra data; no RoValra data is bundled.

## ureq

- Project: https://github.com/algesten/ureq
- License: MIT OR Apache-2.0
- Used for the overlay's HTTPS requests to Roblox's public and authenticated
  APIs. It is a Rust library dependency, not a bundled service.

## image

- Project: https://github.com/image-rs/image
- License: MIT OR Apache-2.0
- Used to decode PNG and JPEG thumbnails returned by Roblox's thumbnail
  endpoints. It is a Rust library dependency, not a bundled service.

## Roblox

Roblox and the Roblox logo are trademarks of Roblox Corporation. This project
is not affiliated with Roblox Corporation. No Roblox game assets are bundled.
Avatars, badge icons and experience thumbnails are fetched at runtime from
Roblox's thumbnail endpoints and kept only in memory for the current process;
they are not redistributed with Quadra.
