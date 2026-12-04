# Roblox performance optimisation

This page covers the GTK frontend (`gtk-ui` branch). The goal is to stop Quadra
from competing with Roblox, without touching anything that changes Roblox's
visual output. No Roblox graphics setting, FastFlag, renderer, resolution,
render scale or frame cap is modified by anything described here.

## Environment measured

| Item | Value |
| --- | --- |
| CPU | Intel Core i5-9600K, 6 threads |
| GPU | NVIDIA GeForce RTX 3060 (GA106), 12 GB |
| Driver | NVIDIA 620.73.04 |
| Kernel | 7.3.6-3-cachyos |
| Session | KDE Plasma, Wayland (KWin) |
| CPU governor | `powersave` |
| RAM | 15 GB |
| Quadra | GTK frontend, release build |

Roblox itself was not running on this machine during the measurements, so
in-game frame rate, frame pacing and 1% lows are **not measured** here; see
[Limitations](#limitations). What is measured is Quadra's own CPU cost, which is
the part Quadra can control.

## Method

The launcher was run on a headless Weston compositor with isolated
`XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME`, so the real desktop and
the real settings were not touched. The renderer was forced to
`GSK_RENDERER=cairo` for repeatability on the headless compositor (no GPU
device).

For each scenario:

1. Start Weston headless (1280x800) and the release `quadra` binary.
2. Wait 8 seconds for the window to map and the scene to settle.
3. Sample the process `utime + stime` from `/proc/<pid>/stat` over 20 seconds.
4. Report CPU as a percentage of one core (`ticks / CLK_TCK / 20`).
5. Kill the app and repeat.

The animated background was selected through the config file
(`background_effect = "warp"`), with reduced motion off. The "still" scenario
uses `background_reduced_motion = true`, which takes the same still-frame branch
that the new pause uses.

The overlay was measured the same way with `QUADRA_OVERLAY_WINDOWED=1` and
`--preview`, because layer-shell needs KWin and the headless compositor does not
provide it. That measurement is the overlay's idle cost while it is visible,
including its 1 s dock refresh and 120 ms DBus polling.

## Baseline

Launcher, animated backdrop "Warp" mapped, Roblox not running:

| Trial | CPU (one core) | RSS |
| --- | ---: | ---: |
| 1 | 18.05% | 41–104 MB |
| 2 | 17.65% | 104 MB |
| 3 | 17.70% | 75–105 MB |
| Median | 17.70% | — |

Same launcher with the animated background off (`background_effect = "none"`):

| Scenario | CPU (one core) |
| --- | ---: |
| No animated background | 0.00% |

Overlay, visible, preview data:

| Scenario | CPU (one core) |
| --- | ---: |
| Overlay idle | 0.10% |

### What the baseline shows

- The animated backdrop is the dominant cost: about **17.7% of one core,
  continuously**, while the Quadra window is mapped. It renders a 320x180 RGBA
  frame on the CPU at 25 fps and uploads a new `GdkMemoryTexture` for each
  frame. That work continues while Roblox is running if the launcher window
  stays mapped behind the game (for example on a second monitor, with
  "hide launcher while playing" off, or when the window is only minimized).
- The overlay costs about **0.1% of one core** when visible and idle. It is not
  worth adding complexity to it; its data refresh only runs while it is shown,
  and the periodic DBus poll measured in that number is negligible.
- Graphics capability probing (`graphics::detect()`) runs at launch, not on a
  timer during play. There is no periodic hardware scan to remove.
- The Roblox log follower uses one thread that wakes every 200 ms to read new
  log output. That is required for the live log and costs no measurable CPU.
- The monochrome line-field backdrop animates at 25 fps only until it has drawn
  its field (about 7.6 s after mapping), then stops itself; it is a one-shot
  intro, not a background loop.
- A leftover debug `eprintln!` in the overlay printed a long layout line on
  every show. It was removed; it also prevented the overlay from compiling
  against the current GTK bindings and had no effect on performance.

## Change

**Pause the backdrop animation while Roblox is running.**

- New persisted setting: `background_pause_while_playing`, default **on**.
- Control: Settings → Appearance → Animated background → *Pause while Roblox
  runs*. Turning it off restores the previous behaviour (the backdrop keeps
  animating behind the game).
- While Roblox runs, the backdrop draws one still frame and stops its timer.
  The last frame stays visible; animation resumes when Roblox exits.
- The still frame uses the same renderer and colours, so nothing about the
  theme changes.

Files:

- `src/state.rs` — property, default, save/load, tests.
- `src/components/animated_background.rs` — pause rule and timer restart on the
  `running` property; unit test for the rule.
- `src/pages/settings/appearance.rs` — the switch row.
- `overlay/src/app.rs` — removed the leftover debug print.

The animation timer is also stopped when the picture is unmapped, as before.

## After

Same method, same machine, release build containing the change:

| Scenario | CPU (one core) |
| --- | ---: |
| Warp, window mapped, not playing | 17.10% |
| Warp, window mapped, not playing (repeat) | 17.20% |
| Warp with the paused still-frame branch | 0.00% |
| No animated background | 0.00% |

The paused branch costs nothing measurable. When Roblox is running, the
launcher therefore gives back the ~17.7% of a core it previously spent drawing
the backdrop, while keeping the same window appearance. When Roblox is not
running, the animation behaves exactly as before (~17% while visible).

This is a reduction in Quadra's background CPU load, not a measured in-game FPS
improvement. Whether it moves Roblox's FPS depends on whether Roblox is
CPU-limited at the time and on how much of the core the backdrop was using; on
this 6-thread CPU, freeing ~18% of one thread removes real scheduler
contention, but the game's own frame time was not measured.

## Visual quality

- No Roblox graphics setting is read, written or overridden by this change.
- No FastFlags are added or changed. No renderer, resolution, render scale or
  frame cap is touched.
- The automatic renderer policy is unchanged:
  - actual VR launch → OpenGL through Mesa Zink,
  - normal desktop launch → native Vulkan,
  - VR with Zink unavailable → native OpenGL,
  - Vulkan unavailable → native OpenGL.
- Only Quadra's own backdrop stops redrawing while Roblox runs. The window
  keeps its last frame.

## Limitations

- **In-game FPS, frame times, 1% lows and stutter were not measured.** Roblox
  was not running during the measurement, and a repeatable in-game benchmark
  needs a fixed experience, camera and duration driven interactively. The
  numbers above are Quadra process CPU only.
- **GPU cost is not measured.** The headless compositor has no GPU, so
  `GSK_RENDERER=cairo` was used. On the real NVIDIA/KWin session, part of the
  backdrop work is texture upload and compositing; the CPU figure is the part
  that is comparable and that the pause removes.
- **VR was not measured.** Testing a headset session needs a connected headset
  and an OpenXR runtime. The change does not touch VR launch or renderer
  selection.
- **Overlay was measured in windowed fallback**, not as a layer-shell surface
  over a running game. Its idle cost was 0.1% of a core, so no overlay
  optimisation was made; changing it would have been unjustified.
- **One machine, one driver, one compositor.** The absolute percentages will
  differ on other hardware; the relative finding (animated backdrop dominates
  the launcher's idle cost, overlay is negligible) is what generalises.
- KWin's own compositing behaviour and NVIDIA driver heuristics were not
  altered. No kernel, governor, priority, affinity or system-wide environment
  changes were made.

## Reproducing

```sh
# Build
cargo build --release --workspace

# Headless compositor and isolated settings
mkdir -p /tmp/quadra-bench/run
chmod 700 /tmp/quadra-bench/run
XDG_RUNTIME_DIR=/tmp/quadra-bench/run \
  weston --backend=headless-backend.so --socket=quadra-bench \
  --width=1280 --height=800 --idle-time=0 &

# Config: background_effect = "warp" (or "none"), reduced motion false
XDG_RUNTIME_DIR=/tmp/quadra-bench/run WAYLAND_DISPLAY=quadra-bench \
  XDG_CONFIG_HOME=/tmp/quadra-bench/config \
  XDG_DATA_HOME=/tmp/quadra-bench/data \
  XDG_CACHE_HOME=/tmp/quadra-bench/cache \
  GDK_BACKEND=wayland GSK_RENDERER=cairo GTK_A11Y=none \
  dbus-run-session -- target/release/quadra

# Sample over 20 s while the window is mapped
read -r _ _ _ _ _ _ _ _ _ _ _ _ _ u1 s1 _ < /proc/<pid>/stat
sleep 20
read -r _ _ _ _ _ _ _ _ _ _ _ _ _ u2 s2 _ < /proc/<pid>/stat
echo $(( (u2-u1)+(s2-s1) ))   # ticks; divide by CLK_TCK * 20 for one-core %
```

For the overlay:

```sh
QUADRA_OVERLAY_WINDOWED=1 ... target/release/quadra-overlay --preview
```

## Disabling

Settings → Appearance → Animated background → turn off *Pause while Roblox
runs*. The config key is `background_pause_while_playing = false`. Deleting the
key restores the default (pause while playing).

## Still open

- Measuring real in-game frame times requires a scripted benchmark session in a
  fixed experience; that is the next useful step, and it needs the game to run.
- The Windows-style launcher effects (`launch_window` pulse) only run during
  the launch window, so they were left alone.
- The overlay's 120 ms DBus poll could become event-driven, but at 0.1% of a
  core total it is below the noise floor of this measurement.
