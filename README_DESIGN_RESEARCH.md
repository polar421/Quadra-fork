# README design research

## What was studied

134,319 actual READMEs across 25 categories, with 1,250 deep analyses (up to 50 per category). The study looked at opening presentation, branding, badges, screenshots, feature organization, installation, technical explanation, navigation, contribution guidance, licensing, and mobile-readable structure.

## Strongest recurring patterns

### 1. One-screen positioning

The strongest READMEs answer three questions before the first long paragraph: what is this, who is it for, and what do I do next? A logo, a plain-language sentence, a small set of relevant badges, and one screenshot do more work than a large badge wall. Quadra adopts this with a centered icon, a two-line value proposition, five static badges, and a real Home screenshot before the detailed material.

### 2. Screenshot captions that tell the truth

17.7% of inspected READMEs had at least one screenshot. The best examples caption the state shown. Quadra has both live-data and preview-data paths, so the README explicitly labels the overlay capture as `--preview` sample data rather than implying a live match was captured.

### 3. Installation first, then depth

38.2% of inspected READMEs had an install section. Strong projects give the shortest working path, then separate source builds, distribution packaging, and platform requirements. Quadra separates the upstream installer from the fork build and makes the buildable branch explicit.

### 4. Feature groups with status language

19.5% had a feature section. The most useful ones distinguish implemented, experimental, and not-provided behaviour. Quadra keeps live-data prerequisites, compositor-dependent behaviour, preview mode, and unsupported platforms in a dedicated status section instead of presenting everything as equally finished.

### 5. Repository maps for non-standard layouts

A fork with two branches and a workspace snapshot needs a map. Quadra explains `iced-ui` as the buildable source and `main` as the imported workspace with gitlinks, both in the opening note and in a small repository-model table. This removes the most likely first-run mistake.

### 6. Limitations are part of trust

Only 10.5% of inspected READMEs had a troubleshooting or FAQ section. The strongest examples state known limits near the claims they qualify. Quadra keeps the KWin requirement, Wayland placement, blur fallback, browser-panel fallback, and live-data preconditions visible.

### 7. License and attribution are navigable

28.1% had a license section or explicit license mention. Quadra makes GPL-3.0-only, the third-party notices, and the Roblox/Fishstrap non-affiliation statements easy to reach from the README.

## What Quadra deliberately does not copy

- Large animated banners or GIFs that obscure the product and cost mobile bandwidth.
- Badge walls, download counters, or star badges that imply adoption the fork has not measured.
- Fake screenshots, invented release links, or a live-data claim based on a preview capture.
- A giant table of every feature. Quadra uses grouped bullets and a focused status table instead.
- A generic "contributing" section that ignores the project AI policy and human-authored commit rule.

## Reference examples

The inventory lists the strongest examples per category. The most transferable references for this README were projects with a real product screenshot, a short scope statement, a copy-paste install path, and an honest limitations section. Their techniques were adapted, not copied: Quadra uses its own app icon, its own screenshots, its own branch model, and its own GPL-3.0-only attribution.
