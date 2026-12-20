# Sharbh Feature Backlog

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.1`
* **Status:** Active Backlog (generated at merge boundary)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Plan Spec](../features/plan.md) | [Feature Freeze](../features/freeze.md) | [Release Roadmap](../design/roadmap.md)

This dashboard summarizes the Git-native Sharbh feature backlog under `plan/`.
Run `cargo xtask backlog next` to view the highest-priority ready feature.
Run `cargo xtask backlog sync` after editing files under `plan/epics/` or `plan/tasks/`.

## Summary

<!-- srx:plan:start:summary -->
* **Epics:** 6 | **Tasks:** 14 (`2` done, `0` in progress, `0` in review, `0` blocked, `8` todo, `4` backlog, `0` cancelled)
* **Next Ready Feature:** [`t-cli-plan-sync`](./tasks/t-cli-plan-sync.md) (`p0`, Wire srx plan check Tarjan cycle validation and srx plan sync)
<!-- srx:plan:end:summary -->

## Epics

<!-- srx:plan:start:epics -->
| Epic | Status | Priority | Milestone | Progress | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`e-cp0a-kernel`](./epics/e-cp0a-kernel.md) | `done` | `p0` | `v0.1.0-alpha.1` | `1/1` | Core Protocol, Policy, Sys, Kernel, and Store |
| [`e-cp0b-runtime`](./epics/e-cp0b-runtime.md) | `done` | `p0` | `v0.1.0-alpha.2` | `1/1` | 3-OS Sandbox, PTY, Daemon, and CLI |
| [`e-cp0c-selfhost`](./epics/e-cp0c-selfhost.md) | `todo` | `p0` | `v0.1.0-alpha.3` | `0/8` | Self-Hosting TUI, LLM, Agent, VCS, MCP, and Lint |
| [`e-cp0d-desktop`](./epics/e-cp0d-desktop.md) | `backlog` | `p1` | `v0.1.0-beta.1` | `0/2` | 3-OS Native Desktop Workbench |
| [`e-cp0e-mobile`](./epics/e-cp0e-mobile.md) | `backlog` | `p1` | `v0.1.0-rc.1` | `0/1` | Mobile Companion and Self-Hosted Relay |
| [`e-cp0f-verify`](./epics/e-cp0f-verify.md) | `backlog` | `p1` | `v0.1.0` | `0/1` | Verification, Oracle, and Semantic Index GA |
<!-- srx:plan:end:epics -->

## Dependency Graph

<!-- srx:plan:start:dag -->
```mermaid
flowchart TD
    n_t_cli_plan_sync["[TODO] Wire srx plan check Tarjan cycle validation and srx plan sync"]
    n_t_cli_report_flow["[TODO] Wire srx report CLI to ReportEngine and AuditStore outbox"]
    n_t_cp0a_foundation["[DONE] Implement Checkpoint 0A kernel, proto, policy, sys, and store"]
    n_t_cp0b_sandbox_pty["[DONE] Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI"]
    n_t_crate_srx_agent["[TODO] Implement srx-agent loop, goal, btw, and compaction"]
    n_t_crate_srx_editor["[BKLG] Implement srx-editor rope buffer, diff, TokenStore, and search"]
    n_t_crate_srx_lint["[TODO] Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint"]
    n_t_crate_srx_llm["[TODO] Implement lean srx-llm router and quota tracker"]
    n_t_crate_srx_mcp["[TODO] Implement srx-mcp manager and transactional SKILL.md installer"]
    n_t_crate_srx_mobile_relay["[BKLG] Implement srx-relay and srx-mobile E2EE companion"]
    n_t_crate_srx_tui["[TODO] Implement srx-tui workspace, srx mini, themes, and report compos"]
    n_t_crate_srx_ui["[BKLG] Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-dri"]
    n_t_crate_srx_vcs["[TODO] Implement srx-vcs with gix reads, CoW worktrees, and ghost commi"]
    n_t_crate_srx_verify_index["[BKLG] Implement srx-index, srx-verify, and srx-oracle GA lanes"]
    n_t_cp0b_sandbox_pty --> n_t_cli_plan_sync
    n_t_cp0b_sandbox_pty --> n_t_cli_report_flow
    n_t_cp0a_foundation --> n_t_cp0b_sandbox_pty
    n_t_crate_srx_llm --> n_t_crate_srx_agent
    n_t_crate_srx_mcp --> n_t_crate_srx_agent
    n_t_crate_srx_vcs --> n_t_crate_srx_agent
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
```
<!-- srx:plan:end:dag -->

## Feature Board

<!-- srx:plan:start:kanban -->
| Key | Status | Priority | Epic | Milestone | Depends On | Title |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`t-cli-plan-sync`](./tasks/t-cli-plan-sync.md) | `todo` (ready) | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Wire srx plan check Tarjan cycle validation and srx plan sync |
| [`t-cli-report-flow`](./tasks/t-cli-report-flow.md) | `todo` (ready) | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Wire srx report CLI to ReportEngine and AuditStore outbox |
| [`t-crate-srx-agent`](./tasks/t-crate-srx-agent.md) | `todo` | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-crate-srx-vcs, t-crate-srx-llm, t-crate-srx-mcp | Implement srx-agent loop, goal, btw, and compaction |
| [`t-crate-srx-llm`](./tasks/t-crate-srx-llm.md) | `todo` (ready) | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Implement lean srx-llm router and quota tracker |
| [`t-crate-srx-tui`](./tasks/t-crate-srx-tui.md) | `todo` | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-crate-srx-agent | Implement srx-tui workspace, srx mini, themes, and report composer |
| [`t-crate-srx-vcs`](./tasks/t-crate-srx-vcs.md) | `todo` (ready) | `p0` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Implement srx-vcs with gix reads, CoW worktrees, and ghost commits |
| [`t-cp0a-foundation`](./tasks/t-cp0a-foundation.md) | `done` | `p0` | `e-cp0a-kernel` | `v0.1.0-alpha.1` | - | Implement Checkpoint 0A kernel, proto, policy, sys, and store |
| [`t-cp0b-sandbox-pty`](./tasks/t-cp0b-sandbox-pty.md) | `done` | `p0` | `e-cp0b-runtime` | `v0.1.0-alpha.2` | t-cp0a-foundation | Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI |
| [`t-crate-srx-lint`](./tasks/t-crate-srx-lint.md) | `todo` (ready) | `p1` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint |
| [`t-crate-srx-mcp`](./tasks/t-crate-srx-mcp.md) | `todo` (ready) | `p1` | `e-cp0c-selfhost` | `v0.1.0-alpha.3` | t-cp0b-sandbox-pty | Implement srx-mcp manager and transactional SKILL.md installer |
| [`t-crate-srx-editor`](./tasks/t-crate-srx-editor.md) | `backlog` | `p1` | `e-cp0d-desktop` | `v0.1.0-beta.1` | t-crate-srx-vcs | Implement srx-editor rope buffer, diff, TokenStore, and search |
| [`t-crate-srx-mobile-relay`](./tasks/t-crate-srx-mobile-relay.md) | `backlog` | `p1` | `e-cp0e-mobile` | `v0.1.0-rc.1` | t-crate-srx-ui | Implement srx-relay and srx-mobile E2EE companion |
| [`t-crate-srx-ui`](./tasks/t-crate-srx-ui.md) | `backlog` | `p1` | `e-cp0d-desktop` | `v0.1.0-beta.1` | t-crate-srx-editor, t-crate-srx-tui | Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive |
| [`t-crate-srx-verify-index`](./tasks/t-crate-srx-verify-index.md) | `backlog` | `p1` | `e-cp0f-verify` | `v0.1.0` | t-crate-srx-agent, t-crate-srx-vcs | Implement srx-index, srx-verify, and srx-oracle GA lanes |
<!-- srx:plan:end:kanban -->
