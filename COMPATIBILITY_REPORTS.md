# Compatibility reports

Quadra can keep a small, local record of Roblox launch outcomes and, when the
user explicitly enables sharing, send those records to a community
compatibility database. The feature is off by default.

The goal is to answer questions such as "do systems with this GPU and driver
launch Roblox?" and "is this error concentrated on one graphics backend?" It is
not a telemetry stream and it does not collect logs.

## What is stored

One report is recorded after a launch finishes, after a launch is stopped, or
after a launch fails. A report contains:

| Field | Meaning |
| --- | --- |
| `schema` | Payload schema, currently `1`. |
| `collected_on` | UTC date (`YYYY-MM-DD`), with no time of day. |
| `quadra_version` | Quadra version that made the report. |
| `rosemary_version` | Installed Quadra Rosemary version, or an empty string. |
| `client` | `roblox` or `studio`. |
| `distro` | Linux distribution name and version. |
| `kernel` | Kernel version prefix, without a local build suffix. |
| `desktop` | Known desktop environment, or `Other`. |
| `session` | `wayland`, `x11`, `tty` or `other`. |
| `gpu_vendor` / `gpu_model` | GPU reported by Vulkan, or the local device name. |
| `gpu_driver` | Kernel driver name, such as `amdgpu` or `nvidia`. |
| `gpu_driver_version` | Driver or kernel module version when one is readable. |
| `vulkan_version` | Vulkan API version reported by the device. |
| `graphics_api` | Backend actually used, such as `Vulkan` or `OpenGL via Zink`. |
| `requested_graphics_api` | Backend selected in Settings, such as `Automatic`. |
| `vulkan` / `zink` | Whether each renderer was available. |
| `vr` | Whether this was a VR launch. |
| `roblox_version` | Installed Roblox version. |
| `runner` | `quadra`, `butter`, `sober`, `vinegar` or `custom`. |
| `flatpak` | Whether Quadra is running from a Flatpak. |
| `launched` | Whether Roblox reached a running game with graphics started. |
| `outcome` | `clean`, `crashed`, `stopped`, `failed`, `closed_before_graphics` or `pending`. |
| `error_category` | `none`, `graphics`, `startup`, `download`, `prefix`, `mods`, `vr`, `process` or `unknown`. |
| `session_length` | `brief` (<1 min), `short` (1–10 min), `medium` (10–60 min), `long` (1–4 h) or `very_long` (>4 h). |

The upload body is one report object. For example:

```json
{
  "schema": 1,
  "collected_on": "2026-12-01",
  "quadra_version": "0.53.0",
  "rosemary_version": "0.5.0",
  "client": "roblox",
  "distro": "Fedora Linux 42",
  "kernel": "6.15.4",
  "desktop": "KDE",
  "session": "wayland",
  "gpu_vendor": "AMD",
  "gpu_model": "Radeon RX 7800 XT (RADV NAVI32)",
  "gpu_driver": "amdgpu",
  "gpu_driver_version": "6.15.4",
  "vulkan_version": "1.4.313",
  "graphics_api": "Vulkan",
  "requested_graphics_api": "Automatic",
  "vulkan": true,
  "zink": false,
  "vr": false,
  "roblox_version": "0.700.0.7000000",
  "runner": "quadra",
  "flatpak": false,
  "launched": true,
  "outcome": "clean",
  "error_category": "none",
  "session_length": "medium"
}
```

## What is never collected

The report builders do not have access to, and the payload cannot contain:

- usernames, display names, account IDs or profile links;
- authentication cookies, session tokens or CSRF tokens;
- private server codes, join links or place IDs;
- raw logs, stack traces, error text, command lines or environment variables;
- hostnames, IP addresses, MAC addresses, serial numbers or file paths;
- files, screenshots, chat, notes or game history.

Errors are reduced to the categories above before a report is created. Free
text fields are trimmed, stripped of control characters and length-limited.
There is deliberately no persistent installation ID, so reports cannot be
joined into one person's history.

A report does reveal the source IP to the database server, as any HTTPS request
does. The collector should not log client IPs with reports and should publish a
retention policy.

## Local storage

Reports are kept in:

```
<Quadra data directory>/compatibility/reports.json
```

The file contains at most 200 reports. Its top-level `version` is `1`, and each
entry is `{ "report": { ... }, "uploaded": true|false }`. The `uploaded` flag is
local bookkeeping and is not part of the report sent to a database.

Settings › Diagnostics can export the reports as JSON, delete all of them, or
preview the exact next payload. Deleting reports does not need a restart.

## Enabling and sending

Sharing is controlled by **Settings › Diagnostics › Share anonymous compatibility
reports**. It is off by default. Turning it off stops new reports and pending
uploads; existing reports stay on the device until deleted or exported.

With sharing on, Quadra records reports locally. **Send now** uploads all pending
reports. If no endpoint is configured, the page says so, local trends still
work, and no network request is made.

The endpoint is read at runtime from `QUADRA_COMPATIBILITY_ENDPOINT`, then from
the value compiled into the binary:

```sh
QUADRA_COMPATIBILITY_ENDPOINT=https://compatibility.example.com ./quadra
QUADRA_COMPATIBILITY_ENDPOINT=http://127.0.0.1:8787 cargo run
```

Only `https://` endpoints and loopback `http://127.0.0.1:<port>` or
`http://localhost:<port>` endpoints are accepted. Plain HTTP to a remote host is
rejected so a report cannot be sent unencrypted by accident. The endpoint is a
base URL; Quadra appends the paths below.

## Collector contract

A deployable reference collector is in
[`compatibility-server/`](compatibility-server/). It is a Cloudflare Worker with
D1 storage, validation and the two endpoints below. The contract is still
documented here so another service can implement it.


### `POST /v1/reports`

Request body: one report object as shown above, with
`Content-Type: application/json`.

Response: any `2xx` status is success. The client does not send an account,
cookie, API key or installation ID. A collector should validate the schema and
field limits, store the report, and return `2xx` without echoing the body.

### `GET /v1/overview`

Response body: the aggregate overview shown in the Diagnostics page. All counts
are integers. `by_gpu`, `by_backend`, `by_distro` and `by_error` are sorted
arrays of groups; `successful` means Roblox launched and did not crash.

```json
{
  "total": 1240,
  "successful": 1101,
  "crashed": 74,
  "failed": 41,
  "stopped": 18,
  "closed": 1127,
  "not_launched": 41,
  "by_gpu": [
    { "label": "AMD Radeon RX 7800 XT", "total": 220, "successful": 209 }
  ],
  "by_backend": [
    { "label": "Vulkan", "total": 900, "successful": 858 }
  ],
  "by_distro": [
    { "label": "Fedora Linux 42", "total": 310, "successful": 296 }
  ],
  "by_error": [
    { "label": "Graphics", "total": 37, "successful": 0 }
  ]
}
```

The reference collector hides groups smaller than three reports, and operators
should set their own minimum before publishing trends. `total` is the number of
reports in the current aggregation window, not an all-time count. `successful` counts launched, non-crashed reports; the outcome
counts can overlap with it. `closed` counts clean and closed-before-graphics
outcomes; a crash, failure or stop is not closed. `not_launched` counts reports
where `launched` is false.

The client displays the overview without joining it to local reports. If the
request fails, it keeps local trends visible and shows a non-fatal status.

## Operating a collector

- Keep the collector a dumb, narrowly scoped receiver: validate JSON, cap body
  size (for example 16 KiB), ignore unknown fields and store only accepted
  reports.
- Aggregate only after validation. Do not return raw reports from the public
  overview endpoint.
- Do not store client IP addresses alongside reports. If abuse protection needs
  addresses, keep them in a separate short-lived operational log and document
  it.
- Choose a retention window and a minimum group size before publishing trends;
  small groups can identify a single machine. The app itself shows all local
  groups, so a public collector should suppress groups below its chosen
  threshold.
- Serve over HTTPS. The client rejects plain remote HTTP.
- A static JSON overview can be rebuilt on a schedule; the client only needs
  `GET /v1/overview` to return valid JSON.
