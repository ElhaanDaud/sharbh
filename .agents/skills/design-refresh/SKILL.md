---
name: design-refresh
description: >-
  Audits research depth across ./design/, ranks shallow dossiers, refreshes
  live upstream GitHub metadata, discovers emerging tools from
  design/sources.md, scaffolds new dossiers, and runs unified docs/tracker
  sync via ./scripts/design.sh. Use when updating, refreshing, or deepening
  tool dossiers in ./design/.
---

# Design Dossier Refresh Workflow

Use `./scripts/design.sh` (`crates/srx-dossier`, zero external crates) as the single front-door to inspect, refresh, and validate `./design/`.

## Core Commands

1. Check overall research depth and Tier-1 scores:

   ```bash
   ./scripts/design.sh audit
   ./scripts/design.sh audit --tier tier1
   ```

2. List shallowest dossiers to upgrade next:

   ```bash
   ./scripts/design.sh queue --tier tier1 --limit 15
   ./scripts/design.sh queue --below 70 --limit 25
   ```

3. Refresh live upstream metadata (requires network and optional `gh` auth):

   ```bash
   ./scripts/design.sh refresh --tier all --write
   ./scripts/design.sh refresh --slug warp --write
   ```

4. Discover emerging uncataloged tools from `design/sources.md`:

   ```bash
   ./scripts/design.sh discover --limit 30
   ./scripts/design.sh discover --offline
   ```

5. Scaffold a new dossier with the Full Reverse-Engineering Standard:

   ```bash
   ./scripts/design.sh scaffold <slug> --verdict Supersede --github <owner/repo>
   ```

6. Run unified sync and verification across `design/`, `srx-docgen`, and `srx-track`:

   ```bash
   ./scripts/design.sh sync --offline
   ./scripts/design.sh check --min-tier1-score 85
   ```

## Full Reverse-Engineering Standard

Every upgraded dossier in `design/<slug>/README.md` includes:

1. Top metadata block with clickable `https://` source URL and `<!-- srx:research:start -->` ... `<!-- srx:research:end -->`.
2. `## Surface Audit` covering all 8 surfaces (`CLI`, `TUI`, `Desktop GUI`, `IDE`, `Web`, `Mobile`, `Tablet`, `TV`) plus hidden flags, env vars, and wrappers.
3. `## Core Concepts and Technical Mechanisms` with real modules, protocols, data structures, CLI flags, and a GitHub-compatible Mermaid diagram.
4. `## Empirical Metrics and Benchmarks` with measured values or explicit `Unmeasured` disclosures.
5. `## Security Posture, CVEs, and User Pain Points` with sandbox boundary, advisory check, and issue citations.
6. `## Architectural Trade-offs and Limitations` backed by primary sources.
7. `## How Sharbh Surpasses or Uses This` with the three mandatory subsections mapped to Sharbh crates, ADRs, and `FF-*` IDs. Core Sharbh license stays `MIT`.
8. `## Primary Sources` with clickable Markdown links to primary docs, changelogs, advisories, and arXiv papers.
9. `## Cross-References` linking peer dossiers, `../landscape.md`, `../sharbh.md`, and `../INDEX.md`.

## Rules

* Follow ASD-STE100 Issue 9 style in all prose.
* Never use `<!-- srx:sync:start:* -->` inside `design/*/README.md`.
* Never invent commit SHAs, versions, CVEs, flags, or benchmarks. Mark `Unmeasured` or `Undisclosed` where data does not exist.
* Keep Sharbh core license stated as `MIT`, never `MIT OR Apache-2.0`.
