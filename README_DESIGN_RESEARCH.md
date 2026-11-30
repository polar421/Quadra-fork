# README design research

## What was studied

98,609 actual READMEs across 25 categories, with 1,250 deep analyses (up to 50 per category). The study looked at opening presentation, branding, badges, screenshots, feature organization, installation, technical explanation, navigation, contribution guidance, licensing, and mobile-readable structure.

## Strongest recurring patterns

### 1. One-screen positioning

The strongest READMEs answer three questions before the first long paragraph: what is this, who is it for, and what do I do next? A logo, a plain-language sentence, a small set of relevant badges, and one screenshot do more work than a large badge wall. Quadra adopts this with a centered icon, a two-line value proposition, five static badges, and a real Home screenshot before the detailed material.

### 2. Screenshot captions that tell the truth

18.2% of inspected READMEs had at least one screenshot. The best examples caption the state shown. Quadra has both live-data and preview-data paths, so the README explicitly labels the overlay capture as `--preview` sample data rather than implying a live match was captured.

### 3. Installation first, then depth

34.1% of inspected READMEs had an install section. Strong projects give the shortest working path, then separate source builds, distribution packaging, and platform requirements. Quadra separates the upstream installer from the fork build and makes the buildable branch explicit.

### 4. Feature groups with status language

19.0% had a feature section. The most useful ones distinguish implemented, experimental, and not-provided behaviour. Quadra keeps live-data prerequisites, compositor-dependent behaviour, preview mode, and unsupported platforms in a dedicated status section instead of presenting everything as equally finished.

### 5. Repository maps for non-standard layouts

A fork with two branches and a workspace snapshot needs a map. Quadra explains `iced-ui` as the buildable source and `main` as the imported workspace with gitlinks, both in the opening note and in a small repository-model table. This removes the most likely first-run mistake.

### 6. Limitations are part of trust

Only 11.7% of inspected READMEs had a troubleshooting or FAQ section. The strongest examples state known limits near the claims they qualify. Quadra keeps the KWin requirement, Wayland placement, blur fallback, browser-panel fallback, and live-data preconditions visible.

### 7. License and attribution are navigable

29.0% had a license section or explicit license mention. Quadra makes GPL-3.0-only, the third-party notices, and the Roblox/Fishstrap non-affiliation statements easy to reach from the README.

## What Quadra deliberately does not copy

- Large animated banners or GIFs that obscure the product and cost mobile bandwidth.
- Badge walls, download counters, or star badges that imply adoption the fork has not measured.
- Fake screenshots, invented release links, or a live-data claim based on a preview capture.
- A giant table of every feature. Quadra uses grouped bullets and a focused status table instead.
- A generic "contributing" section that ignores the project AI policy and human-authored commit rule.

## Selected reference examples

These were selected from the deep set for structural evidence, not stars alone. Counts are from the inventory records.

- **`4anti/Roblox-Fastflag-Manager`** (Roblox; quality 93; 3 screenshots, 3 badges, TOC). Transferable: a contents block, screenshot alt text, and a visible installation path. Avoid: its opening leads with version/badge material rather than the product.
- **`Norixor/NoriShell`** (Rust desktop; quality 100; 9 screenshots, 5 badges, TOC). Transferable: grouped navigation and screenshot-backed proof. Avoid: nine images is more gallery than a first screen needs.
- **`devmobasa/wayscriber`** (KDE/Wayland; quality 99; 6 screenshots, 2 badges). Transferable: a restrained badge count and a screenshot-led explanation of a compositor-specific tool. This is the closest match to Quadra's platform-specific trust problem.
- **`ycm-core/YouCompleteMe`** (developer tools; quality 82; 5 screenshots, 2 badges, TOC). Transferable: installation separated from configuration and a long-lived troubleshooting path. Avoid: its density assumes an expert audience.
- **`localsend/localsend`** (cross-platform; quality 70; 3 screenshots, 1 badge, TOC). Transferable: one clear product claim, one compact badge line, and a short path to downloads. This is the best model for the first screen.
- **`ButterscotchRunner/Butterscotch`** (productivity; quality 89; 63 screenshots). Counterexample: the gallery overwhelms the page. Quadra deliberately uses six local images, not a screenshot dump.
- **`Z4nzu/hackingtool`** (README examples; quality 97; 23 badges). Counterexample: the badge wall earns structural points but is not a presentation model. Quadra uses five badges.
- **`arpanghosh8453/open-dronelog`** (overlays; quality 98; 11 screenshots, 9 badges). Counterexample: strong evidence, excessive density. Quadra keeps one readable panel crop and collapses the full layout.

Their techniques were adapted, not copied: Quadra uses its own app icon, its own captures, its own branch model, and its own GPL-3.0-only attribution.
