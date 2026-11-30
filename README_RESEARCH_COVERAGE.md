# README research coverage

**255,988 actual READMEs were opened and parsed** (42,844 live GitHub fetches plus 213,144 README files from the public Stack v3 snapshot). **98,609** of those passed the category relevance and evidence rules and form the counted inventory. Only actual README content is counted; search listings, descriptions, and summaries are not.

| Research category | Required | Actually inspected | Remaining | Status |
|---|---:|---:|---:|---|
| 01 — Roblox ecosystem, development projects, and compatibility tools | 10,000 | 940 | 9,060 | **shortfall** |
| 06 — Gaming overlays, companion applications, and desktop widgets | 10,000 | 429 | 9,571 | **shortfall** |
| 08 — KDE Plasma, Wayland, KWin, and compositor projects | 10,000 | 2,643 | 7,357 | **shortfall** |
| 03 — Game launchers, game libraries, and game management | 10,000 | 486 | 9,514 | **shortfall** |
| 04 — Game compatibility, emulation, virtualization, and runtime tools | 10,000 | 3,908 | 6,092 | **shortfall** |
| 05 — Game mods, plugins, mod managers, and community tooling | 10,000 | 4,250 | 5,750 | **shortfall** |
| 09 — Rust desktop applications and GUI projects | 10,000 | 1,969 | 8,031 | **shortfall** |
| 14 — Icon libraries, typography, fonts, and visual asset systems | 10,000 | 2,539 | 7,461 | **shortfall** |
| 15 — Desktop customization, docks, panels, themes, and window managers | 10,000 | 14,511 | 0 | met |
| 13 — Design systems, UI component libraries, and visual frameworks | 10,000 | 3,312 | 6,688 | **shortfall** |
| 02 — Linux gaming applications and gaming utilities | 10,000 | 482 | 9,518 | **shortfall** |
| 07 — Linux desktop applications and utilities | 10,000 | 3,692 | 6,308 | **shortfall** |
| 11 — UI frameworks, rendering engines, and component toolkits | 10,000 | 3,189 | 6,811 | **shortfall** |
| 12 — Cross-platform desktop applications | 10,000 | 6,682 | 3,318 | **shortfall** |
| 10 — Rust libraries, developer tools, and application ecosystems | 10,000 | 3,681 | 6,319 | **shortfall** |
| 16 — Productivity applications, notes, task management, and organization tools | 10,000 | 11,797 | 0 | met |
| 17 — Creative applications, graphic design, audio, video, and media tools | 10,000 | 4,030 | 5,970 | **shortfall** |
| 18 — System monitoring, hardware utilities, and performance applications | 10,000 | 2,464 | 7,536 | **shortfall** |
| 19 — Networking, privacy, security, and connectivity applications | 10,000 | 4,210 | 5,790 | **shortfall** |
| 20 — Developer tools, IDEs, code editors, and programming applications | 10,000 | 8,153 | 1,847 | **shortfall** |
| 21 — Web applications, progressive web apps, and browser-based software | 10,000 | 5,289 | 4,711 | **shortfall** |
| 22 — Mobile applications and cross-platform mobile software | 10,000 | 3,942 | 6,058 | **shortfall** |
| 23 — AI, machine learning, local AI, and assistant applications | 10,000 | 3,402 | 6,598 | **shortfall** |
| 24 — Self-hosted applications, server management, and infrastructure tools | 10,000 | 2,415 | 7,585 | **shortfall** |
| 25 — Exceptional README examples, documentation projects, and open-source presentation | 10,000 | 194 | 9,806 | **shortfall** |
| **Total unique repositories** | **250,000** | **98,609** | **151,391** | **shortfall** |

- Categories meeting 10,000: **2 / 25**.
- Categories below 10,000: **23 / 25**. The gaps are ecosystem/discovery limits, not estimated or padded counts.
- Deep analyses completed: **1,250** (target 1,250; 50 strongest per category where available).
- Source snapshot and parsing limitations: 255,988 READMEs opened; 98,609 passed relevance/evidence rules. 404s, private/deleted repositories, branch failures, non-text responses, and READMEs with no defensible category were excluded rather than padded into a quota.

## Shortfalls and what remains

The table above is authoritative for every category. **23 of 25 categories are below 10,000**, and no category was filled with unrelated or unopened repositories.

- The largest absolute gaps are Roblox (9,060), overlays (9,571), launchers (9,514), Linux gaming (9,518), and Rust desktop (8,031). These are discovery/access shortfalls, not estimates.
- Category 25 is a **194-record quality-ranked fallback** at structural score >= 75, with promotional and duplicate READMEs rejected. It is not presented as editorial curation or as a completed 10,000-record study.
- The 98,609 counted records come from 255,988 actual READMEs opened. The 157,379 excluded READMEs were not silently promoted into categories.
- Remaining work: additional Stack shards, GitLab/Codeberg/SourceHut discovery, and targeted ecosystem searches. The continuation leads are in `README_RESEARCH_LEADS.jsonl`.

## Machine-readable file

`README_RESEARCH_COVERAGE.json` contains the same counts and per-category statistics.
