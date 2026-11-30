# README validation

Validation date: 2026-11-30 UTC. Scope: the root `README.md`, its six local images, its branch and external links, its commands, its GitHub Markdown rendering, and desktop/narrow rendering. Research-file validation is reported separately in `README_RESEARCH_COVERAGE.md` and `README_RESEARCH_STATISTICS.md`.

## Result summary

| Check | Result |
|---|---|
| Markdown lint (GitHub-compatible rules; line length, inline HTML, emphasis headings, and logo-first first line intentionally allowed) | **Pass, 0 issues** |
| `cmark` parse | **Pass, exit 0** |
| GitHub Markdown API (`POST /markdown`, GFM) | **HTTP 200**, 23,052-byte HTML |
| Rendered tables | **2** |
| Rendered images | **11** (6 local images, 5 badges) |
| GitHub alert block | **1** rendered alert block (3 matching alert classes) |
| Script tags in rendered output | **0** |
| Local image files | **6/6 present**, all with non-empty alt text |
| Branch/blob links checked against the fork's `iced-ui` remote tree | **13/13 present** |
| External non-fork links | **9/9 HTTP 200** |
| Fork links from an unauthenticated browser | **HTTP 404** because the fork is private; every referenced Git ref/path was verified on the SSH remote instead |
| Broken links | **0** |
| Desktop layout (1,280 px) | No horizontal overflow: document 1,265 px, primary images 1,012 px (overlay crop 760 px), tables 788/1,012 px |
| Narrow layout (390 px) | No horizontal overflow: document 375 px, images 347 px, tables 347 px; contents collapsed by default |
| `cargo fmt --all -- --check` | **Pass** |
| `cargo test -p quadra-overlay --quiet` | **Pass, 46 tests** |
| `cargo check --locked` | **Pass** |
| `cargo clippy --all-targets --locked -- -D warnings` | **Fail, exit 101** on three pre-existing lints in the working tree (not introduced by the README change) |
| `cargo build --release --locked` | Not run; `cargo check --locked` was used for compile validation |
| AppImage build | Not executed; the script downloads packaging tools. File and output path verified. |
| Upstream installer | URL checked HTTP 200 and script content inspected; **not executed** |

## Links and images

The README uses relative paths for its own images, so they render in the repository without a CDN. The only absolute image URLs are the five static shields.io badges.

| Image | Dimensions | Bytes | Role |
|---|---:|---:|---|
| `docs/readme/quadra-icon.png` | 512×512 | 106,170 | Header app icon |
| `docs/readme/home.png` | 1275×975 | 95,504 | Home screenshot |
| `docs/readme/settings.png` | 1275×975 | 151,577 | Settings screenshot |
| `docs/readme/servers.jpg` | 485×330 | 42,600 | Panel-focused Servers crop in preview mode; links to the full capture |
| `docs/readme/overlay-preview.jpg` | 1400×534 | 118,590 | Full overlay capture, explicitly labelled preview data and shown in a collapsible block |
| `docs/readme/themes.jpg` | 1400×893 | 232,086 | Eight-palette preview comparison |

The overlay images are real `--preview` captures, not mockups and not live-match claims. The Servers crop is the visible mobile-first proof; the full five-panel layout is collapsible. The captions say so, and the visible “Preview data - RoValra layout” label remains in the source capture. The other images contain no account names, cookies, tokens, or private server access codes.

`README.md` links to `overlay/README.md`, `overlay/THIRD_PARTY_NOTICES.md`, `LICENSE`, `CONTRIBUTING.md`, `AI_USAGE_POLICY.md`, `AGENTS.md`, the Flatpak manifest, and the CI workflow. All were checked against `refs/remotes/fork/iced-ui`, not merely assumed from a filename.

The fork is private. Anonymous `github.com/polar421/Quadra-fork/...` requests return 404 even for valid paths. The local SSH remote proves `iced-ui` at `1da369b` and confirms the `main` ref; an authorized GitHub viewer will see the linked paths. This is an access limitation of the validation environment, not a broken README link.

## Commands and claims

- **Buildable branch:** `git ls-remote fork refs/heads/iced-ui` returns `1da369b`; the remote tree contains `Cargo.toml`, `src/`, `overlay/`, `build/`, and the license.
- **Workspace snapshot:** `git ls-tree 473de41` on `main` records `quadra`, `rosemary-fork`, and `src` as gitlinks. The opening note therefore says `main` is not a buildable source tree.
- **Build prerequisites:** the workspace uses Rust edition 2024 and iced 0.14.0; CI uses `dtolnay/rust-toolchain@stable`. The README says “current stable Rust toolchain” and does not claim a fixed compiler version.
- **Installer separation:** `https://quadrahq.org/install.sh` returns HTTP 200 and its wrapper fetches the upstream `QuadraHQ/quadra-rewrite` installer. The README explicitly says it installs upstream Quadra, not this fork. The installer was not executed.
- **Clone command:** `git clone --branch iced-ui https://github.com/polar421/Quadra-fork.git` targets the verified branch. It was not executed because the repository is private and the validation environment already has the source.
- **AppImage command:** `./build/appimage/build.sh` exists on the remote branch; it builds the app and `quadra-overlay` and writes `build/appimage/Quadra-x86_64.AppImage`. The build was not executed because it downloads external packaging tools.
- **Overlay commands:** `cargo run -p quadra-overlay` and the `--preview` variant are the commands documented by the branch. The overlay test suite passes.
- **KWin setup:** the Settings panel's **Install shortcut** action, the `~/.local/share/kwin/scripts/quadra-overlay/` destination, the `Ctrl+Alt+L` default, the keep-above/maximize behavior, and the DBus `Toggle` call are all taken from the remote `overlay/README.md`. The README does **not** claim independent per-display placement.
- **Live-data limits:** confirmed-join requirement, private-server access-code handling, browser-panel fallback, blur fallback, fullscreen scanout limit, and online-friend intermittency are from the remote overlay documentation.

## Rendering review

The README was rendered through GitHub's Markdown API and inspected in a local page at 1,280 px and 390 px. At 1,280 px the document is 1,265 px wide, so there is no horizontal scrollbar. At 390 px the document is 375 px wide; the Servers crop is 347×236 rather than the 347×132 five-panel thumbnail, so the panel labels are larger and the image links to the full capture. Both tables fit at 347 px with internal scrolling enabled, the full-overlay block is collapsed, and the contents block is collapsed by default. The five badges wrap naturally rather than forcing the page wider.

This is a browser rendering of GitHub's Markdown output with repository-relative image paths, not a screenshot of the private GitHub page or the GitHub mobile app. That distinction is deliberate: the live GitHub page requires authentication.

## Known limitations

- **Clippy is red in the working tree.** `cargo clippy --all-targets --locked -- -D warnings` exits 101 on `too_many_arguments` and `field_reassign_with_default` in pre-existing code. The README documents the project CI command but does not claim the current working tree passes it. Fixing those lints was outside the README redesign and would have changed unrelated code.
- **The app and overlay were not launched for this validation.** Screenshots are genuine existing captures; their dimensions and content were checked, but this run did not reproduce the UI.
- **The upstream installer and AppImage build were not executed.** Network access, private-repository authentication, and packaging-tool installation are external steps.
- **Anonymous links to the private fork return 404.** All referenced refs and paths were verified through the authenticated Git remote.
- **GitHub's API renderer is an approximation** of the live page's CSS and responsive behavior. The desktop/narrow review used a GitHub-like local wrapper, not the signed-in GitHub page.
- **Research quotas remain uneven.** Actual per-category counts and shortfalls are in `README_RESEARCH_COVERAGE.md`; they are not repeated or disguised here.

## Research-data cross-check

The research output is generated from parsed README content, not from search listings. The final cross-check found:

- **255,988** actual READMEs opened and parsed (42,844 live GitHub fetches plus 213,144 Stack v3 snapshot files).
- **98,609** READMEs passed the category/evidence rules and form the counted inventory.
- **98,609 CSV rows**, **98,609 unique repository URLs**, and **98,609 database records** with matching unique repository identities.
- **0** missing README URLs, **0** missing primary categories, **0** invalid category codes, and **0** category-total mismatches against the coverage JSON.
- **25** category sections and **98,609** repository bullets in the human-readable inventory.
- **1,250** deep-analysis sections (50 per category).
- **2/25** categories reached 10,000; **23/25** are explicit shortfalls. Category 25 is restricted to **194** quality-gated examples (score >= 75, promotional/duplicate READMEs rejected) and is disclosed as a quality-ranked fallback, not editorial curation. The total counted inventory is 98,609 against the 250,000 requirement, a 151,391 gap. The 255,988 opened READMEs are not presented as 255,988 quota-qualified repositories.

The authoritative quota table and machine-readable counts are `README_RESEARCH_COVERAGE.md` and `README_RESEARCH_COVERAGE.json`. The open continuation leads are in `README_RESEARCH_LEADS.jsonl`.
