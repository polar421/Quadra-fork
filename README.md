# Quadra fork — development workspace

This private repository is the development workspace for a personal fork of
[QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra). It is not an official
Quadra release.

Quadra is a bootstrapper for the macOS Roblox Player and Studio clients running
on Linux through [Rosemary](https://github.com/microlift/rosemary).

## Where the code is

The complete source, the iced user interface, and the native in-game overlay
are on the **`iced-ui`** branch:

<https://github.com/polar421/Quadra-fork/tree/iced-ui>

That branch includes:

- the iced replacement for Quadra's GTK4 interface;
- [`overlay/`](https://github.com/polar421/Quadra-fork/tree/iced-ui/overlay),
  a Fishstrap-style overlay with Servers, Badges, Games, Notes, History,
  Settings and a bottom dock;
- live Roblox server, badge, favorite and local-history data through Quadra's
  existing authenticated session, with sample data available only through
  `--preview`;
- build and privacy notes in
  [`overlay/README.md`](https://github.com/polar421/Quadra-fork/blob/iced-ui/overlay/README.md).

`main` is a workspace snapshot created when the project was imported. The
source checkouts are recorded as gitlinks there; use the `iced-ui` branch for a
buildable tree.

Quadra is licensed under GPL-3.0-only. See the license and notices on the
`iced-ui` branch.
