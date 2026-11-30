# README research search log

## Scope and rule

This log records the discovery and inspection work behind the Quadra README redesign. Counts in the inventory are **actual README content inspections**, not search-result totals. A repository is counted only if its real README content was opened and parsed: either a live raw README returned HTTP 200, decoded as text, and contained at least 40 bytes, or a real README file body of at least 40 bytes was read from the public Stack v3 snapshot. Repository descriptions, stars, topics, search snippets, and README summaries were used for discovery and categorization; they were **not** counted as inspections.

The final machine-readable counts are in `README_RESEARCH_COVERAGE.json`. The row-level evidence is in `README_RESEARCH_INVENTORY.csv` and `README_RESEARCH_DATABASE.jsonl`.

## Discovery platforms and exact work

| Platform or source | What was queried | Actual result / use | Access limit or exclusion |
|---|---|---|---|
| Powerset Research public DuckLake (MCP, `https://research-mcp.powerset.dev/mcp/`) | `github.repos`, `github.repo_metadata`, `github.repo_categories`, `github.repo_readme_summaries` SQL | 488,746 repository rows; 488,746 unique repository identities; 813,418 README summaries; 25 supplied category labels | Public read-only snapshot; no raw README text; repository coverage is not all of GitHub |
| GitHub raw content (`raw.githubusercontent.com`, `gh-proxy.com`, jsDelivr, raw.githack.com) | Up to eight README paths per repository: `README.md`, `readme.md`, `README.rst`, `README`, `README.txt`, `README.markdown`, `Readme.md`, `docs/README.md` | 291,462 candidates were selected; 42,844 live README records were opened and deduplicated, and 39,316 passed the category/evidence rules. Each live record has the actual README URL and fetch source. | 404, private, deleted, empty, binary, or HTML responses were excluded. Files were read up to 500 KB. Raw GitHub returned HTTP 429 under bulk load; CDN/proxy throughput collapsed; the live fetch was stopped and the shortfall documented rather than padded. |
| Hugging Face `HuggingFaceCode/stack-v3-train` (public Stack v3 derivative) | Parquet shards `0`–`24`; rows are repositories with file arrays including real README bodies | 525,625 repository rows scanned; 213,144 actual README files opened and parsed; 59,293 passed the category/evidence rules. Snapshot README content is labelled as `stack-v3` in the inventory and database. | This is a public code snapshot, not a live GitHub fetch. It supplied current-at-snapshot README text, not stats/search snippets. The full 172,801,182-row / 11.7 TB corpus was not downloaded; 25 shards were used and the sampling frame is documented. |
| GitHub HTML topic pages | `/topics/roblox`, pages 1, 2, 3, 10, 20, 30, 50; page 80+ returned 404 | Confirmed a broad Roblox topic exists and that GitHub topic pagination is capped; 20 cards per page | Not used to pad inventory. A topic card was not counted until its actual README was fetched. Topic pages do not expose the full 6.4k-topic population through pagination. |
| GitHub HTML repository search | `https://github.com/search?q=roblox&type=repositories&p=1` | HTTP 200, first result page available | GitHub repository search is capped near 1,000 results per query; not a census and not used as inspection evidence |
| GitHub REST (unauthenticated) | repository metadata and search quota checks | 60 core requests/hour and 10 search requests/hour observed; search cap around 1,000 results per query | No `gh` CLI and no GitHub token available. Bulk search through this path was not viable. |
| GitHub integration tools (connected account) | repository search, repository README, and file tools were checked | Available for targeted verification | Search result caps and tool-call overhead made them unsuitable as a 250k-row bulk discovery path; no unverified tool result was counted as a README inspection |
| Hugging Face `ibragim-bad/github-repos-metadata-40M` | 40,058,194 rows, description/language/created/license metadata; SQL counts for niche supply | Counted 3,542 descriptions containing `roblox`, 2,003 Linux-gaming-like descriptions, 10,410 overlay/HUD descriptions, 6,187 KDE/Wayland descriptions, 3,371 Rust desktop descriptions, 41,947 icon/font descriptions, 23,276 design-system descriptions, 20,957 desktop-customization descriptions, 257,145 mod/plugin descriptions, and 12,008 Linux-desktop descriptions | Metadata only, no README text and sparse descriptions. Used to test whether a category had more discoverable supply; it did not add a repository to the inspection count. Downloaded six Parquet shards to `/tmp`, outside the committed repository. |
| Hugging Face `Mieaz/github-repos-metadata-ge3` | metadata card and parquet layout for 5,289,726 repositories with at least 3 stars | Inspected as a possible broader discovery source | Not downloaded for the final run; descriptions/topics alone would not satisfy the actual README requirement |
| Hugging Face `HuggingFaceCode/stack-v3-full` | dataset card, metadata/contents layout, access requirements | 224M repositories, 110+ TB; README files are present only as content blobs joined through metadata | Far too large to scan for this task; public bucket access documentation was reviewed, not used as an inspection source |
| Sourcegraph public API | `repo:has.topic(roblox)` and README-oriented searches | 49 indexed repositories for the Roblox topic query | Sourcegraph's public index is incomplete for this ecosystem; pagination is limited. Not counted as inspection evidence. |
| `geopti/github-repos-8star-readmes` | README dataset access | Raw/dataset server returned HTTP 401 | Gated; excluded |
| `h1alexbel/github-readmes` | CSV README dataset | 998 rows, 903 non-empty | Too small and not category-complete; not used to pad the inventory |
| CyberNative cybersecurity README dataset | downloaded ZIP | 2,058 READMEs, text only | Narrow cybersecurity source and no repository-level coverage for the 25 categories; not used for the counted sample |
| Web search | public dataset discovery: GitHub README corpora, Hugging Face metadata, parquet access | Located the Powerset and Hugging Face sources above | Search excerpts are discovery evidence only, never README inspections |
| GitHub repository metadata | `QuadraHQ/Quadra` and the local remotes | Upstream default branch `main`; GPL-3.0; described as a macOS Roblox-on-Linux bootstrapper; 68 stars and 11 forks at the time checked | The personal fork's API is not available unauthenticated; local Git state and the `fork` SSH remote were used for the fork facts |

## Representative SQL and search queries

These are the actual shapes of the discovery queries used. They return metadata and summaries, not README content.

```sql
SELECT count(*) FROM github.repos;
SELECT count(*) FROM github.repo_categories;
SELECT count(*) FROM github.repo_readme_summaries;
SELECT top_category, count(*) AS n
FROM github.repo_categories
GROUP BY 1 ORDER BY n DESC;
SELECT count(*) FROM github.repo_readme_summaries
WHERE lower(summary) LIKE '%roblox%';
SELECT count(*) FROM github.repo_readme_summaries
WHERE lower(summary) LIKE '%steam deck%';
SELECT count(*) FROM github.repo_readme_summaries
WHERE lower(summary) LIKE '%design system%';
```

Niche-supply checks against the 40M metadata set included:

```sql
SELECT count(*) FROM read_parquet('.../full-*.parquet')
WHERE lower(description) LIKE '%roblox%';

SELECT count(*) FROM read_parquet('.../full-*.parquet')
WHERE lower(description) LIKE '%linux%'
  AND (lower(description) LIKE '%gam%' OR lower(description) LIKE '%steam%'
       OR lower(description) LIKE '%proton%');

SELECT count(*) FROM read_parquet('.../full-*.parquet')
WHERE lower(description) LIKE '%kde%' OR lower(description) LIKE '%plasma%'
   OR lower(description) LIKE '%wayland%' OR lower(description) LIKE '%kwin%'
   OR lower(description) LIKE '%compositor%';
```

## README inspection method

1. Build a unique candidate set from repository metadata with topic, description, language, and category rules.
2. For the live layer, request the default branch and `HEAD` fallback for the eight README paths above.
3. Accept only a 200 response with at least 40 bytes of text; reject HTML error pages and the literal `404: Not Found`.
4. For the supplement layer, read real README file bodies from 25 public Stack v3 parquet shards; require at least 40 bytes and a README path.
5. Parse the actual content for headings, opening paragraph, images, badges, screenshots, code fences, tables, links, install commands, section names, license mention, and structural signals.
6. Assign one primary category per repository. Secondary topics may be recorded, but a repository cannot count in two categories. A README that did not pass a product-category rule was excluded, except for the documented category-25 quality fallback below; it was never forced into a product category.
7. Count only records with a verified unique repository identity and parsed README content.

The live fetch used a bounded thread pool and checkpointed JSONL output. Failed requests were not silently converted into successful inspections. A retry was limited to transient HTTP statuses; 404/private/deleted responses were excluded. The Stack supplement records snapshot provenance explicitly.

## Actual exclusions and limits

- **No complete GitHub census.** The public Powerset active-repository snapshot is the main discovery frame, not all public repositories. Niche ecosystems are therefore underrepresented.
- **The Stack supplement is a snapshot sample.** It is not a live GitHub query and it covers only 25 of 8,192 shards. Its 213,144 opened READMEs are real content, but its repository sample is not a census. In total, 157,379 opened READMEs (153,851 Stack plus 3,528 live) did not pass a defensible category/evidence rule and were not forced into a product-category quota.
- **No authenticated bulk search.** Unauthenticated GitHub REST search is capped and rate-limited; GitHub HTML search is also capped. The 1,000-result ceiling prevents exhaustive topic discovery through one query.
- **Topic pagination ceiling.** `/topics/roblox?page=80` returned HTTP 404 after page 50 worked. Topic pages are a cross-check, not a complete enumeration.
- **Missing READMEs.** Many repositories have no README at a supported path, a private/deleted repository, a non-text README, or a README smaller than 40 bytes. These were excluded rather than counted.
- **Category ambiguity.** Repositories that touch several categories were assigned one primary category by a documented rule order. A Rust game overlay can be relevant to Rust, gaming, Linux, and overlays, but it counts once. Secondary tags preserve the relationship.
- **No fabricated counts.** The coverage file reports actual inspected counts and remaining gaps. A category below 10,000 is marked **shortfall** and is not described as complete.
- **No claim that the sample represents all GitHub.** Statistics describe the selected inspected set only, with denominators stated in `README_RESEARCH_STATISTICS.md`.
- **Screenshots are product evidence, not live-session proof.** The overlay capture is from `--preview`; its caption says so. The README does not present preview data as a live match.

## Continuation pipeline

The three scripts that fetched, extracted, and generated this corpus are committed in [`README_RESEARCH_PIPELINE/`](README_RESEARCH_PIPELINE/README.md). They document the quality gates and the exact commands; the large external inputs (Powerset candidate export and Stack shards) are not committed.

## Checkpoint / continuation notes

- Discovery corpus: 488,746 unique public repository rows; 291,462 candidates selected for README fetching.
- Actual READMEs opened and parsed: **255,988** (42,844 live, 213,144 Stack v3 snapshot).
- Counted inventory after category/evidence rules: **98,609** distinct repositories; **2 of 25** categories meet their independent 10,000 quota. The exact shortfalls are in `README_RESEARCH_COVERAGE.json` (`totals.selected_total`, `totals.categories_met`, per-category counts).
- This is not a completed 250,000 counted inventory. The remaining gap is **151,391** repositories; it is recorded, not padded. The 255,988 opened READMEs are the evidence base; they are not a claim that every opened repository belongs in one of the 25 quotas. The reconciliation is 39,316 live + 59,293 Stack = 98,609. Earlier 134,319 included a lower-bar fallback; stricter thresholds and duplicate/promotional-README rejection removed 35,710 rows, including 1,038 category-25 rows.
- Category 25 is deliberately restricted to quality >= 75 plus promo/duplicate rejection and 194 repositories. It remains a **quality-ranked fallback for repositories that do not fit a product category**, disclosed as such, not presented as editorial curation. The earlier low-bar fallback was padding and was tightened. Category 25 is therefore a shortfall, not a met quota.
- Short categories and next discovery actions: see `README_RESEARCH_COVERAGE.md` and `README_RESEARCH_LEADS.jsonl`.
- The raw 40M metadata shards, the 291k candidate file, and the inspection checkpoints live under `/tmp/quadra-research` and are intentionally not committed. The committed deliverables contain the selected inventory and the reproducible method, not a copy of unrelated README text.
