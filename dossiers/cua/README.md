# Cua

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** `https://github.com/trycua/cua` (Python/TypeScript SDKs, `Lume` CLI, `Cua Driver`, `Cua Bench`)
* **Access & License:** **MIT**
* **Language / Stack:** **Swift** (`Lume` on Apple Silicon), **Python / TypeScript** SDKs, and cross-OS **MCP** drivers
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trycua/cua` | SPDX `MIT` | release `cua-spaces-v0.42.0` | stars `36,461` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Lume` creates, boots, and manages local macOS and Linux VMs on Apple Silicon. |
| **TUI** | None | No native terminal dashboard exists. |
| **Desktop GUI** | Full | Cua Spaces gives a desktop app for shared human-agent sessions and separate cursors. |
| **IDE** | None | No integrated code editor or LSP client exists. |
| **Web** | Partial | Cua Cloud offers browser-hosted remote VM access outside local self-hosted runs. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Apple Silicon VMs:** `Lume` runs macOS and Linux guest VMs at near-native speed through Apple virtualization APIs.
* **Cross-OS driver:** `Cua Driver` inspects and operates native apps on macOS, Windows, and Linux through `MCP` and SDKs.
* **Separate cursors:** Cua Spaces supports multiplayer sessions where human and agent cursors share one desktop.
* **Session teleport:** Users move signed-in desktop apps from the host into an isolated agent Space.
* **Benchmark suite:** `Cua Bench` defines computer-use tasks and exports execution traces for agent checks.

---

## Architectural Trade-offs and Limitations

* **Heavy GUI VM cost:** Full macOS and Linux desktop VMs consume gigabytes of RAM and disk compared to CLI sandboxes.
* **Host credential risk:** Session teleport moves authenticated cookies and app state into agent environments, which raises blast radius.
* **Apple Silicon focus:** `Lume` targets macOS Apple Silicon hosts and excludes Linux or Windows hosts for macOS guests.
* **Multi-language stack:** Swift, Python, and TypeScript components increase maintenance cost relative to a pure-Rust core.

---

## How Sharbh Surpasses or Uses This

### What Makes Cua Effective Today

* Provides clean VM management (`Lume`) for isolated macOS and Linux GUI test runs on Apple Silicon.
* Decouples native app control (`Cua Driver`) from the user physical pointer and keyboard.
* Supplies reproducible desktop task benchmarks (`Cua Bench`) under the permissive `MIT` license.

### How Sharbh Uses It as Interop

* **Optional GUI VM target:** `srx-cua` calls `Lume` or `Cua Driver` only when tasks need real desktop GUI tests.
* **Fail-closed cookie boundary:** Sharbh forbids automatic session teleport of signed-in host apps without explicit per-app user approval.
* **Zero core VM bloat:** Sharbh keeps `srxd` lightweight and launches full GUI VMs strictly as disposable `Interop` workers.
* **Unified audit trail:** Every GUI action and screenshot links back to the task receipt inside `srx-review`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Default teleport of live host browser cookies and signed-in desktop sessions into agent VMs.
* Multi-gigabyte GUI VM overhead for ordinary code edit and test loops.
* Fragmented Swift, Python, and TypeScript runtimes inside the core ADE daemon.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
