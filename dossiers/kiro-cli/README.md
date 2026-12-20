# Kiro CLI (AWS)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Kiro CLI (AWS)](https://kiro.dev/cli/) | [Kiro Docs](https://kiro.dev/docs/)
* **Access & License:** **Proprietary** (AWS commercial product; superseded legacy open-source `aws/amazon-q-developer-cli`, whose IDE plugins reach end of support April 30, 2027)
* **Language / Stack:** Rust / Node.js CLI binary (`kiro-cli`, retaining backward-compatible `q` / `q chat` aliases), **ACP** editor bridge, and AWS-focused **MCP** integrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kiro CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** source `kiro.dev/cli` (rebrand from Amazon Q Developer CLI; Q IDE plugins EOS `2027-04-30`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `kiro-cli` binary retaining `q` and `q chat` compatibility aliases plus `q update`. |
| **TUI** | Full | Interactive terminal chat, spec review, hook triggers, and subagent streaming. |
| **Desktop GUI** | Indirect | Companion Kiro desktop IDE shares `.kiro/specs/` and steering conventions. |
| **IDE** | Full | Connects to JetBrains and ACP-capable editors via `kiro-cli` ACP stdio bridge. |
| **Web** | None | No standalone web IDE ships. |
| **Mobile** | None | Terminal/IDE only. |
| **Tablet** | None | Terminal/IDE only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Amazon Q Developer CLI transition:** AWS transitioned and rebranded `aws/amazon-q-developer-cli` to `kiro-cli` while keeping existing Builder ID, IAM Identity Center, and social/GitHub auth states intact.
* **Legacy EOS milestone (`2027-04-30`):** AWS announced end of support for legacy Amazon Q Developer IDE plugins (VS Code, JetBrains, Eclipse, Visual Studio) and older paid tiers on April 30, 2027.
* **Spec-driven conventions (`.kiro/specs/`):** Generates structured EARS-style specifications, steering files, event hooks, and custom subagents.
* **ACP + AWS MCP bridge:** Serves stdio ACP sessions to external editors (such as JetBrains) while exposing AWS cloud documentation and resource MCP servers.

---

## Core Concepts and Technical Mechanisms

* **Spec-first coding workflow:** Turns high-level prompts into versioned `.kiro/specs/` design artifacts before applying multi-file source edits.
* **Steering files and event hooks:** Applies persistent repo rules and event-driven automation hooks around agent edits.
* **ACP editor decoupling:** Lets third-party IDEs host Kiro's agent loop over standard stdio ACP instead of bespoke per-editor plugins.
* **AWS ecosystem integration:** Pairs pre-wired IAM Identity Center auth and AWS service MCP servers for cloud infrastructure teams.

```mermaid
flowchart LR
    Editor["ACP Client / Sharbh (Interop)"] --> Gate["srx-sandbox + Cedar + Egress Allowlist"]
    Gate --> Cli["kiro-cli (stdio ACP, Proprietary AWS)"]
    Cli --> Specs[".kiro/specs/ + Steering + Hooks"]
    Cli --> Mcp["AWS MCP Servers"]
    Cli --> Aws["AWS Auth (Builder ID / IAM Identity Center)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and token latency:** Exact `kiro-cli` active seat counts, spec-to-merge accuracy, and p95 latency remain `Undisclosed` outside AWS announcements.
* **Idle RSS vs. `srx-agent`:** Combined binary/MCP subprocess memory versus Sharbh's `<40 MB` pure-Rust target remains `Unmeasured`.
* **Spec conversion overhead:** Extra prompt turns spent generating `.kiro/specs/` versus direct execution remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed-source AWS runtime:** Proprietary licensing blocks source auditing, crate reuse, or redistribution inside Sharbh's `MIT` core.
* **Cloud vendor lock-in:** Authentication, model routing, and default MCP tooling assume AWS accounts and infrastructure.
* **Migration churn:** Rebranding from Amazon Q Developer CLI to Kiro CLI plus the April 30, 2027 plugin EOS forces enterprise re-validation and workflow migrations.
* **Repository config trust:** Untrusted `.kiro/` hooks or MCP definitions execute local commands unless gated by fail-closed user trust policies.

---

## Architectural Trade-offs and Limitations

* **Proprietary binary distribution:** Unusable as a self-contained open-source ADE kernel.
* **AWS-centric cloud defaults:** Poor fit for offline `Airgap-Local` or multi-cloud open-weight workflows.
* **External subscription gate:** Requires AWS account billing or Kiro tier access for full agent quotas.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean stdio ACP interoperability combined with maintained AWS MCP tooling for AWS-heavy engineering teams.
* Structured `.kiro/specs/` workflow promotes explicit design review before coding.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop` only:** Invokes user-installed `kiro-cli` out-of-process over stdio ACP behind `srx-sandbox`, `AgentPolicyGate`, and pinned host egress allowlists — zero proprietary binaries bundled (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Native open `.kiro/specs/` import:** Clean-room parses `.kiro/specs/` EARS-style specifications directly into Sharbh's pure-Rust **Task DAG IR** so teams run spec-driven workflows offline without AWS lock-in (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Fail-closed untrusted hooks:** Blocks untrusted repo hooks and MCP configs from escalating host permissions (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on a closed-source single-cloud-vendor CLI as Sharbh's primary agent runtime.
* Never bind local spec-driven development to AWS Builder ID or IAM Identity Center accounts.
* Never auto-execute repository event hooks without explicit `Cedar` policy approval.

---

## Primary Sources

* [Kiro CLI Official Page](https://kiro.dev/cli/)
* [Kiro Documentation & ACP Guide](https://kiro.dev/docs/)
* [aws/amazon-q-developer-cli Legacy Repository](https://github.com/aws/amazon-q-developer-cli)
* [Kiro Dossier](../kiro/README.md)

---

## Cross-References

* [Kiro Dossier](../kiro/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
