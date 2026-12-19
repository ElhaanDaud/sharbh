# Continue

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Apache-2.0** *(discontinued / read-only following acquisition by Cursor / Anysphere in June 2026)*
* **Language / Stack:** TypeScript VS Code / JetBrains extension + CLI; YAML configuration layer
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Continue**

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
* **First-party Rust replacement:** Sharbh models declarative provider/local-runtime configuration natively inside `.ade/` and `ade-llm-worker` (`mistral.rs`, Candle, `mlx-lm`, Ollama, `llama-server`, BYOK) under `Cedar` egress policy control.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on discontinued, acquisition-frozen extension repositories.
* Extension-host coupling that prevents unified PTY, worktree DAG, sandbox, and editor state.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
