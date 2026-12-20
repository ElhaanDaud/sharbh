# Contour

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [contour-terminal/contour](https://github.com/contour-terminal/contour)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** C++ (OpenGL/Qt)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Contour** (`contour-terminal/contour`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `contour-terminal/contour` | SPDX `Apache-2.0` | release `v0.8.0.9335` | stars `3,126` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **OSC 133 Semantic Shell Integration:** Parses standard semantic prompt markers emitted by shell integration scripts (generated via `contour generate integration shell <bash|zsh|fish|nushell|powershell>`):
  * `OSC 133;A`: Marks prompt start (creates a vertical line mark / jump target and initializes a new command block).
  * `OSC 133;B`: Marks end of prompt / start of editable user command input.
  * `OSC 133;C`: Marks execution start / start of command output.
  * `OSC 133;D[;<exitcode>]`: Marks command completion with optional numeric exit status (`0` success, non-zero failure).
* **Command Output Folding:** Collapses completed command blocks down to their prompt lines and expands them on demand, supporting configurable behaviors (`folding.enabled`, `show_markers`, `auto_collapse_on_new_command`, `on_jump_into_fold: expand`).
* **Gutter Status Marks & Jump Navigation:** Draws visual fold/status indicators in the terminal gutter and binds keyboard actions (`ScrollMarkUp`, `ScrollMarkDown`) and Vi-normal motions (`[m`, `]m`) to hop directly between command boundaries.
* **Persistent Sessions & Control APIs:** Includes session detach/reattach hooks and automation-friendly configuration/control paths.

---

## Architectural Trade-offs & Limitations

* **C++ / Qt / OpenGL Stack:** Built around C++, Qt windowing, and OpenGL rendering rather than a memory-safe pure-Rust workspace or modern `wgpu`/Metal/Vulkan graphics abstraction. Embedding Contour as a crate or subsystem introduces heavy C++ build and FFI maintenance friction.
* **Shell-Script Dependency:** Command blocks depend on sourcing generated shell-integration scripts in Bash/Zsh/Fish/Nushell/PowerShell; unconfigured remote hosts or raw subshells degrade to unmarked lines unless the host emits `OSC 133`.
* **No Agent Orchestration Core:** Targets interactive single-user terminal fidelity rather than parallel CoW worktrees, multi-agent task DAGs, `Cedar` policy authorization, or sandboxed tool execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Turns standard `OSC 133` (`A`/`B`/`C`/`D`) escape sequences into practical UI affordances: foldable command blocks, gutter exit-status marks, auto-collapse on new commands, and instant Vi/keyboard mark jumps (`[m`/`]m`, `ScrollMarkUp`/`ScrollMarkDown`).
* Ships ready-to-generate shell integration scripts across five major shells using the permissive Apache-2.0 license.

### How Sharbh Outperforms or Uses It
* **Pure-Rust semantic block engine:** Sharbh implements `OSC 133` (`A`/`B`/`C`/`D`) block tracking, collapsible output regions, `auto_collapse_on_new_command`, gutter exit-code indicators, and `[m`/`]m` jump navigation inside `srx-pty` + `srx-ui` (indexed by a prefix-sum/B-tree height map) with zero C++ or Qt dependencies.
* **Combined with OSC 7501 & 7577:** Beyond static command exit codes (`OSC 133;D`), Sharbh correlates each block with live `OSC 7501` agent progress/blocked states and token-authenticated `OSC 7577` resume metadata — feeding coalesced 10–15 Hz accessibility updates through `AccessKit`.
* **Graceful degradation & built-in capture:** When connecting to remote shells without `OSC 133` hooks, Sharbh's pipe/command execution helpers still record exact exit codes and bounded stdout/stderr offsets in `srx-kernel.db` so agent verification traces remain structured.
* **Unified ADE surface:** Folded command blocks sit directly beside live `git`/`jj` diffs, `ast-grep-core` diagnostics, and `VerificationEnvelope` gates inside one `<50 MB` idle daemon + `<15 MB` PTY shim architecture.

### Structural Weaknesses Sharbh Refuses to Inherit
* C++ / Qt / OpenGL runtime and packaging overhead inside a Rust workspace.
* Fragile coupling between UI folding state and a single desktop window process (Sharbh stores block markers and offsets authoritatively in `srx-pty` so folds survive UI reconnects).
* Lack of agent lifecycle telemetry (`OSC 7501`), policy gating, and OS sandboxing.
* Clean-room boundary: zero Contour C++/Qt code copied; public `OSC 133` semantics and UX patterns are reimplemented cleanly in pure Rust.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
