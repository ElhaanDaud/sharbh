---
name: design-refresh
description: >-
  Audits research depth across ./dossiers/, ranks shallow dossiers, refreshes
  live upstream GitHub metadata, discovers emerging tools from
  dossiers/sources.md, scaffolds new dossiers, and runs unified docs/tracker
  sync via cargo xtask design. Use when updating, refreshing, or deepening
  tool dossiers in ./dossiers/.
---

# Design Dossier Refresh Workflow

Use `cargo xtask design` (alias `cargo xtask dossiers`, `crates/srx-dossier`, zero external crates) as the single front-door to inspect, refresh, and validate `./dossiers/`.

## Core Commands

1. Check overall research depth and Tier-1 scores:

   ```bash
   cargo xtask design audit
   cargo xtask design audit --tier tier1
   ```

2. List shallowest dossiers or dossiers missing build-grade or strategic-grade depth:

   ```bash
   cargo xtask design queue --tier tier1 --limit 15
   cargo xtask design queue --missing-product-depth --tier tier1 --limit 25
   cargo xtask design queue --missing-frameworks --tier tier1 --limit 35
   cargo xtask design queue --below 70 --limit 25
   ```

3. Refresh live upstream metadata (requires network and optional `gh` auth):

   ```bash
   cargo xtask design refresh --tier all --write
   cargo xtask design refresh --slug warp --write
   ```

4. Discover emerging uncataloged tools from `dossiers/sources.md`:

   ```bash
   cargo xtask design discover --limit 30
   cargo xtask design discover --offline
   ```

5. Scaffold a new dossier with the Full Reverse-Engineering Standard:

   ```bash
   cargo xtask design scaffold <slug> --verdict Supersede --github <owner/repo>
   ```

6. Run unified sync and verification across `dossiers/`, `srx-docgen`, and `srx-track`:

   ```bash
   cargo xtask design sync --offline
   cargo xtask design check --strict
   cargo xtask design check --min-tier1-score 85 --require-frameworks
   ```

   `cargo xtask design check --strict` enforces a `>= 95/100` score floor, build-grade depth, and all 6 strategic frameworks across every dossier.

## Build-Grade and Strategic Analysis Standard (18 Sections)

Every upgraded dossier in `dossiers/<slug>/README.md` includes:

1. Top metadata block with clickable `https://` source URL and `<!-- srx:research:start -->` ... `<!-- srx:research:end -->`.
2. `## Surface Audit` covering all 8 surfaces (`CLI`, `TUI`, `Desktop GUI`, `IDE`, `Web`, `Mobile`, `Tablet`, `TV`) plus hidden flags, env vars, and wrappers.
3. `## Core Concepts and Technical Mechanisms` with real modules, protocols, data structures, CLI flags, and a GitHub-compatible Mermaid diagram.
4. `## Release Notes and Feature Evolution` with verified release versions, dates, breaking changes, and shipped capabilities.
5. `## Application Settings, Keybindings, and Configuration Schema` with config file paths, precedence order, key settings, defaults, trust scope, and shortcuts.
6. `## Developer Workflow Analysis` tracing end-to-end daily developer journeys, attention switches, and recovery paths.
7. `## Empirical Metrics and Benchmarks` with measured values or explicit `Unmeasured` disclosures.
8. `## Security Posture, CVEs, and User Pain Points` with sandbox boundary, advisory check, and issue citations.
9. `## Architectural Trade-offs and Limitations` backed by primary sources.
10. `## SWOT Analysis` with a structured 2x2 table (`Strengths`, `Weaknesses`, `Opportunities`, `Threats`) plus strategic takeaways.
11. `## Competitive Positioning and TCO` with a comparison table covering pricing/cost, idle RAM/footprint, offline/air-gap support, extensibility, and governance/license.
12. `## Jobs-to-be-Done, Personas, and Switching Costs` documenting primary jobs won, personas, lock-in traps, migration friction, and churn triggers.
13. `## STRIDE Threat Model` covering Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, and Elevation of Privilege with vectors, controls, and residual risk.
14. `## Failure-Mode and Effects Analysis (FMEA)` listing concrete failure modes, severity, likelihood, blast radius, detection, and recovery.
15. `## Go-to-Market (GTM) Strategy` with a 7-row strategy table (`Target ICP & Buyer`, `Positioning & Messaging`, `Distribution & Acquisition Channels`, `Pricing, Packaging & Monetization`, `Sales Motion & Adoption Loop`, `Ecosystem, Partnerships & Moats`, `Retention, Expansion & Risks`) plus a verdict-aware `### Sharbh Counter-GTM Playbook`.
16. `## How Sharbh Surpasses or Uses This` with the three mandatory subsections mapped to Sharbh crates, ADRs, and `FF-*` IDs. Core Sharbh license stays `Apache-2.0`.
17. `## Primary Sources` with clickable Markdown links to primary docs, changelogs, advisories, and arXiv papers.
18. `## Cross-References` linking peer dossiers, `../../design/landscape.md`, `../../design/sharbh.md`, and `../README.md`.

## Rules

* Follow ASD-STE100 Issue 9 style in all prose.
* Never use `<!-- srx:sync:start:* -->` inside `dossiers/*/README.md`.
* Never invent commit SHAs, versions, CVEs, flags, or benchmarks. Mark `Unmeasured` or `Undisclosed` where data does not exist.
* Keep Sharbh core license stated as `Apache-2.0`, never `MIT` or `MIT OR Apache-2.0`.
