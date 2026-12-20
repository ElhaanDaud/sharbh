# dagger/container-use

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/container-use](https://github.com/dagger/container-use)
* **Access & License:** **Apache-2.0** *(archived read-only upstream on December 3, 2026)*
* **Language / Stack:** Go CLI / MCP `stdio` server wrapping Dagger Engine + Git worktrees
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`dagger/container-use`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/container-use` | SPDX `Apache-2.0` | release `v0.4.2` | stars `4,121` | pushed `2026-12-07` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`dagger/container-use` paired each coding agent session with an isolated Dagger container and a dedicated Git branch/worktree over an MCP `stdio` interface, allowing concurrent agents to build and test without colliding in a shared working directory.

---

## Architectural Trade-offs & Limitations

* **Archived Read-Only (December 3, 2026):** Upstream maintainers archived the repository and moved native agent/LLM environment isolation directly inside `dagger/dagger` (`dag.LLM().WithEnv(...)`). There are no ongoing security patches or compatibility updates.
* **Container VM Overhead:** Wrapping every local coding agent session in a Dagger/BuildKit container imposed Docker VM setup friction and memory overhead on macOS/Linux hosts relative to native CoW worktrees + OS sandboxing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically validated a clean two-part isolation pattern: binding each concurrent coding agent to its own Git branch/worktree and isolated execution environment behind a minimal MCP contract.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Archived upstream on December 3, 2026, making it unsuitable as a maintained dependency or recommended default runtime.
* **No direct integration or bundling:** Sharbh excludes `dagger/container-use` from its Cargo graph, release archives, and default workflows. Workspaces needing container-based DAG execution should use active `dagger/dagger` (`Interop`) instead.
* **Native pure-Rust replacement:** Sharbh implements the underlying per-agent worktree + sandboxed environment concept directly inside `srx-vcs` (APFS `clonefile`/Linux `FICLONE` CoW worktrees) and `srx-kernel` (`Landlock`/microVM disposable workers) without requiring Docker, Go, or an archived MCP wrapper.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unmaintained, archived upstream dependencies carrying silent CVE and compatibility rot.
* Mandatory Docker/BuildKit VM overhead for every routine agent worktree edit.
* Separate Go wrapper processes duplicating worktree management that belongs natively in `srx-vcs`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
