---
name: triage
description: "Triage pending srx-track items and open GitHub issues without silent writes."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--plan-only`, `--kind <kind>`, `--slug <slug>`, `--label <name>`).

1. Run `cargo xtask track pending` (passing any `--kind` or `--slug` filter).
2. Run `cargo xtask flow issue fetch` (passing any `--label` filter).
3. Group findings by crate owner, release milestone, and severity.
4. Flag:
   - Duplicate requests or overlapping issues.
   - Stale claims older than 4 hours.
   - Items missing reproduction facts or license impact.
5. Present a concise decision table. Ask the user for approval before writing any status changes.
6. Stop before writes under `--plan-only`.
7. After explicit approval, apply updates:
   - `cargo xtask track approve|reject|defer <id> --note "<reason>"`
   - `cargo xtask flow issue claim <n>` or `cargo xtask flow issue comment <n> --body "<question>" --clarify`
8. Run `cargo xtask track check` and report counts of approved, rejected, deferred, and clarified items.

<!-- srx:door:generated -->
