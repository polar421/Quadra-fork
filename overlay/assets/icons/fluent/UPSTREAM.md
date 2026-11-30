# Microsoft Fluent System Icons

These SVG files are unmodified official assets from
https://github.com/microsoft/fluentui-system-icons.

- Upstream revision: `a3de63245b4fa49c30e20d9838593a105affe774`
- License: MIT (see `LICENSE` in this directory)
- Copyright: Microsoft Corporation
- Package/reference: `assets/<Icon Name>/SVG/ic_fluent_<name>_24_<style>.svg`

Only the 24 px Regular and Filled variants used by Quadra's overlay are bundled.
Icons are embedded at compile time with `include_str!`; Quadra never downloads
icons at runtime.
