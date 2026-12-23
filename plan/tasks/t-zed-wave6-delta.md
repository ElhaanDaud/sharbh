<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0007-7000-8000-000000000007"
key = "t-zed-wave6-delta"
kind = "task"
title = "Implement clean-room Zed Delta provenance, web view, and website hub"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave5-configs"]
labels = ["checkpoint-0h", "zed-parity", "zed-delta", "wave-6"]

[ext]
checkpoint = "0H"
crates = ["srx-vcs", "srx-ui", "srx", "srx-web", "srx-site"]
freeze = ["FF-206", "FF-207"]
milestone = "v0.1.0"
spec = "features/freeze.md"
```

# Implement clean-room Zed Delta provenance, web view, and website hub

## Scope

Build a clean-room `MIT` replacement for proprietary `DeltaDB` and `AGPL-3.0` `delta-claude`.
Provide causal sub-commit provenance, virtual worktrees, `Agent Blame`, anchored review comments, `srx delta` CLI DX, `srx-web /delta`, and `srx-site /zed/`.

## Acceptance Criteria

* Record immutable causal `DeltaOp` entries keyed by `ChangeId`, rebase-stable `patch_hash`, and keyed prompt digests.
* Scrub secret tokens and BiDi control characters from operation summaries and comment bodies.
* Keep immutable `DeltaOp` records intact when a virtual worktree rewinds.
* Remap line-anchored review comments automatically after insert or delete edits.
* Refuse proprietary `delta.dev`, `zed.dev`, and `zed.industries` endpoints on share links and preview tabs.
* Ship zero-JS strict-CSP `/delta` in `srx-web` and `/zed/` parity hub in `srx-site`.

## Summary of Changes

* Added `srx-vcs::delta` (`DeltaLog`, `DeltaOp`, `DeltaAcpEvent`, `DeltaVirtualWorktree`, `AnchoredReviewComment`, `build_self_hosted_thread_link`).
* Added `K-INV-15`-compliant `srx-ui::zed_delta` (`ZedDeltaWorkbench`) with passive `.zed/*.json` loading and TV kiosk guards.
* Rendered the Delta Thread bar, virtual worktree controls, open comment cards, EOL `Agent Blame` labels, and `Zed & Delta Workbench` inspector card across `gpui/thread.rs`, `gpui/code.rs`, `gpui/inspector.rs`, `gpui/palette.rs`, and `gpui/chrome.rs`.
* Added `srx delta share` and `srx delta audit` in `srx`, `GET /delta` in `srx-web`, and `/zed/` in `srx-site`.
