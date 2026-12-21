# Codebuff

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [CodebuffAI/freebuff](https://github.com/CodebuffAI/freebuff) (formerly `CodebuffAI/codebuff`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript (desktop, CLI, browser, and full-stack deployment agent platform)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CodebuffAI/freebuff` | SPDX `Apache-2.0` | release `v1.0.679` | stars `14,996` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary terminal coding agent interface. |
| **TUI** | Partial | Interactive CLI session output inside host terminals. |
| **Desktop GUI** | Companion | Desktop surface paired with CLI and browser agent capabilities. |
| **IDE** | Companion | Works alongside local editors over repository files. |
| **Web** | Companion | Browser automation and full-stack app deployment workflows. |
| **Mobile** | None | No dedicated native mobile IDE. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Personal assistant (`Buffy`):** Companion personal AI assistant bundled alongside the coding agent platform.
* **Free unlimited positioning:** Advertises free unlimited usage tier for desktop, CLI, browser, and app deployment across `1M+` developers.

---

## Core Concepts and Technical Mechanisms

* **Multi-agent TypeScript SDK/CLI loop:** Coordinates planner, file-picker, editor, and reviewer sub-loops over TypeScript agent definitions.
* **Integrated browser and deployment tools:** Extends file editing into live browser interaction and full-stack application deployment.
* **Open `Apache-2.0` multi-surface reach:** Ships CLI, desktop, and browser workflows from one TypeScript monorepo.

```mermaid
flowchart LR
    User["Developer"] --> Cli["Codebuff CLI / Desktop"]
    Cli --> Loop["Multi-Agent TS Coordinator"]
    Loop --> Repo["Repository File Editing + Shell"]
    Loop --> Web["Browser Tooling + App Deployment"]
    Cli --> Buffy["Buffy Assistant"]
```

---

## Release Notes and Feature Evolution

* **2025–2026 Evolution:** Grew to `14,945` GitHub stars (`Apache-2.0`), expanding from a terminal CLI coding agent into a multi-surface platform spanning desktop, CLI, browser automation, full-stack app deployment, and the `Buffy` personal assistant.

---

## Application Settings, Keybindings, and Configuration Schema

* **Provider and account config:** Supports cloud platform sessions and open-source self-hosted/local configuration (`Undisclosed` unified TOML/JSON settings schema on public summary).
* **Custom agent definitions:** Uses TypeScript agent definition files inside project repositories to configure tools and model routing.

---

## Developer Workflow Analysis

1. **Repository launch:** Developer starts `codebuff` inside a local repository via CLI or desktop wrapper.
2. **Task decomposition:** Multi-agent loop picks relevant files, applies edits, and verifies outputs via shell commands.
3. **Browser and deploy check:** Agent inspects live web output and optionally deploys full-stack previews.
4. **Assistant continuity:** `Buffy` handles companion assistant workflows alongside coding sessions.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Node.js runtime footprint exceeds pure Rust daemons).
* **GitHub traction:** `14,995` stars on `CodebuffAI/freebuff` (`Apache-2.0`, formerly `CodebuffAI/codebuff`); vendor states `1M+` developers.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Executes TypeScript agent definitions, shell commands, and browser actions; lacks documented `Landlock`/`Seatbelt`/microVM kernel isolation paired with `Cedar` policies.
* **CVEs and advisories:** No Codebuff-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Relies on Node.js/TypeScript runtime; bundling full-stack deployment and personal assistant features widens attack surface and config sprawl.

---

## Architectural Trade-offs and Limitations

* **TypeScript runtime overhead:** Cannot match pure-Rust idle RSS, cold start, or memory safety guarantees.
* **Executable repo agent definitions:** Loading custom TypeScript agent code from untrusted repositories creates supply-chain execution risk without strict WASI/OS isolation.
* **No `Refinery` or blind oracle:** Lacks transactional CoW worktree merge queues and isolated holdout verification.

---

## SWOT Analysis

* **Strengths:** Composable multi-agent TypeScript loop (planner, file-picker, editor, reviewer), browser automation, full-stack deploy flows, `Apache-2.0`, and `14,945` stars.
* **Weaknesses:** `Node.js`/`TypeScript` runtime overhead; executable repo TS agent definitions risk host code execution; undisclosed unified TOML/JSON schema; no `Refinery` or blind oracle.
* **Opportunities:** Replaces executable JS agent definitions with declarative, sandboxed pure-Rust workflows inside `<50 MB` `srxd` (`ADR-0006`, `ADR-0007`).
* **Threats:** Bundling full-stack deployment and personal assistant (`Buffy`) workflows enlarges the runtime attack surface.

---

## Competitive Positioning and TCO

| Dimension | Codebuff (`Apache-2.0`) | Sharbh `srx-agent` + `srx-kernel` |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Idle footprint | `Node.js` / TS monorepo (`unmeasured`) | Target `<50 MB` `srxd` base |
| Agent definitions | Executable repo TypeScript | Declarative sandboxed workflows |
| OS sandbox | Undocumented uniform kernel gate | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Deploy coupling | Bundled full-stack deploy | Core editor free of cloud deploy |
| Verification plane | Multi-agent TS review loop | Blinded `srx-oracle` + `Refinery` |

* **Operational TCO:** Keeping core workflows declarative and free of cloud-deployment bloat lowers security audit cost and laptop memory footprint.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack engineer:** Wants coordinated file picking, editing, shell checks, and browser QA in one workflow.
* **Security engineer:** Wants untrusted repositories prevented from executing arbitrary TypeScript agent definitions on host rights.
* **Platform team:** Wants a documented TOML configuration schema and offline-safe local operation.
* **Switching costs:** Low; migrating off `codebuff` moves agent specs into declarative `.agents/` + `.srx/` workflows with zero cloud lock-in.

---

## STRIDE Threat Model

| Category | Risk in Codebuff | Mitigation in Sharbh (`srx-sandbox` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Untrusted repo swaps agent definition file | Fail-closed repo trust gate + signed grants |
| **Tampering** | Executable TS agent alters host files unchecked | Declarative workflows + `WASI 0.3` / `Cedar` |
| **Repudiation** | Deploy and browser actions lack unified ledger | Record tool and deploy ops in `srx-audit.db` |
| **Information Disclosure** | `Buffy` / browser tools touch host secrets | Isolated `srx-drive` profile + secret proxy |
| **Denial of Service** | Unbounded multi-agent TS loop burns tokens | Persistent SQLite circuit breakers |
| **Elevation of Privilege** | Repo TypeScript executes with host privileges | Never run untrusted repo code on host |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Malicious repo TS definition | Host code execution on open | High | Repo trust check | Ban host-level repo TS execution (`ADR-0007`) |
| Cloud deploy drift/outage | Workflow fails mid-task | Medium | External API error | Decouple deploy from core `srx` runtime |
| Undocumented config override | Unpredictable routing/tools | Low | `srx config inspect` | Canonical `.srx/config.toml` schema |
| Unblinded review pass | Defect ships to `main` | Medium | Missing oracle receipt | Require `srx-oracle` + `Refinery` |

---

## How Sharbh Surpasses or Uses This

### What Makes Codebuff Effective Today

* Composable multi-agent workflow definitions connecting file editing, shell execution, browser checks, and deployment.
* Strong open-source `Apache-2.0` adoption and developer reach.

### How Sharbh Outperforms or Uses It

* **Pure-Rust declarative agent engine (`srx-agent` + `srx-kernel`):** Replaces executable TypeScript agent definitions with declarative, sandboxed workflows inside `<50 MB` idle `srxd` (`ADR-0001`, `ADR-0006`).
* **Fail-closed repo trust (`srx-sandbox` + `srx-policy`):** Confines browser (`srx-drive`), shell, and MCP calls inside uniform OS sandboxes and `Cedar` policies (`ADR-0007`).
* **Verified landing (`srx-vcs` + `Refinery`):** Adds CoW worktrees, blind `srx-oracle` checks, and atomic merge queues. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing arbitrary untrusted TypeScript agent definitions on host privileges.
* Bundling cloud-tethered deployment workflows inside core editor/CLI runtime.
* Node.js/TypeScript baseline RAM and dependency sprawl.

---

## Primary Sources

* [CodebuffAI/freebuff Repository (Apache-2.0)](https://github.com/CodebuffAI/freebuff)
* [Codebuff Official Site](https://www.codebuff.com)
* [Codebuff Documentation](https://www.codebuff.com/docs)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [Grok Build Dossier](../grok-build/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
