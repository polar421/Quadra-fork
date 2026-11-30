# README research statistics

## Method and denominators

- **134,319** selected READMEs were actually inspected and parsed. Every percentage below uses that inspected set as its denominator; no search-result totals are used.
- Opened README content: **255,988** (42,844 live GitHub fetches plus 213,144 Stack v3 snapshot READMEs). 134,319 passed the category/evidence rules and form the counted set; 121,669 did not and were not forced into a quota.
- Candidate discovery: 488,746 public active repositories from the Powerset GitHub corpus; 291,462 candidates were selected. 42,024 live GitHub READMEs and 92,295 Stack v3 snapshot READMEs passed the content checks and category rules.
- Parsing: raw README content, up to 500 KB, with Markdown headings, images, badges, tables, code fences, links, and section-name matching. Live records required HTTP 200 and at least 40 bytes; Stack v3 records required a real README file body of at least 40 bytes in the public snapshot.
- Structural detection is a heuristic over the actual file; it does not prove visual quality. Deep analyses add the qualitative layer.
- Percentages are rounded to one decimal. Medians are computed over the selected set unless a category is named.

## All categories combined

| Signal | Numerator | Denominator | Result |
|---|---:|---:|---:|
| README has at least one screenshot | 23,774 | 134,319 | 17.7% |
| README has a logo/banner | 27,938 | 134,319 | 20.8% |
| README has at least one badge | 30,759 | 134,319 | 22.9% |
| README has a table of contents | 7,791 | 134,319 | 5.8% |
| README has an install section | 51,310 | 134,319 | 38.2% |
| README has a usage section | 41,639 | 134,319 | 31.0% |
| README has a features section | 26,192 | 134,319 | 19.5% |
| README has a license section or license mention | 37,744 | 134,319 | 28.1% |
| README has troubleshooting/FAQ | 14,103 | 134,319 | 10.5% |
| README has contributing guidance | 15,850 | 134,319 | 11.8% |
| README links to technical documentation | 20,148 | 134,319 | 15.0% |
| Median README length | — | 134,319 | 257 words |
| Mean README length | — | 134,319 | 659 words |

## Per-category findings

| Cat | Inspected | Screenshot | Logo | Badges | TOC | Install | Usage | Features | License | Troubleshooting | Median words |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 940 | 48.5% | 37.0% | 41.1% | 24.8% | 40.1% | 27.3% | 53.2% | 61.8% | 49.1% | 1,296 |
| 06 | 429 | 43.6% | 47.1% | 43.8% | 7.2% | 64.1% | 41.0% | 51.5% | 57.8% | 35.7% | 1,132 |
| 08 | 2,643 | 37.1% | 37.7% | 34.9% | 5.3% | 62.1% | 36.6% | 30.0% | 46.4% | 21.6% | 670 |
| 03 | 486 | 43.4% | 53.3% | 53.7% | 9.3% | 60.9% | 32.7% | 45.1% | 57.4% | 35.0% | 835 |
| 04 | 3,908 | 23.7% | 33.2% | 37.9% | 7.0% | 50.5% | 43.5% | 27.6% | 53.4% | 24.3% | 862 |
| 05 | 4,250 | 18.0% | 37.1% | 40.6% | 5.4% | 43.9% | 25.1% | 29.6% | 38.3% | 23.8% | 489 |
| 09 | 1,969 | 57.8% | 65.4% | 64.1% | 5.8% | 67.2% | 44.6% | 47.0% | 80.9% | 27.5% | 1,150 |
| 14 | 2,539 | 25.9% | 36.9% | 35.9% | 6.5% | 46.0% | 34.7% | 21.8% | 47.4% | 15.6% | 502 |
| 15 | 14,511 | 26.3% | 29.7% | 26.6% | 5.1% | 35.0% | 25.1% | 18.1% | 23.3% | 9.0% | 305 |
| 13 | 3,312 | 27.3% | 41.1% | 45.5% | 7.3% | 58.2% | 45.4% | 25.4% | 54.2% | 16.2% | 586 |
| 02 | 482 | 27.8% | 36.9% | 37.1% | 9.1% | 60.0% | 36.5% | 31.3% | 54.8% | 32.6% | 958 |
| 07 | 3,692 | 37.6% | 36.8% | 44.8% | 6.6% | 54.2% | 34.6% | 30.5% | 47.3% | 22.4% | 561 |
| 11 | 3,189 | 23.1% | 34.5% | 45.8% | 7.4% | 46.4% | 40.9% | 26.7% | 51.1% | 19.8% | 685 |
| 12 | 6,682 | 40.1% | 46.4% | 49.4% | 7.0% | 54.5% | 35.6% | 34.8% | 55.8% | 24.6% | 702 |
| 10 | 3,681 | 15.7% | 32.7% | 46.0% | 6.0% | 46.8% | 45.7% | 26.7% | 50.6% | 18.7% | 619 |
| 16 | 11,797 | 6.7% | 8.8% | 9.1% | 5.1% | 26.2% | 25.1% | 13.9% | 16.0% | 4.6% | 218 |
| 17 | 4,030 | 6.6% | 7.2% | 5.8% | 2.5% | 16.7% | 17.4% | 10.0% | 10.1% | 2.7% | 72 |
| 18 | 2,464 | 3.9% | 6.9% | 10.6% | 3.0% | 18.6% | 19.5% | 9.7% | 14.9% | 4.6% | 133 |
| 19 | 4,210 | 2.7% | 6.4% | 8.2% | 2.9% | 18.4% | 20.2% | 9.0% | 11.1% | 2.8% | 78 |
| 20 | 8,153 | 3.4% | 4.3% | 7.0% | 2.3% | 17.1% | 17.7% | 7.8% | 10.1% | 2.2% | 72 |
| 21 | 5,289 | 6.1% | 5.9% | 6.3% | 4.2% | 17.8% | 13.3% | 9.8% | 9.6% | 2.2% | 58 |
| 22 | 3,942 | 4.7% | 4.9% | 5.4% | 1.1% | 9.9% | 7.7% | 3.3% | 6.7% | 1.9% | 32 |
| 23 | 3,402 | 2.1% | 3.0% | 7.4% | 1.4% | 10.2% | 11.8% | 3.8% | 6.6% | 1.1% | 43 |
| 24 | 2,415 | 2.5% | 6.7% | 12.8% | 2.4% | 13.5% | 14.4% | 3.0% | 10.4% | 3.4% | 35 |
| 25 | 35,904 | 16.9% | 15.5% | 17.6% | 8.2% | 49.6% | 42.8% | 21.3% | 26.0% | 7.5% | 270 |

## What the numbers support

- Installation is the most consistently structured section in the sample; a README that omits it forces readers to infer a path from source files.
- Screenshots are common but not universal. The strongest references pair a screenshot with a caption that says what the product is and what state the image shows.
- Badges are not a quality signal by themselves. The useful pattern is a small, relevant set near the project identity, not a wall of build and download badges.
- License presentation is much less common than installation guidance. Quadra should make GPL-3.0-only and third-party attribution easy to find rather than assuming readers will open the license file.
- Troubleshooting and contributing sections are sparse across the sample. Including both, with concrete limits, is a differentiator rather than a requirement for every project.

## Sampling limitations

- The candidate corpus is not all of GitHub and is not a random sample of it. It is a public active-repository corpus plus metadata/topic filters, so niche ecosystems are underrepresented relative to a complete GitHub census.
- GitHub search caps (roughly 1,000 results per query), unauthenticated API limits, deleted/private repositories, and missing READMEs constrain what can be counted. These limits are documented in `README_RESEARCH_SEARCH_LOG.md`.
- The parser counts structure, not design taste. A README can score well structurally while being unattractive, or score low while serving a tiny project well. Deep analyses focus on filtered strong examples.
- No claim is made that these percentages describe all GitHub repositories. They describe the inspected set only.
