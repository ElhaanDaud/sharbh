# Sharbh Feature Backlog

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active Backlog (generated at merge boundary)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Plan Spec](../features/plan.md) | [Feature Freeze](../features/freeze.md) | [Release Roadmap](../design/roadmap.md)

This dashboard summarizes the Git-native Sharbh feature backlog under `plan/`.
Run `cargo xtask backlog next` to view the highest-priority ready feature.
Run `cargo xtask backlog sync` after editing files under `plan/epics/` or `plan/tasks/`.

## Summary

<!-- srx:plan:start:summary -->
* **Epics:** 10 | **Tasks:** 24 (`17` done, `0` in progress, `0` in review, `0` blocked, `7` todo, `0` backlog, `0` cancelled)
* **Next Ready Feature:** [`t-crate-srx-bots`](./tasks/t-crate-srx-bots.md) (`p1`, Implement srx-bots runtime, SOUL/MEMORY upkeep, HMAC webhooks, and bridges)
<!-- srx:plan:end:summary -->

## Epics

<!-- srx:plan:start:epics -->
| Epic | Status | Priority | Milestone | Progress | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`e-cp0a-kernel`](./epics/e-cp0a-kernel.md) | `done` | `p0` | `v0.0.x` | `1/1` | Core Protocol, Policy, Sys, Kernel, and Store |
| [`e-cp0b-runtime`](./epics/e-cp0b-runtime.md) | `done` | `p0` | `v0.0.x` | `1/1` | 3-OS Sandbox, PTY, Daemon, and CLI |
| [`e-cp0c-selfhost`](./epics/e-cp0c-selfhost.md) | `done` | `p0` | `v0.0.x` | `8/8` | Self-Hosting TUI, LLM, Agent, VCS, MCP, and Lint |
| [`e-cp0d-desktop`](./epics/e-cp0d-desktop.md) | `done` | `p1` | `v0.1.0-alpha.1` | `2/2` | 3-OS Native Desktop Workbench |
| [`e-cp0e-mobile`](./epics/e-cp0e-mobile.md) | `done` | `p1` | `v0.1.0-rc.1` | `1/1` | Mobile Companion and Self-Hosted Relay |
| [`e-cp0f-verify`](./epics/e-cp0f-verify.md) | `done` | `p1` | `v0.1.0` | `1/1` | Verification, Oracle, and Semantic Index GA |
| [`e-def-gates`](./epics/e-def-gates.md) | `done` | `p1` | `v0.1.0` | `2/2` | Close Deferred Enforcement Register (DEF-004 and DEF-005) |
| [`e-v02-bots-dream`](./epics/e-v02-bots-dream.md) | `todo` | `p1` | `v0.2.0` | `0/2` | Self-Hosted Bots and Offline Self-Refine Dream (srx-bots, srx-dream) |
| [`e-v02-browser-design`](./epics/e-v02-browser-design.md) | `todo` | `p1` | `v0.2.0` | `0/2` | Out-of-Process WebView and Design Mode (srx-webview, srx-design) |
| [`e-v02-platform`](./epics/e-v02-platform.md) | `todo` | `p1` | `v0.2.0` | `1/4` | v0.2.0 Schema v2, Semantic Call Graph, Multi-Forge, and Plan UI |
<!-- srx:plan:end:epics -->

## Dependency Graph

<!-- srx:plan:start:dag -->
```mermaid
flowchart TD
    n_t_cli_plan_sync["[DONE] Wire srx plan check Tarjan cycle validation and srx plan sync"]
    n_t_cli_report_flow["[DONE] Wire srx report CLI to ReportEngine and AuditStore outbox"]
    n_t_cp0a_foundation["[DONE] Implement Checkpoint 0A kernel, proto, policy, sys, and store"]
    n_t_cp0b_sandbox_pty["[DONE] Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI"]
    n_t_crate_srx_agent["[DONE] Implement srx-agent loop, goal, btw, and compaction"]
    n_t_crate_srx_bots["[TODO] Implement srx-bots runtime, SOUL/MEMORY upkeep, HMAC webhooks, a"]
    n_t_crate_srx_design["[TODO] Implement srx-design overlays, workspace source-map inspect, and"]
    n_t_crate_srx_dream["[TODO] Implement srx-dream offline self-refine worker with Bucket D adm"]
    n_t_crate_srx_editor["[DONE] Implement srx-editor rope buffer, diff, TokenStore, and search"]
    n_t_crate_srx_lint["[DONE] Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint"]
    n_t_crate_srx_llm["[DONE] Implement bounded srx-llm router and quota tracker"]
    n_t_crate_srx_mcp["[DONE] Implement srx-mcp manager and transactional SKILL.md installer"]
    n_t_crate_srx_mobile_relay["[DONE] Implement srx-relay and srx-mobile E2EE companion"]
    n_t_crate_srx_tui["[DONE] Implement srx-tui workspace, srx mini, themes, and report compos"]
    n_t_crate_srx_ui["[DONE] Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-dri"]
    n_t_crate_srx_vcs["[DONE] Implement srx-vcs with gix reads, CoW worktrees, and ghost commi"]
    n_t_crate_srx_verify_index["[DONE] Implement srx-index, srx-verify, and srx-oracle GA lanes"]
    n_t_crate_srx_webview["[TODO] Implement out-of-process srx-webview browser, PDF view, vault, a"]
    n_t_def_004_cvc5_proofs["[DONE] Close DEF-004 with optional cvc5 Cedar formal policy proofs"]
    n_t_def_005_gpu_a11y_gates["[DONE] Close DEF-005 with real-GPU W1-W4, W5 Web, and AccessKit latency"]
    n_t_v02_editor_plan_ui["[TODO] Add interactive Plan DAG canvas, SCM swimlane, notebooks, and Te"]
    n_t_v02_forges_trackers["[TODO] Add GitLab, Bitbucket, Azure DevOps, Gitea, and bidirectional tr"]
    n_t_v02_index_vault_graph["[TODO] Expand srx-index SCIP semantic call graphs and ai-vault transcri"]
    n_t_v02_schema_v2_loop["[DONE] Migrate srx-kernel.db to user_version 2 with unified /loop and u"]
    n_t_cp0b_sandbox_pty --> n_t_cli_plan_sync
    n_t_cp0b_sandbox_pty --> n_t_cli_report_flow
    n_t_cp0a_foundation --> n_t_cp0b_sandbox_pty
    n_t_crate_srx_llm --> n_t_crate_srx_agent
    n_t_crate_srx_mcp --> n_t_crate_srx_agent
    n_t_crate_srx_vcs --> n_t_crate_srx_agent
    n_t_v02_schema_v2_loop --> n_t_crate_srx_bots
    n_t_crate_srx_webview --> n_t_crate_srx_design
    n_t_crate_srx_verify_index --> n_t_crate_srx_dream
    n_t_v02_schema_v2_loop --> n_t_crate_srx_dream
    n_t_crate_srx_vcs --> n_t_crate_srx_editor
    n_t_cp0b_sandbox_pty --> n_t_crate_srx_lint
    n_t_cp0b_sandbox_pty --> n_t_crate_srx_llm
    n_t_cp0b_sandbox_pty --> n_t_crate_srx_mcp
    n_t_crate_srx_ui --> n_t_crate_srx_mobile_relay
    n_t_crate_srx_agent --> n_t_crate_srx_tui
    n_t_crate_srx_editor --> n_t_crate_srx_ui
    n_t_crate_srx_tui --> n_t_crate_srx_ui
    n_t_cp0b_sandbox_pty --> n_t_crate_srx_vcs
    n_t_crate_srx_agent --> n_t_crate_srx_verify_index
    n_t_crate_srx_vcs --> n_t_crate_srx_verify_index
    n_t_v02_schema_v2_loop --> n_t_crate_srx_webview
    n_t_crate_srx_verify_index --> n_t_def_004_cvc5_proofs
    n_t_crate_srx_ui --> n_t_def_005_gpu_a11y_gates
    n_t_v02_index_vault_graph --> n_t_v02_editor_plan_ui
    n_t_v02_schema_v2_loop --> n_t_v02_forges_trackers
    n_t_v02_schema_v2_loop --> n_t_v02_index_vault_graph
    n_t_crate_srx_verify_index --> n_t_v02_schema_v2_loop
```
<!-- srx:plan:end:dag -->

## Feature Board

<!-- srx:plan:start:kanban -->
| Key | Status | Priority | Epic | Milestone | Depends On | Title |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`t-cli-plan-sync`](./tasks/t-cli-plan-sync.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Wire srx plan check Tarjan cycle validation and srx plan sync |
| [`t-cli-report-flow`](./tasks/t-cli-report-flow.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Wire srx report CLI to ReportEngine and AuditStore outbox |
| [`t-cp0a-foundation`](./tasks/t-cp0a-foundation.md) | `done` | `p0` | `e-cp0a-kernel` | `v0.0.x` | - | Implement Checkpoint 0A kernel, proto, policy, sys, and store |
| [`t-cp0b-sandbox-pty`](./tasks/t-cp0b-sandbox-pty.md) | `done` | `p0` | `e-cp0b-runtime` | `v0.0.x` | t-cp0a-foundation | Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI |
| [`t-crate-srx-agent`](./tasks/t-crate-srx-agent.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-crate-srx-vcs, t-crate-srx-llm, t-crate-srx-mcp | Implement srx-agent loop, goal, btw, and compaction |
| [`t-crate-srx-llm`](./tasks/t-crate-srx-llm.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Implement bounded srx-llm router and quota tracker |
| [`t-crate-srx-tui`](./tasks/t-crate-srx-tui.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-crate-srx-agent | Implement srx-tui workspace, srx mini, themes, and report composer |
| [`t-crate-srx-vcs`](./tasks/t-crate-srx-vcs.md) | `done` | `p0` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Implement srx-vcs with gix reads, CoW worktrees, and ghost commits |
| [`t-crate-srx-bots`](./tasks/t-crate-srx-bots.md) | `todo` (ready) | `p1` | `e-v02-bots-dream` | `v0.2.0` | t-v02-schema-v2-loop | Implement srx-bots runtime, SOUL/MEMORY upkeep, HMAC webhooks, and bridges |
| [`t-crate-srx-design`](./tasks/t-crate-srx-design.md) | `todo` | `p1` | `e-v02-browser-design` | `v0.2.0` | t-crate-srx-webview | Implement srx-design overlays, workspace source-map inspect, and DOM scrubbing |
| [`t-crate-srx-dream`](./tasks/t-crate-srx-dream.md) | `todo` (ready) | `p1` | `e-v02-bots-dream` | `v0.2.0` | t-crate-srx-verify-index, t-v02-schema-v2-loop | Implement srx-dream offline self-refine worker with Bucket D admission gates |
| [`t-crate-srx-webview`](./tasks/t-crate-srx-webview.md) | `todo` (ready) | `p1` | `e-v02-browser-design` | `v0.2.0` | t-v02-schema-v2-loop | Implement out-of-process srx-webview browser, PDF view, vault, and @eN refs |
| [`t-v02-forges-trackers`](./tasks/t-v02-forges-trackers.md) | `todo` (ready) | `p1` | `e-v02-platform` | `v0.2.0` | t-v02-schema-v2-loop | Add GitLab, Bitbucket, Azure DevOps, Gitea, and bidirectional tracker providers |
| [`t-v02-index-vault-graph`](./tasks/t-v02-index-vault-graph.md) | `todo` (ready) | `p1` | `e-v02-platform` | `v0.2.0` | t-v02-schema-v2-loop | Expand srx-index SCIP semantic call graphs and ai-vault transcript search |
| [`t-crate-srx-editor`](./tasks/t-crate-srx-editor.md) | `done` | `p1` | `e-cp0d-desktop` | `v0.1.0-alpha.1` | t-crate-srx-vcs | Implement srx-editor rope buffer, diff, TokenStore, and search |
| [`t-crate-srx-lint`](./tasks/t-crate-srx-lint.md) | `done` | `p1` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint |
| [`t-crate-srx-mcp`](./tasks/t-crate-srx-mcp.md) | `done` | `p1` | `e-cp0c-selfhost` | `v0.0.x` | t-cp0b-sandbox-pty | Implement srx-mcp manager and transactional SKILL.md installer |
| [`t-crate-srx-mobile-relay`](./tasks/t-crate-srx-mobile-relay.md) | `done` | `p1` | `e-cp0e-mobile` | `v0.1.0-rc.1` | t-crate-srx-ui | Implement srx-relay and srx-mobile E2EE companion |
| [`t-crate-srx-ui`](./tasks/t-crate-srx-ui.md) | `done` | `p1` | `e-cp0d-desktop` | `v0.1.0-alpha.1` | t-crate-srx-editor, t-crate-srx-tui | Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive |
| [`t-crate-srx-verify-index`](./tasks/t-crate-srx-verify-index.md) | `done` | `p1` | `e-cp0f-verify` | `v0.1.0` | t-crate-srx-agent, t-crate-srx-vcs | Implement srx-index, srx-verify, and srx-oracle GA lanes |
| [`t-def-004-cvc5-proofs`](./tasks/t-def-004-cvc5-proofs.md) | `done` | `p1` | `e-def-gates` | `v0.1.0` | t-crate-srx-verify-index | Close DEF-004 with optional cvc5 Cedar formal policy proofs |
| [`t-def-005-gpu-a11y-gates`](./tasks/t-def-005-gpu-a11y-gates.md) | `done` | `p1` | `e-def-gates` | `v0.1.0` | t-crate-srx-ui | Close DEF-005 with real-GPU W1-W4, W5 Web, and AccessKit latency gates |
| [`t-v02-schema-v2-loop`](./tasks/t-v02-schema-v2-loop.md) | `done` | `p1` | `e-v02-platform` | `v0.2.0` | t-crate-srx-verify-index | Migrate srx-kernel.db to user_version 2 with unified /loop and usage parsers |
| [`t-v02-editor-plan-ui`](./tasks/t-v02-editor-plan-ui.md) | `todo` | `p2` | `e-v02-platform` | `v0.2.0` | t-v02-index-vault-graph | Add interactive Plan DAG canvas, SCM swimlane, notebooks, and Test Explorer |
<!-- srx:plan:end:kanban -->
