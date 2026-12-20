---
name: scout
description: "Discover emerging ADEs and drill into release notes, settings, and developer workflows."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--discover`, `--slug <slug>`, `--tier <tier>`, `--limit <n>`, `--plan-only`).

1. Run `cargo xtask scout status` (or `cargo xtask scout queue --tier <tier> --limit <n>`) to rank dossiers missing build-grade product depth (`release_notes`, `settings_schema`, `workflow_analysis`).
2. Under `--discover`, run `cargo xtask scout discover --limit <n>` and live web or GitHub search to find uncataloged ADEs. Scaffold approved candidates with `cargo xtask scout scaffold <slug> --verdict <verdict> [--github <owner/repo>]`.
3. Inspect live release notes, changelogs, official settings and config schemas, keybindings, and issue trackers. Do not invent versions, flags, settings, or CVEs.
4. Upgrade each target dossier to the 12-section Build-Grade Reverse-Engineering Standard:
   - `## Release Notes and Feature Evolution`
   - `## Application Settings, Keybindings, and Configuration Schema`
   - `## Developer Workflow Analysis`
   - All existing required sections, Mermaid diagram, `MIT` core license, and clickable primary URLs.
5. Update cross-ADE synthesis maps (`design/settings.md`, `design/journeys.md`) and ground novel mechanisms in `research/catalog.json` via `cargo xtask research`.
6. Stop before file edits under `--plan-only`.
7. Run `cargo xtask scout sync --offline`, `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask flow agents check`.

<!-- srx:door:generated -->
