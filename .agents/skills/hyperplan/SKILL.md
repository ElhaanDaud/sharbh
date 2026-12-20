---
name: hyperplan
description: "Run read-only two-stage swarm research and blind cold-context planning."
disable-model-invocation: true
---

Arguments: `<argument>` (goal statement or `plan/` epic key; optional `--full`).

1. Do not edit tracked repository files or `plan/**` during `/hyperplan`.
   Write all intermediate outputs under gitignored `.srx/runs/<run_id>/` (`0700`) and redact secrets (`K-INV-12`).
2. Round 0 (`/map` digest):
   Run `/map` or inspect only relevant crates, specifications, and `plan/` files.
   Write `.srx/runs/<run_id>/map.yaml` with a summary of at most `1,500` tokens.
3. Stage 1 (parallel read-only scouts):
   Launch parallel read-only scouts over repository code, specifications, and `plan/` tasks.
   Optional external scouts receive zero private repository files and zero `/map` symbols.
   Each scout writes redacted YAML claims under `.srx/runs/<run_id>/stage1/scout-<lens>.yaml`.
4. Compile candidate outputs:
   Write `.srx/runs/<run_id>/decision-brief.md` and `.srx/runs/<run_id>/proposed-plan-ops.yaml`.
   Require disjoint file-ownership globs and acyclic `depends_on` edges.
5. Stage 2 (blind cold audit):
   Write `.srx/runs/<run_id>/stage2/egm-input.md` without raw `stage1/` logs.
   Launch fresh cold-context `egm-*` reviewers:
   - Default (`4` lenses): `egm-design`, `egm-codebase-details`, `egm-implementation-readiness`, `egm-style`.
   - With `--full` (`8` lenses): add `egm-zoom-out`, `egm-comprehension`, `egm-inventive-catalyst`, `egm-structural`.
   Compile deduplicated findings through `egm-synthesizer` into `stage2/egm-synthesis.yaml`.
6. Tag every YAML output with `isolation_mode: isolated_cold` or `isolation_mode: single_session_degraded`.
   If subagents or network egress are unavailable under `AirgapLocal`, record `AvailabilityHold` explicitly.
7. State that Dev Plane blind audits are blind by attestation, not sandbox-isolated.
8. Present the decision brief, findings table, and proposed `plan/` diff to the maintainer.
   Wait for explicit human confirmation before any tracked file write.

<!-- srx:door:generated -->
