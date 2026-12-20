# GitHub Copilot CLI (`github/copilot-cli`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [github/copilot-cli](https://github.com/github/copilot-cli)
* **Access & License:** **Proprietary**
* **Language / Stack:** Node.js / standalone binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot CLI** (`github/copilot-cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/copilot-cli` | SPDX `NOASSERTION` | release `v1.0.129` | stars `11,598` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* Terminal-based, worktree-aware coding agent integrated with GitHub Copilot subscriptions, repositories, and PR workflows.

### Surface Audit

| Surface | Status | Notes |
| :--- | :--- | :--- |
| **CLI** | Supported | Official `github/copilot-cli` terminal agent in local Git worktrees. |
| **TUI** | Supported | Interactive terminal prompt, diff view, and approval controls. |
| **Desktop GUI** | Absent | No standalone desktop app for Copilot CLI. |
| **IDE** | Separate | VS Code, JetBrains, Xcode, and Visual Studio use Copilot extensions. |
| **Web** | Separate | GitHub web offers Copilot Agent HQ cloud tasks. |
| **Mobile** | Separate | GitHub Mobile exposes cloud task review, not local CLI. |
| **Tablet** | Absent | No dedicated tablet client exists for Copilot CLI. |
| **TV** | Absent | No TV client exists. |

---

## Architectural Trade-offs & Limitations

* **Closed-source & GitHub subscription lock-in:** Requires paid Copilot authentication and GitHub-hosted cloud endpoints; zero reusable crates or offline local-model execution.
* **External runtime dependency:** Runs as a closed binary/Node.js tool outside Sharbh's immutable `Cedar` policy and `srx-oracle` holdout boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Familiar terminal workflow for developers already paying for GitHub Copilot seats and working inside GitHub-hosted repositories.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process behind `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy for users bringing existing Copilot subscriptions.
* **Offline-capable pure-Rust primary runtime:** Sharbh delivers CoW worktree execution, Task DAG IR orchestration, local LLM routing (`srx-llm`), and sequential **Refinery** merges with zero Copilot seat or cloud dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source vendor binary requiring cloud seat billing for core local terminal coding tasks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 4, 19)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [GitHub Agentic Workflows (`gh-aw`)](../gh-aw/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
