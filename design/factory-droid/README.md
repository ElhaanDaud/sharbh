# Factory Droid (`droid`, Factory AI)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Factory Droid](https://factory.ai)
* **Access & License:** **Proprietary** commercial software (Free/BYOK, Pro, Enterprise tiers; distinct from Factory SaaS cloud platform)
* **Language / Stack:** Standalone CLI binary packaged via **Bun Single Executable Application (SEA)** (Linux requires `glibc`; Alpine/musl unsupported)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Factory Droid**

---

## Core Concepts & Technical Mechanisms

* **Tiered autonomy flags (`--auto`):** Interactive TUI (`droid`) and headless CI runner (`droid exec`) enforce read-only defaults with explicit autonomy tiers: `--auto low` (edits), `--auto medium` (install/build/test/local commit), and `--auto high` (push/deploy).
* **MCP scoping, Custom Droids, hooks & ACP:** Supports `AGENTS.md`, Markdown-defined scoped subagents (**Custom Droids**), lifecycle hooks (`SessionStart`, `SubagentStop`, `compact`), native **MCP** (`~/.factory/mcp.json`) with headless tool allowlisting (`--only-tools`), and **ACP** output (`droid exec --output-format acp` or community `droid-acp`).

---

## Architectural Trade-offs & Limitations

* **Closed source & `FACTORY_API_KEY` headless auth:** Proprietary binary prevents source auditing; headless CI automation requires Factory API authentication.
* **Bun SEA `glibc`-only Linux binary:** Excludes musl/Alpine containers and retains Bun runtime overhead; underlying OS kernel sandbox primitives (`Landlock`/`bwrap`/Seatbelt) are not publicly verified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear, scriptable `--auto low|medium|high` autonomy tiers paired with `--only-tools` headless MCP scoping and native `AGENTS.md` + ACP support.

### How Sharbh Outperforms or Uses It
* **Optional external CLI `Interop` only:** Invoked out of process via `droid exec --output-format acp` (or `droid-acp`) behind `srx-sandbox` and `AgentPolicyGate` — never bundled into Sharbh.
* **Compiled `Cedar` autonomy axes:** Replaces flag-based `--auto` hints with Z3-analyzable `Cedar` policies crossing `Autonomy Mode` (`Manual | Pair/XP | Supervised Wave | Dark Factory`) × `Sandbox Tier` × `Egress Tier` plus hard OS-level confinement across both glibc and musl Linux targets.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, glibc-only Bun SEA executables requiring vendor API keys for headless runs.
* CLI flag autonomy levels unbacked by verified OS kernel sandboxing or non-rewindable circuit breakers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 5, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
