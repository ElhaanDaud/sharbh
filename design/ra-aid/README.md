# RA.Aid (`ai-christianson/RA.Aid`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** *(low-maintenance/stagnant after Q1–Q2 2025)*
* **Language / Stack:** **Python** (3.12), **LangGraph**, **LangChain**, LiteLLM, Rich, GitPython
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **RA.Aid** (`ai-christianson/RA.Aid`)

---

## Core Concepts & Technical Mechanisms

* **Three-stage graph workflow:** Executes sequential **Research -> Planning -> Implementation** stages backed by LangGraph thread state, switching from Aider delegation to native direct file editing (`--use-aider` retained optionally).
* Added an **MCP** client in v0.18.4 (March 2025) alongside a basic WebUI/REST API.

---

## Architectural Trade-offs & Limitations

* **Stagnant mid-2025 Python/LangGraph stack:** Heavy dependency graph (`LangChain`, `LangGraph`, `LiteLLM`, `GitPython`) carrying `LiteLLM` supply-chain risk and low ongoing maintenance after Q2 2025.
* **Missing ACP, OS sandboxing & compaction:** Lacks native ACP server mode, verified kernel sandboxing (`Landlock`/`seccomp`/Seatbelt/microVM), prompt-cache layout ordering, and context compaction.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early Apache-2.0 demonstration of splitting coding runs into explicit *Research -> Planning -> Implementation* state-machine phases with MCP client hooks.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded because its stagnant Python/LangChain/LangGraph/LiteLLM stack lacks native ACP, OS sandboxing, and compaction, offering zero runtime advantage over active Rust/ACP designs.
* **Clean-room pure-Rust replacement:** Sharbh encodes multi-phase workflows (*Research -> Plan -> Implement -> Verify -> Refinery*) directly inside `ade-kernel`'s **Task DAG IR** with `ade-agent-worker` (`<40 MB` idle RSS), cache-safe compaction, `ade-sandbox` confinement, and `ade-oracle` blind holdout verification.

### Structural Weaknesses Sharbh Refuses to Inherit
* Stagnant Python/LangChain/LangGraph dependency chains and `LiteLLM` supply-chain exposure.
* Sequential single-thread agents lacking OS sandboxing, ACP interoperability, and context compaction.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
