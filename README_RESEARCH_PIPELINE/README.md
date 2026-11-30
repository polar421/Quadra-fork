# README research pipeline

This directory preserves the three scripts used to build the research corpus. They are research tooling, not part of the Quadra application build. The large intermediate files (Powerset metadata, 291k candidate list, 25 Stack parquet shards, and raw checkpoint JSONL) are intentionally not committed.

## Inputs

- **Discovery:** public Powerset Research DuckLake GitHub corpus (`github.repos`, `github.repo_metadata`, `github.repo_categories`, `github.repo_readme_summaries`), queried through its public MCP endpoint. The derived `all_repos.jsonl` and `candidates.jsonl` are local working files.
- **Live README layer:** raw GitHub plus fallback CDN/proxy sources. The fetch used eight README paths and checkpointed JSONL.
- **Stack layer:** `HuggingFaceCode/stack-v3-train`, a public derivative of The Stack v3. Parquet shards 0–24 were downloaded from the Hugging Face parquet endpoint; 525,625 repository rows were scanned and 213,144 real README bodies were opened.

## Commands

```sh
# 1. Live GitHub README fetch (candidate file and output directory are external)
REPOS=/path/to/candidates.jsonl OUT=/tmp/quadra-research/inspections.0.jsonl \
  THREADS=48 SHARD=0 SHARDS=6 SOURCE=githack \
  python README_RESEARCH_PIPELINE/inspect_all.py

# 2. Stack v3 README extraction (after downloading shards 0-24)
QUADRA_STACK_DIR=/path/to/stack-shards \
QUADRA_STACK_OUT=/tmp/quadra-research/inspections.stack.jsonl \
  python README_RESEARCH_PIPELINE/extract_stack.py

# 3. Generate the committed inventory, database, coverage, statistics,
#    deep analyses, leads, design research, and Markdown inventory.
QUADRA_ROOT="$PWD" QUADRA_RESEARCH_DATA=/tmp/quadra-research \
  python README_RESEARCH_PIPELINE/build_research.py
```

## Rules implemented by the scripts

- A live record requires HTTP 200, at least 40 bytes, and a UTF-8 text README.
- A Stack record requires a real README file body of at least 40 bytes.
- Every repository gets exactly one primary category. Secondary topics do not multiply the count.
- Category relevance is checked against the repository metadata and actual README. Unmatched or thin records are rejected.
- **Category 25 is a disclosed quality-ranked fallback at structural score ≥ 75, with promotional READMEs and duplicate README signatures rejected.** It is not presented as editorial curation. This is why category 25 reports 194 rather than the earlier padded 35,904 or the lower-bar 1,232.
- Deep analysis selects at most the 50 highest-quality relevant examples per category. The public README was validated separately; see `README_VALIDATION.md`.

## Actual outcome

- 255,988 READMEs opened and parsed.
- 98,609 passed the category/evidence rules and are counted.
- 2/25 categories reached 10,000 (desktop customization and productivity); 23 are documented shortfalls.
- 1,250 deep-analysis sections.
- The gap to the requested 250,000 counted inventory is 151,391. It is not represented as complete.

## Limitations

The live fetch was stopped when raw GitHub returned HTTP 429 and CDN/proxy throughput collapsed. The Stack layer is a public snapshot, not a live query, and covers only 25 of 8,192 parquet shards. Neither layer is a complete GitHub census. The scripts preserve the method and quality gates; exact counts require the same candidate file and shards, which are external inputs.
