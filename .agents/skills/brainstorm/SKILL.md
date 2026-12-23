---
name: brainstorm
description: "Run read-only interactive ideation to align scope before planning or drafting."
disable-model-invocation: true
---

Arguments: `<argument>` (concept, problem statement, or target path).

1. Do not edit tracked repository files or `plan/**` during `/brainstorm`.
   Write notes only under gitignored `.srx/runs/<run_id>/brainstorm.md` (`0700`) and redact secrets (`K-INV-12`).
2. Inspect affected design documents, specifications, and crates read-only.
   Ground every option in live code and frozen boundaries: `44`-crate workspace, `7`-table `srx-audit.db`, and clean-room `Apache-2.0` core and Cargo license allowlist.
3. Ask concise alignment questions through native multiple-choice prompts.
   Prefix Option 0 with `(Recommended)`.
4. Record confirmed decisions, non-goals, key risks, and rejected alternatives in `.srx/runs/<run_id>/brainstorm.md`.
   Tag the file with `isolation_mode: isolated_cold` or `isolation_mode: single_session_degraded`.
   If subagents are unavailable under `AirgapLocal`, record `AvailabilityHold` explicitly.
5. Hand off to `/hyperplan` or formal drafting.
   Wait for explicit human confirmation before any tracked file write.

<!-- srx:door:generated -->
