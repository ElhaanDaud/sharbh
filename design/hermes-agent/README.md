# Hermes Agent

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/NousResearch/hermes-agent` (`274,670` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **MIT** (verified via GitHub `/license` API; flagged `NOASSERTION` by classifier)
* **Language / Stack:** **Python** agent harness, persistent cross-session memory, auto-generated skill documents
* **Sharbh Verdict:** **Supersede**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary local harness for interactive runs, sessions, and skill execution. |
| **TUI** | Partial | Terminal interaction through the Python CLI loop and companion layers such as `oh-my-hermes`. |
| **Desktop GUI** | None | No native first-party GPU desktop client in this repository. |
| **IDE** | None | No first-party VS Code or JetBrains plugin. |
| **Web** | Partial | Optional web/chat integrations via ecosystem wrappers. |
| **Mobile** | None | No native mobile app; reached via third-party messaging bridges. |
| **Tablet** | None | No native tablet interface. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Persistent cross-session memory:** Stores learned facts and task context across runs instead of resetting every session.
* **Auto-generated skill documents:** Distills repeated task procedures into reusable skill files for future turns.
* **Self-improving loop:** Feeds prior execution outcomes back into subsequent harness prompts and skill records.
* **Ecosystem substrate:** Serves as the base runtime for parallel lane orchestrators such as `oh-my-hermes`.

---

## Architectural Trade-offs and Limitations

* **Python runtime overhead:** Depends on a Python interpreter and package ecosystem rather than a compact pure-Rust binary.
* **Unbounded prompt growth risk:** Auto-generated skill and memory records inflate idle token budgets unless pruned strictly.
* **Unverified skill poisoning risk:** Self-written skill documents can store tainted instructions if written without trust ranking.
* **No OS sandbox or `Cedar` core:** Lacks default-deny `Cedar` policies, disposable microVM/OS workers, and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Hermes Agent Effective Today

* Wide adoption (`274,670` stars) built around practical cross-session memory persistence.
* Turns repeated engineering procedures into reusable skill documents automatically.
* Clean `MIT` licensing enables broad ecosystem layering.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Trust-ranked memory (`srx-agent` / `srx-dream`):** Tags every learned rule with `TrustRank` (`UserGlobal`, `RepoUnverified`, `ToolOutput`) and blocks tainted writes via `Invariant 3c`.
* **Token-capped Zone 0:** Keeps base prompts under `1,000` tokens with `<= 8` inline skill stubs instead of loading every skill document.
* **Native Rust kernel:** `srxd` (`<50 MB` idle RSS) manages sessions, worktrees, and skills without a Python runtime.
* **Blind verification:** `srx-verify` and `srx-oracle` validate outcomes before promoting any learned heuristic.

### Structural Weaknesses Sharbh Refuses to Inherit

* Untrusted auto-written skill files that execute with ambient operator privileges.
* Python interpreter startup cost and unmanaged transitive dependencies.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Hermes Agent.

---

## Cross-References

* [oh-my-hermes Dossier](../oh-my-hermes/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
