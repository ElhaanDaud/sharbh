# Continue

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [continuedev/continue](https://github.com/continuedev/continue)
* **Access & License:** **Apache-2.0** *(discontinued / read-only following acquisition by Cursor / Anysphere in June 2026)*
* **Language / Stack:** TypeScript VS Code / JetBrains extension + CLI; YAML configuration layer
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Continue**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `continuedev/continue` | SPDX `Apache-2.0` | release `v2.0.0-vscode` | stars `36,699` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Continue popularized bring-your-own-LLM (BYOL) autocomplete and chat across VS Code and JetBrains IDEs.

* **YAML Model & Context Config:** Declarative YAML definitions let teams configure cloud providers, local runtimes (Ollama, `llama.cpp`), context providers, and MCP tools consistently across developers.
* **Final Pre-Archive Cleanup:** Final releases around `2.0.0-vscode` stripped hosted telemetry and authentication dependencies before the repository became read-only post-acquisition.

---

## Architectural Trade-offs & Limitations

* **Archived post-acquisition:** Acquired by Cursor (Anysphere) in June 2026; upstream maintenance stopped.
* **IDE-extension lock-in:** Coupled to external VS Code/JetBrains extension hosts with no standalone native editor core, persistent daemon, or OS sandbox.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early standardizer of BYOL YAML configuration, local inference routing (`Ollama`, `llama.cpp`), and IDE-agnostic MCP wiring.

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified` as a dependency:** Sharbh does not depend on the archived post-acquisition TypeScript extension.
* **First-party Rust replacement:** Sharbh models declarative provider/local-runtime configuration natively inside `.srx/` and `srx-llm` (`mistral.rs`, Candle, `mlx-lm`, Ollama, `llama-server`, BYOK) under `Cedar` egress policy control.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on discontinued, acquisition-frozen extension repositories.
* Extension-host coupling that prevents unified PTY, worktree DAG, sandbox, and editor state.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
