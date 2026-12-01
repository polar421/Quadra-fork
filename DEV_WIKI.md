# Quadra Developer Wiki

This is the single reference for building on Quadra: the public API, the hooks
extensions can receive, the manifest format, permissions, lifecycle, UI
contributions, examples, compatibility and the limits of the current system.

Everything documented here exists in the `iced-ui` branch. Anything planned is
labelled **Planned** and is not callable today.

## Table of contents

1. [Welcome to Quadra development](#1-welcome-to-quadra-development)
2. [Getting started](#2-getting-started)
3. [Architecture overview](#3-architecture-overview)
4. [API reference](#4-api-reference)
5. [Hook and event reference](#5-hook-and-event-reference)
6. [Extension development](#6-extension-development)
7. [Extension manifest reference](#7-extension-manifest-reference)
8. [Extension permissions](#8-extension-permissions)
9. [Extension lifecycle](#9-extension-lifecycle)
10. [Extension UI contributions](#10-extension-ui-contributions)
11. [Examples](#11-examples)
12. [Building and testing extensions](#12-building-and-testing-extensions)
13. [Distribution and installation](#13-distribution-and-installation)
14. [API compatibility](#14-api-compatibility)
15. [Security and privacy](#15-security-and-privacy)
16. [Current limitations](#16-current-limitations)
17. [Troubleshooting](#17-troubleshooting)
18. [Contributing to the developer platform](#18-contributing-to-the-developer-platform)

---

## 1. Welcome to Quadra development

Quadra is a Linux bootstrapper for the macOS Roblox Player and Studio clients.
The extension platform lets other programs observe Quadra, read a limited set of
its state and add small, declarative panels to its settings.

The platform has four parts:

- **Public API** — a versioned JSON-lines protocol (`api_version` 1) with
  sixteen methods. Extensions never link against Quadra's Rust internals.
- **Hooks** — fourteen read-only events that Quadra sends to extensions that
  subscribed to them.
- **Extension host** — Quadra starts every enabled extension as its own child
  process, speaks the protocol over stdin/stdout and keeps its UI responsive if
  an extension hangs or crashes.
- **Permission system** — capabilities declared in the manifest and granted by
  the user before an extension can run.

The API can read Quadra's version and platform, Roblox install and session
state, a whitelist of graphics, VR and launcher settings, mod names, the last
Health summary and the extension's own settings. It can write extension logs,
create attributed in-app notifications, publish read-only panel rows and ask
Quadra to launch or stop the Roblox client.

It deliberately cannot read or write sign-in material, arbitrary Quadra files,
arbitrary settings, arbitrary Roblox files or the network. See
[section 16](#16-current-limitations) for the complete list.

---

## 2. Getting started

### Build Quadra

Quadra is a Rust application. The buildable branch is `iced-ui`.

```sh
git clone https://github.com/QuadraHQ/Quadra
cd Quadra
git switch iced-ui
cargo build --locked
```

The binary is `target/debug/quadra`. A release build uses
`cargo build --locked --release`. Older AMD GPUs may need the repository's
`--features` flags; see the README for details.

Useful checks while developing the platform itself:

```sh
cargo fmt --all --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings -A clippy::field_reassign_with_default -A clippy::redundant_field_names -A clippy::too_many_arguments
```

### Run a test build

```sh
cargo run --locked
```

Settings → Extensions is the management page. With no extensions installed the
application works exactly as before; the extension platform is optional.

### Build your first extension

1. Copy `extensions/template/` somewhere outside the repository.
2. Copy `extensions/sdk/quadra_sdk.py` next to its `main.py`.
3. Change the manifest `id` and `name`.
4. Install the folder from Settings → Extensions → *Install from folder*.
5. Review the permissions it asks for and enable it.
6. Watch its log from the same page.

Python 3 is used by the examples and the SDK. Any language that can read and
write JSON lines works; the manifest entry point decides what runs.

---

## 3. Architecture overview

```
+-------------------------------------------------------------+
| Quadra (iced UI thread)                                     |
|                                                             |
|  Settings -> Extensions page        backend::extensions     |
|        |                                  |                 |
|        |  report / actions                | facts snapshot  |
|        v                                  v                 |
|  AppState <----------------------- extension host           |
|   (properties)                     (JSON lines, per child)  |
|                                          |  ^               |
|                          stdin  -------> |  |  <---- stdout  |
|                                          v  |               |
|                                   extension process          |
|                                   (your program)             |
+-------------------------------------------------------------+
```

- Quadra's UI reads an `ExtensionsReport` from `AppState`. Views never touch
  the filesystem or spawn processes; the backend builds the report.
- Installing, updating, removing and starting extensions happens in
  `src/backend/extensions/` (`manifest.rs`, `protocol.rs`, `store.rs`,
  `host.rs`) behind `src/backend/extensions.rs`.
- The host keeps one `Handle` per running extension with a bounded write queue,
  the child process and its subscriptions. Requests are answered on the UI
  thread with a fresh facts snapshot, so an extension cannot touch `AppState`
  directly.
- Each extension is a separate OS process. A panic, infinite loop or memory
  blow-up kills that process, not Quadra. The host notices end-of-file and
  records an error in the extension's report entry.

### Why a process and JSON lines?

Alternatives considered while designing this: a versioned Rust `dylib` API
(rejected: Rust has no stable ABI, and any internal refactor would break
extensions), WebAssembly (rejected for now: extra runtime and a much larger
maintenance surface, and filesystem/network access would still need a host
interface), and an in-process scripting host (rejected: a scripting error could
stall or crash the launcher).

A child process speaking JSON lines gives a hard fault boundary, language
freedom, and keeps the public contract to plain data. The trade-off is honest
and documented in [section 15](#15-security-and-privacy): the process is not a
security sandbox.

---

## 4. API reference

Status: **Stable** (API version 1) unless a method says otherwise.

### Request and response shape

Extension to Quadra:

```json
{"type": "request", "id": 1, "method": "app.info", "params": {}}
```

Quadra answers exactly once for that id:

```json
{"type": "response", "id": 1, "ok": true, "result": {}}
{"type": "response", "id": 1, "ok": false, "error": {"code": "permission_denied", "message": "..."}}
```

Error codes: `permission_denied`, `unknown_method`, `invalid_params`,
`unknown_setting`, `busy`, `internal_error`. Treat the message as text for a
human; branch on the code.

### Handshake

The first line Quadra sends is:

```json
{
  "type": "hello",
  "protocol": "quadra-extension",
  "protocol_version": 1,
  "api_version": 1,
  "quadra_version": "0.52.0",
  "extension_id": "org.example.thing",
  "permissions": ["app.read"],
  "settings": {"greeting_name": "Player"}
}
```

The extension answers with `{"type": "ready"}` when it is initialized. Quadra
does not wait for `ready` before sending events; read the handshake first or
queue input until initialized. `settings` contains the extension's own declared
settings with defaults already applied.

### Methods

#### `app.info`

- Permission: `app.read`
- Parameters: none
- Returns: `quadra_version`, `api_version`, `platform` (`linux`, `macos`,
  `windows` as reported by Rust), `runtime` (session type or `wayland`/`x11`
  fallback), `protocol` (protocol version).
- Example: `quadra.request("app.info")`.
- Errors: `permission_denied`.
- Limitations: no build hash, install path, account or session information.

#### `roblox.status`

- Permission: `roblox.read`
- Returns: `player_installed`, `player_version`, `studio_installed`,
  `studio_version`, `running`, `running_client` (`player`, `studio`, or
  `player` when nothing runs).
- Errors: `permission_denied`.
- Limitations: versions come from the installed release Quadra can see; an
  install made outside Quadra's prefix is not reported. No place, universe,
  server or account data is exposed.

#### `launch.status`

- Permission: `roblox.read`
- Returns: `can_play`, `running`, `running_client`.
- Limitations: `can_play` is Quadra's own readiness answer; it is not a promise
  that Roblox will start.

#### `config.list`

- Permission: `config.read`
- Returns: `keys`, the eleven readable setting names:
  `renderer`, `refresh_rate`, `presentation_mode`, `mangohud`,
  `video_memory_mb`, `custom_mods`, `preferred_region`, `vr`, `vr_render_scale`,
  `vr_mirror`, `vr_zink`.
- Limitations: this is a fixed whitelist, not Quadra's whole settings table.

#### `config.get`

- Permission: `config.read`
- Parameters: `key` (string, one of the names above)
- Returns: `key`, `value` (string, number or bool as JSON).
- Errors: `unknown_setting`, `invalid_params`.
- Limitations: read-only. A graphics or VR override must go through the user in
  Quadra's own settings; extensions cannot silently change renderer selection.

#### `settings.get`

- Permission: `config.read`
- Parameters: `key` (one of the extension's declared settings)
- Returns: `key`, `value` (empty string when unset).
- Errors: `unknown_setting` for settings the extension did not declare,
  `invalid_params`.
- Limitations: extension-scoped only. Quadra settings are never writable here.

#### `settings.set`

- Permission: `config.write`
- Parameters: `key` (declared), `value` (string, at most 500 characters)
- Returns: `{"saved": true}`.
- Errors: `unknown_setting`, `invalid_params`, `internal_error` when the grants
  file cannot be written.
- Limitations: values are strings; encode structured data yourself. Persisted
  in `~/.config/quadra/extensions.toml`.

#### `graphics.status`

- Permission: `graphics.read`
- Returns: `renderer` (the label Quadra selected), `vulkan` (whether any Vulkan
  driver was detected), `opengl` (whether a `libGL.so.1` was found in common
  library folders), `zink` (whether Mesa's EGL vendor file is present).
- Errors: `permission_denied`.
- Limitations: availability probes are cheap filesystem checks, not a full
  capability test. GPU names, driver versions and raw Vulkan devices are not
  exposed.

#### `vr.status`

- Permission: `vr.read`
- Returns: `enabled`, `mirror`, `render_scale`, `zink`, `runtime` (active
  runtime name or empty), `runtime_kind` (human label or empty).
- Errors: `permission_denied`.
- Limitations: no headset serial, no per-eye data, no OpenXR session handle and
  no runtime control.

#### `mods.list`

- Permission: `mods.read`
- Returns: `mods`, a list of `{name, enabled}`.
- Errors: `permission_denied`.
- Limitations: names and enabled state only. No file paths, hashes, conflicts,
  bytes or the ability to enable, disable or modify a mod.

#### `diagnostics.summary`

- Permission: `diagnostics.read`
- Returns: `failing`, `warnings`, `ready` (counts from the last Health report)
  and `checked_at` (Unix seconds, `0` when no check has run).
- Limitations: counts only. No findings text, paths, environment or sign-in
  details, so diagnostics cannot leak authentication material.

#### `notifications.create`

- Permission: `notifications.create`
- Parameters: `title` (1–80 characters), `body` (1–400 characters)
- Returns: `{"delivered": true}`. The notice appears under *Notifications from
  extensions* on the Extensions page, attributed to the extension.
- Errors: `invalid_params`, `permission_denied`.
- Limitations: in-app only. Extensions cannot raise system notifications or
  dialogs, cannot include clickable actions and cannot replace Quadra's own
  notices. The newest 50 are kept in memory for the session.

#### `logs.write`

- Permission: `logs.write`
- Parameters: `message` (1–2000 characters), `level` (`info` default, `warn`,
  `error`, `debug`)
- Returns: `{"written": true}`. Written to
  `~/.local/share/quadra/logs/extensions/<id>.log`.
- Limitations: newlines are flattened to spaces so one entry stays one line.
  Quadra does not read extension logs back through the API.

#### `ui.set` — Experimental

- Permission: `ui.contribute`
- Parameters: `rows`, a list of `{label, value}` (at most 12 rows, label 1–40
  characters, value at most 120). Duplicate labels collapse to the first row.
- Returns: `{"shown": true}`. Rows appear in the extension's card on the
  Extensions page while it runs; stopping or disabling clears them.
- Errors: `invalid_params`, `permission_denied`.
- Limitations: declarative text rows only. No widgets, styling, callbacks,
  navigation, arbitrary Iced elements, Home-screen replacement or account UI.

#### `launch.player` — Experimental

- Permission: `launch.control`
- Parameters: none
- Returns: `{"requested": true}` once Quadra accepts the request.
- Errors: `busy` when Roblox is already running, `permission_denied`.
- Limitations: this is the same code path as Quadra's Play button, including
  its own readiness checks and error dialogs. There are no launch options,
  place targeting, profile selection or cancellation. A request does not mean
  the client started.

#### `launch.stop` — Experimental

- Permission: `launch.control`
- Parameters: none
- Returns: `{"requested": true}`.
- Errors: `permission_denied`.
- Limitations: asks Quadra to stop the client it started; it cannot kill
  unrelated processes and does not report whether the process ended.

### Message limits

- One JSON message per line, at most 64 KiB. A longer line stops the extension.
- A write queue of 256 host-to-extension messages; a full queue drops the event
  and eventually stops an extension that keeps ignoring input.
- More than five unreadable messages stops the extension with a recorded error.
- Requests are answered in order of arrival; the host processes one at a time.

---

## 5. Hook and event reference

Events are asynchronous notifications. They are **read-only**: a handler cannot
cancel an operation, change data, block Quadra's launch path or return a value.
Quadra sends an event only if the extension subscribed in its manifest **and**
holds the event's permission.

Delivery format:

```json
{"type": "event", "name": "roblox.running", "payload": {"client": "player", "process_id": 4242}}
```

| Identifier | Fires when | Payload | Permission |
|---|---|---|---|
| `app.ready` | Quadra finished startup and started enabled extensions | `quadra_version`, `api_version` | `app.read` |
| `app.shutdown` | Quadra is exiting, before extension processes are stopped | `quadra_version` | `app.read` |
| `config.saved` | Quadra wrote its settings file | `saved: true` | `config.read` |
| `roblox.launch_started` | Immediately before spawning the Player | `client` (`player`) | `session.events` |
| `roblox.running` | After the Player process spawned | `client`, `process_id` | `session.events` |
| `roblox.launch_failed` | The Player process could not be spawned | `client`, `error` | `session.events` |
| `roblox.closed` | The Player process exited or was stopped | `client`, `crashed`, `seconds` | `session.events` |
| `roblox.version_changed` | A refresh found a different non-empty Player or Studio version | `client`, `version` | `roblox.read` |
| `studio.launch_started` | Immediately before spawning Studio | `client` (`studio`) | `session.events` |
| `studio.launched` | After the Studio process spawned | `client`, `process_id` | `session.events` |
| `studio.launch_failed` | The Studio process could not be spawned | `client`, `error` | `session.events` |
| `studio.closed` | The Studio process exited or was stopped | `client`, `crashed`, `seconds` | `session.events` |
| `graphics.renderer_changed` | Quadra's `renderer` setting changes | `renderer` | `graphics.read` |
| `vr.mode_changed` | Quadra refreshes its VR report (including startup) | `enabled`, `runtime` | `vr.read` |

### Timing and guarantees

- `*_launch_started` fires before `spawn`, so a failure is always preceded by
  it. `*_running`/`*_launched` fire only after a successful spawn.
  `*_launch_failed` fires only when the spawn itself fails; failures after the
  process starts appear in the live log, not as hook events.
- `roblox.closed` fires once per started process. `crashed` is true when the
  process exited unsuccessfully and the user was not stopping it.
- `roblox.version_changed` is emitted during Quadra's refresh scan and only on
  a change, never on the first scan of an empty value.
- `vr.mode_changed` is emitted on every VR report refresh, including the first
  one at startup. Compare `enabled`/`runtime` yourself for transitions.
- `config.saved` is emitted after Quadra writes its own settings file. It is
  not emitted for `settings.set`, which only writes the extension's grants
  file. Do not write settings in response to `config.saved` or you create a
  loop.
- `app.shutdown` is best effort. A forced kill, crash or machine power loss does
  not deliver it.
- Events are queued per extension, never coalesced and never replayed. If an
  extension is stopped, events stop with it. Quadra does not resend missed
  events after a restart.
- Payloads use the same JSON types on every platform. `process_id` is an OS
  process id; it is informational, not a handle an extension can control.
- Hooks that are not listed here do not exist. In particular there is no
  "settings changed" event for arbitrary settings, no account/session events,
  no overlay hooks, no file hooks and no pre-launch veto hook.

### Subscription example

```python
from quadra_sdk import Extension

quadra = Extension()


@quadra.on("roblox.closed")
def closed(payload):
    quadra.log("Roblox closed, crashed=%s, %ss" % (payload["crashed"], payload["seconds"]))


quadra.run()
```

with `subscriptions = ["roblox.closed"]` and `session.events` in the manifest.

---

## 6. Extension development

An extension is a folder with a `manifest.toml` and a program it starts. Quadra
passes no secrets in argv or environment; the protocol carries everything.

Minimal extension:

```
my-extension/
├── manifest.toml
├── main.py
└── quadra_sdk.py   (copied from extensions/sdk/)
```

`manifest.toml`:

```toml
id = "org.example.hello"
name = "Hello"
description = "Logs when Quadra is ready."
author = "You"
version = "0.1.0"
api = 1
entry = ["python3", "main.py"]
permissions = ["app.read"]
subscriptions = ["app.ready"]
```

`main.py`:

```python
from quadra_sdk import Extension

quadra = Extension()


@quadra.on("app.ready")
def ready(payload):
    info = quadra.request("app.info")
    quadra.log("Quadra %s on %s" % (info["quadra_version"], info["platform"]))


quadra.run()
```

To develop without packaging:

1. Put the folder directly under
   `~/.local/share/quadra/extensions/<id>/` (or install it once from the UI and
   edit the installed copy).
2. Keep `quadra_sdk.py` next to `main.py`.
3. Settings → Extensions → *Refresh*.
4. Enable it and watch its log. There is no auto-reload of a running process:
   disable and enable after code changes, or restart Quadra.

Any language is allowed. The process must read JSON lines from stdin and write
JSON lines to stdout; diagnostics should go to stderr, which Quadra appends to
the extension log.

---

## 7. Extension manifest reference

The manifest is TOML and is parsed strictly: unknown fields are rejected, so a
typo fails installation instead of being ignored.

| Field | Type | Required | Rules |
|---|---|---|---|
| `id` | string | yes | 3–64 characters of lowercase letters, digits, `.`, `-`, `_`; starts and ends with a letter or digit; unique |
| `name` | string | yes | 1–80 characters |
| `description` | string | no | at most 400 characters |
| `author` | string | no | free text |
| `version` | string | yes | `MAJOR.MINOR.PATCH`, optional prerelease suffix |
| `api` | integer | no | must equal `1`; defaults to `1` |
| `min_quadra` | string | no | minimum Quadra version, same version syntax |
| `entry` | array of strings | yes | program plus up to 15 arguments; the program is not resolved through the extension's folder automatically |
| `subscriptions` | array of strings | no | each must be a documented hook; each requires that hook's permission |
| `permissions` | array of strings | no | required permission IDs; `network.access`, `files.read` and `files.write` are rejected |
| `optional_permissions` | array of strings | no | declared for the future; not granted automatically and not shown as required |
| `dependencies` | array of strings | no | extension IDs that must be installed and enabled |
| `settings` | array of tables | no | see below |

Setting tables:

| Field | Type | Required | Rules |
|---|---|---|---|
| `key` | string | yes | 1–40 characters of lowercase letters, digits, `.`, `-`, `_`; unique |
| `label` | string | yes | shown in Quadra |
| `description` | string | no | shown under the label |
| `default` | string | no | initial value delivered in `hello.settings` |

Validation happens before anything is copied or run. A manifest with an unknown
field, a duplicate setting, an unknown permission, an unknown hook, a
subscription without its permission, an incompatible API version or an invalid
version string is refused, and the folder appears under *Couldn't be read*.

The manifest is never used to grant permissions — that is always the user's
choice in the permission dialog.

---

## 8. Extension permissions

Permissions are declared in the manifest and granted by the user. The dialog
lists every required permission with its description; cancelling leaves the
extension installed but stopped and marked *Permissions needed*.

| Permission | Purpose |
|---|---|
| `app.read` | Read app info; receive `app.ready` and `app.shutdown` |
| `roblox.read` | Read Roblox/Studio install, version and launch readiness; receive version changes |
| `session.events` | Receive Roblox/Studio launch and close events |
| `config.read` | Read the eleven whitelisted settings, the extension's own settings, and `config.saved` |
| `config.write` | Write the extension's own declared settings |
| `graphics.read` | Read renderer and Vulkan/OpenGL/Zink availability; receive renderer changes |
| `vr.read` | Read VR mode, runtime and render scale; receive VR changes |
| `mods.read` | List mod names and enabled state |
| `notifications.create` | Create attributed in-app notices |
| `logs.write` | Write to the extension's own log |
| `diagnostics.read` | Read Health counts |
| `ui.contribute` | Publish read-only rows on the Extensions page |
| `launch.control` | Ask Quadra to launch or stop the Roblox client |

Permissions are enforced on the host for every request and every event. A
missing permission produces `permission_denied`; it cannot be bypassed by
crafting parameters, by subscribing without declaring the hook, or by sending
direct `notify`/`ui`/`log` messages instead of requests.

Reserved identifiers `network.access`, `files.read` and `files.write` exist in
the documentation only so manifests that ask for them fail loudly. There is no
implementation behind them today.

Granted permissions are stored in
`~/.config/quadra/extensions.toml`. Removing an extension removes its grants.
When an update introduces a permission the previous version did not have, the
grants are revoked and the extension must be reviewed again before it can run.

---

## 9. Extension lifecycle

1. **Discovery** — Quadra scans
   `~/.local/share/quadra/extensions/` when the Extensions page opens, when the
   extension list changes and at startup. Folders are sorted by id.
2. **Manifest validation** — malformed manifests become *Couldn't be read*
   entries and are never executed.
3. **Compatibility checking** — API version must match; `min_quadra` must be at
   most the running Quadra version. Failures show *Incompatible* and cannot be
   enabled.
4. **Dependency checking** — every id in `dependencies` must be installed and
   enabled.
5. **Permission review** — enabling without all required grants opens the
   review dialog; it does not start the process.
6. **Loading** — the host spawns `entry` with the extension folder as the
   working directory, stdin/stdout piped and stderr appended to the log.
7. **Initialization** — Quadra sends `hello`, then `{"type": "ready"}` when the
   extension says so. Events may arrive before `ready`; the SDK handles this.
8. **Runtime** — requests are answered from a fresh facts snapshot; events are
   delivered in order; logs, notices and UI rows are attributed to the id.
9. **Error handling** — a crash or unexpected exit marks *Stopped by an error*
   and stores the reason. Quadra keeps running. An extension that stops reading
   is stopped after its queue fills.
10. **Disabling** — Quadra sends `shutdown`, removes the handle and kills the
    child. Subscriptions and UI rows are dropped; settings and grants remain.
11. **Unloading** — the same path as disabling; no background process is left
    behind.
12. **Updating** — stop, unpack into a staging folder, verify the manifest and
    id, replace the old folder with rollback on failure. Grants survive unless a
    new permission appears.
13. **Removal** — stop, delete the folder, remove grants and settings, keep the
    log file for inspection.

An extension that is not installed, not enabled, incompatible, missing a
permission or missing a dependency never starts.

---

## 10. Extension UI contributions

Status: **Experimental**.

Extensions can add up to twelve read-only rows to their own card on
Settings → Extensions, using `ui.set` or a direct `{"type": "ui"}` message:

```json
{"type": "ui", "rows": [{"label": "Roblox Player", "value": "0.700"}]}
```

Rows use Quadra's existing preference styling, so they cannot clash with the
rest of the interface. There is no layout, colour, font, icon or widget control.

Lifecycle: rows appear while the extension is running, are replaced on every
`ui.set`, and disappear when it stops. Send a new full list rather than trying
to patch one row.

Extensions cannot:

- replace or hide the Home screen, account screens or authentication UI;
- add navigation entries, context-menu actions, overlays or dialogs;
- inject native Iced widgets or arbitrary HTML/CSS;
- intercept clicks or run code when a row is clicked;
- show system notifications.

Accessibility: rows are plain labels and values in Quadra's existing text
widgets, inheriting the user's font scale and theme. An extension cannot
introduce an inaccessible custom control because it cannot introduce controls
at all.

---

## 11. Examples

All examples live under `extensions/examples/`, use the real SDK and the real
API, and are validated against the real manifest rules by a test in
`src/backend/extensions.rs`.

| Example | What it shows | Permissions |
|---|---|---|
| `01-app-info` | `app.info`, logging | `app.read` |
| `02-session-notifier` | Roblox running/closed notices, crash flag, playtime | `session.events`, `notifications.create` |
| `03-launch-notifier` | launch started/failed notices | `session.events`, `notifications.create` |
| `04-graphics-status` | renderer and API detection, renderer changes | `app.read`, `graphics.read`, `logs.write` |
| `05-vr-status` | VR mode notices with the active runtime | `app.read`, `vr.read`, `notifications.create` |
| `06-settings-demo` | declared settings, `config.list`, `config.get`, `settings.get/set` | `app.read`, `config.read`, `config.write`, `logs.write` |
| `07-multi-event` | one logger subscribed to nine hooks | `app.read`, `roblox.read`, `session.events`, `graphics.read`, `vr.read`, `config.read`, `logs.write` |
| `08-ui-panel` | read-only status rows for Roblox versions | `app.read`, `roblox.read`, `ui.contribute` |

A starter template is in `extensions/template/`.

Run an example directly against a fake host (useful without launching Quadra):

```sh
python3 - <<'EOF'
import json, subprocess
p = subprocess.Popen(["python3", "main.py"], cwd="extensions/examples/01-app-info",
                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
p.stdin.write(json.dumps({"type": "hello", "permissions": ["app.read"], "settings": {}}) + "\n")
p.stdin.write(json.dumps({"type": "event", "name": "app.ready", "payload": {}}) + "\n")
p.stdin.write(json.dumps({"type": "response", "id": 1, "ok": True,
                          "result": {"quadra_version": "0.52.0", "api_version": 1,
                                     "platform": "linux", "runtime": "wayland"}}) + "\n")
p.stdin.flush()
print(p.stdout.readline())
p.terminate()
EOF
```

The example folders need `quadra_sdk.py` next to `main.py` for direct runs;
package them with `extensions/tools/package.py` to get a zip that already
contains it.

---

## 12. Building and testing extensions

- **SDK** — `extensions/sdk/quadra_sdk.py`: handshake, requests, event
  decorators, logging, notices, UI rows, settings access.
- **Packaging** — `python3 extensions/tools/package.py <folder>` validates that
  a manifest exists and writes `<folder>.zip` with the SDK included. The output
  is what *Install from file* expects.
- **Development mode** — install the folder itself, keep the SDK beside
  `main.py`, edit, then disable/enable to restart the process. Folder installs
  copy the folder; they do not link it, so reinstall after edits outside the
  installed copy.
- **Logs** — `~/.local/share/quadra/logs/extensions/<id>.log` contains stderr
  and everything sent with `logs.write`. The Extensions page has an *Open log*
  action.
- **Protocol debugging** — the host is line-based. Write a small harness that
  sends `hello` and `event` lines and prints what the extension emits; the
  example harness above is enough to test request/response code.
- **Testing in Quadra** — the extension card shows state, missing permissions,
  subscriptions, declared settings, error text and UI rows, which is usually
  enough to see where a failure is.
- **Rust tests** — `cargo test --locked extensions` covers manifest validation,
  permission enforcement, install/update/remove, settings persistence, event
  ordering, crashes, unload and every example manifest.

There is no extension test framework, emulator, hot reload or debugger
integration.

---

## 13. Distribution and installation

A package is a zip whose root contains `manifest.toml` (or a single top-level
folder containing it). Quadra also accepts a plain folder.

Install paths:

- Settings → Extensions → *Install from file* (zip).
- Settings → Extensions → *Install from folder*.
- Copy a folder into `~/.local/share/quadra/extensions/<id>/` and refresh.

Installation copies the package into the extensions folder, validates the
manifest first, refuses an id that is already installed (use Update), unpacks
with path-traversal protection and at most 2000 files, and leaves the
extension disabled until the user enables it. Update requires the same id.

There is no marketplace, registry, signing or automatic update. A zip is not
verified beyond its manifest; only install packages you trust.

---

## 14. API compatibility

- `API_VERSION` is `1`. The handshake reports it, `app.info` reports it, and a
  manifest whose `api` differs is refused.
- `min_quadra` lets an extension refuse older Quadra builds it was not tested
  against. Quadra compares dotted versions numerically and ignores prerelease
  suffixes, so `0.50.0-alpha.3` satisfies `min_quadra = "0.50.0"`.
- Adding a method, a hook, a permission or an optional manifest field is a
  backwards-compatible change that keeps API version 1.
- Removing or changing the meaning of a method, payload field or permission
  requires a new `API_VERSION` and a migration section here. Current version 1
  has no deprecated methods.
- Quadra never silently loads an extension built for another API version. It
  shows *Incompatible* with the reason.
- Compatibility is only guaranteed for the API surface documented in this file.
  Internal Rust types, file layouts, log formats and database files are not
  public API and may change.
- When an API change lands, this wiki changes in the same commit.

---

## 15. Security and privacy

### What is protected

- Extensions never receive `.ROBLOSECURITY`, account cookies, authentication
  tokens, passwords, private-server links or the account session.
- The API has no method that returns a file path, account name, cookie, token
  or arbitrary setting. Diagnostics expose counts, not findings.
- Authentication and account UI cannot be replaced or observed through the
  extension API.
- Extensions cannot write Quadra settings, install or modify mod files, change
  graphics selection or VR configuration.
- Every request and every event is permission-checked on the host. Direct
  `notify`, `ui` and `log` messages are checked too.
- Manifests are validated strictly before execution; invalid permissions and
  unknown hooks are rejected.

### What isolation actually guarantees

Each extension runs as a **separate child process**. That gives:

- a crash, panic or abort cannot take down Quadra;
- an extension that stops reading cannot block the UI: queues are bounded,
  writes are non-blocking and an unresponsive extension is stopped;
- stopping an extension kills its process, so no background process is left;
- stdin closes when Quadra stops, which the SDK treats as shutdown.

It does **not** provide:

- a filesystem sandbox — the process runs as your user and can read files your
  user can read, including Quadra's config and log folders;
- a network sandbox — the process can use the network like any program;
- CPU, memory or disk limits — a malicious extension can consume resources
  until you stop it or the system intervenes;
- syscall filtering, seccomp, namespaces, containers or a separate user;
- protection from a malicious extension doing harm outside the API. Permissions
  restrict what Quadra will tell or do for it, not what the OS allows it to do.

Do not describe extensions as sandboxed. The correct description is
"process-isolated with a capability-checked API".

### Sensitive data rules

- Never ask the user for their Roblox cookie or password in an extension.
- Never log tokens, cookies or private-server codes, even if you can read them
  outside the API.
- Notices, logs and UI rows are visible to the user and stored in memory or on
  disk; keep them free of secrets.
- Extension metadata (name, description, author) is shown to the user and must
  not contain secrets either.

---

## 16. Current limitations

**Not available**

- `network.access`, `files.read`, `files.write`: declared but rejected. There is
  no network API, no file picker API and no path access.
- No arbitrary Quadra configuration or unrelated settings writes.
- No mod file changes, no mod enable/disable, no file installation.
- No graphics or VR overrides; extensions can read but not select.
- No launching with options, place IDs, private servers or profiles.
- No interception, cancellation, delay or modification of any Quadra action.
- No custom native widgets, overlays, navigation entries, context menus,
  dialogs or system notifications.
- No account, cookie, authentication or private-server data.
- No access to Quadra's internal Rust structs, memory or IPC beyond this
  protocol.
- No marketplace, discovery service, signing, reputation or automatic updates.
- No per-extension resource limits, timeouts for handlers or restart
  supervision: a crash stays stopped until the user enables it again.
- No Windows or macOS testing for the extension host; it is developed and
  tested on Linux, which is Quadra's target platform.

**Why**

- Filesystem and network permissions need a real sandbox to mean anything; a
  permission that only says "please don't" would be misleading.
- UI is declarative to keep the external contract stable and prevent extensions
  from imitating Quadra's account or security UI.
- Launch control goes through Quadra's existing code path so readiness checks,
  error dialogs and cleanup stay in one place.

**Platform-specific**

- `graphics.status` availability probes reflect Linux library locations. On
  other platforms `vulkan`, `opengl` and `zink` may all be false even when a
  renderer works.
- VR values depend on the local OpenXR runtime; an empty `runtime` means none
  was detected.
- `roblox.status` reports what Quadra's prefix contains. Externally installed
  clients are invisible.

**Planned, not implemented**

- Optional network and scoped-file permissions with an enforcing sandbox.
- Extension-owned settings editing UI.
- A signed package format and an extension index.
- Richer declarative UI components.
- Per-extension CPU/memory limits and automatic restart policy.

---

## 17. Troubleshooting

**The extension never starts**

- The card says *Permissions needed*: open Review, read the list, allow.
- *Incompatible*: check `api` is `1` and `min_quadra` is not newer than
  Quadra's version.
- A dependency is missing or disabled: enable it first.
- Check the manifest id is unique and valid.

**"Couldn't be read" after install**

- The manifest has an unknown field, duplicate setting, invalid permission,
  unknown hook, missing required field or bad version. The card shows the
  parser's reason.

**The extension exits immediately**

- Run its entry command by hand in the extension folder.
- Missing SDK: `quadra_sdk.py` must be beside `main.py` or inside the package.
- Wrong interpreter: `entry = ["python3", "main.py"]` assumes `python3` is on
  PATH; use an absolute path if needed.
- Check the log for stderr and a traceback.

**Requests fail with `permission_denied`**

- Add the permission to the manifest, reinstall/update, then review and grant
  it. Subscriptions also require the matching permission.

**Events never arrive**

- Add the hook to `subscriptions` and include the hook's permission.
- Only events that occur after the extension starts are delivered.
- `app.ready` fires once at startup; an extension enabled later misses it. Use
  `hello`/`ready`, or query state with a request instead.

**The extension is stopped after a while**

- It stopped reading stdin and its queue filled, or it sent more than five
  unreadable messages. Look at the log; do not write unbounded output or block
  the read loop with long work.

**The UI shows stale rows**

- Rows are cleared when the process stops. Send a fresh full list after
  changing data; do not assume rows persist across restarts.

**Logs are empty**

- Only stderr goes to the log automatically. `logs.write` needs `logs.write`
  permission and a message that is not blank.

**Settings do not persist**

- The key must be declared under `[[settings]]`; only those keys are accepted
  by `settings.get`/`settings.set`. Check the config file is writable.

**Quadra works but the extension tab looks wrong**

- The tab is plain settings rows by design. If it renders incorrectly, that is
  a Quadra bug; include the extension and a screenshot in an issue.

---

## 18. Contributing to the developer platform

The platform lives in:

- `src/backend/extensions.rs` — report model, actions, facts and event fan-out.
- `src/backend/extensions/manifest.rs` — manifest parsing, permissions, hooks.
- `src/backend/extensions/protocol.rs` — request dispatch and error contract.
- `src/backend/extensions/store.rs` — install, update, remove, grants, settings.
- `src/backend/extensions/host.rs` — process spawning and the line protocol.
- `src/pages/settings/extensions.rs` — the Extensions page.
- `extensions/` — SDK, examples, template and packaging tool.

Guidelines for adding a hook:

1. Pick a name in the existing `area.thing` style and add it to `Event`.
2. Give it the narrowest existing permission that fits; do not add a permission
   for one hook unless it exposes a genuinely new kind of data.
3. Fire it only from the real code path, with a stable JSON payload, and
   document timing, payload and limits in this file in the same change.
4. Add a test proving the manifest requirement and the dispatch permission.
5. Add it to an example if it demonstrates something new.

Guidelines for adding an API method:

1. Add the method to `dispatch` and to `required_permission` (a test fails if a
   method has no permission).
2. Validate every parameter and cap every string.
3. Never return secrets, file paths, internal ids or full settings dumps.
4. Document parameters, return value, errors, limitations and status here.
5. Add a protocol test for the happy path and each rejection.

Guidelines for changing the protocol:

- API version 1 is additive only. Breaking changes need a new `API_VERSION`, a
  compatibility check and a migration note in [section 14](#14-api-compatibility).
- Keep the manifest strict so typos fail early.
- Keep the host non-blocking; never await an extension from the UI thread.

To request a capability that does not exist, open an issue describing the use
case and the data or action needed, and note which existing permission is
closest. Requests for filesystem or network access must come with an
enforcement design; "trust the extension" is not enough.
