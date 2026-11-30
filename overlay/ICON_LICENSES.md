# Fluent icon licenses and provenance

## Upstream

- Repository: <https://github.com/microsoft/fluentui-system-icons>
- Revision: `a3de63245b4fa49c30e20d9838593a105affe774`
- Package documentation inspected:
  <https://github.com/microsoft/fluentui-system-icons/tree/main/packages/svg-icons>
- Selected assets: official 24 px SVGs under
  `assets/<Icon Name>/SVG/ic_fluent_<name>_24_<style>.svg`

The `@fluentui/svg-icons` package was inspected as a distribution mechanism.
Quadra does not use it at build or runtime: the required SVGs are copied
directly from the official repository into `overlay/assets/icons/fluent/`. This
avoids adding Node.js, a package manager step, a frontend framework or any
runtime network access solely to obtain icons.

## License

The upstream repository and the selected SVGs are licensed under the MIT
License:

```text
MIT License

Copyright (c) 2020 Microsoft Corporation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The same text is bundled at `assets/icons/fluent/LICENSE`. The AppImage recipe
copies `THIRD_PARTY_NOTICES.md` and this license into
`/usr/share/licenses/quadra/` inside the AppDir, alongside the compiled icon
bytes. The MIT notice must remain with redistributed copies of the assets.

## Bundled files

- 30 semantic icons × 2 official variants = 60 SVG files.
- Directory size: 248 KiB (including `LICENSE` and `UPSTREAM.md`).
- Original filenames and SVG bytes are preserved; no upstream artwork was
  traced, recolored on disk, simplified or replaced.
- Tint is applied at render time by the iced SVG renderer, not by editing the
  official files.
- No Fluent fonts, React components, JavaScript, images or unrelated upstream
  project files are bundled.

The full semantic list is in `FLUENT_ICON_MAPPING.md`. The upstream provenance
note is `assets/icons/fluent/UPSTREAM.md`.

## Project attribution

`overlay/THIRD_PARTY_NOTICES.md` now includes a Microsoft Fluent System Icons
section with the repository, revision, license path, copyright and bundled
scope. The overlay README points to these documents. Quadra is not affiliated
with or endorsed by Microsoft.

## AppImage and offline behavior

Icons are compiled into `quadra-overlay` through `include_str!`. Starting the
overlay does not contact GitHub, Microsoft, a CDN or any icon service. The
existing AppImage build process packages the resulting binary, so the installed
AppImage has no icon-specific runtime dependency or network requirement. The
locally installed AppImage was not replaced during this work.
