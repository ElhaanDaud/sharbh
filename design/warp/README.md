# Warp

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary**
* **Language / Stack:** Rust, `warpui`, `wgpu`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Warp** (`warpdotdev/warp`)

---

## Core Concepts & Technical Mechanisms

* **Block-Structured Command Output:** Groups each shell command, its prompt metadata, and its stdout/stderr stream into a discrete visual block rather than a flat line buffer. Blocks support collapsing, filtering, hiding, copying, and bookmarking without disturbing adjacent command output.
* **`SumTree` Height Index (`BlockHeightItem`):** Stores per-block pixel/row heights inside a persistent balanced prefix-sum tree (`SumTree` over `BlockHeightItem` entries). Scrollbar geometry, viewport hit-testing, and cumulative vertical offsets resolve in `O(log n)` time even when blocks dynamically collapse, expand, or hide.
* **Cross-Platform GPU UI Framework (`warpui` / `warpui_core`):** Renders both terminal grids and application chrome inside one unified Rust binary across macOS, Linux, and Windows using `wgpu` (Vulkan/OpenGL on Linux, DX12/Vulkan/OpenGL on Windows; transitioning from direct Metal to `wgpu` on macOS).
* **Integrated Agent & Workflow Surfaces:** Embeds prompt-attached agent controls, command completion menus, and shared workflow palettes directly inside the terminal frame rather than spawning an external browser or wrapper window.
* **Cloud Agent & Sync Tier:** Pairs the desktop client with hosted services (Warp AI, `Oz` cloud agent orchestration, Warp Drive shared notebooks/workflows, and account sync).

### Surfaces and Unofficial / Power-User Variations
* **Rust GPU Desktop GUI:** Provides the interactive block terminal on macOS, Linux, and Windows.
* **`warp` standalone CLI:** Runs the Warp agent inside Ghostty, iTerm2, and VS Code terminals with directory and REPL state.
* **`oz` headless CLI:** Executes cloud and CI agents through `WARP_API_KEY` on CI pipelines, virtual machines, Codespaces, and remote servers.

---

## Architectural Trade-offs & Limitations

* **Split & Asymmetric Licensing:** Only `warpui` and `warpui_core` carry MIT terms following the April 2026 open-source release (a line-by-line audit of non-`warpui` crates for secondary MIT overrides has not been completed). The remainder of the client repository is **AGPL-3.0**, and backend services (`Oz`, Warp AI, Warp Drive, accounts/billing) remain **Proprietary**.
* **Hosted Backend Dependency:** Cloud agent execution, cross-device workflow sync, and hosted AI inference require user accounts and route source context through proprietary servers rather than local-first storage.
* **GPU Driver Portability Friction:** Relying on `wgpu` across diverse Linux and Windows graphics stacks introduces driver-specific rendering failures that periodically require manual `WGPU_BACKEND` environment overrides.
* **Single-Surface Coupling:** The client optimizes for interactive command blocks and hosted agent prompts, omitting a native code editor (`ropey` + Tree-sitter), headless persistent multiplexer daemon surviving client upgrades, local worktree DAG orchestrator, and formally verified sandbox/policy layer.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Treats command output as structured, collapsible blocks indexed by a `SumTree` over `BlockHeightItem` heights, giving `O(log n)` viewport scrolling and filtering over long shell histories.
* Ships a single native Rust GPU binary across macOS, Linux, and Windows without Electron or webview overhead.
* Integrates agent prompt input directly beside terminal blocks instead of relegating AI output to a disconnected chat window.

### How Sharbh Outperforms or Uses It
* **Clean-room block engine in pure Rust:** Sharbh independently implements a prefix-sum/B-tree block-height index inside `srx-ui` backed by `OSC 133` (`A`/`B`/`C`/`D`) prompt markers, `OSC 7501` agent status updates, and `OSC 7577` resume records emitted from `srx-pty`. Command blocks work over local shells and SSH without requiring a proprietary shell daemon or account login.
* **Local-first kernel and crash isolation:** Unlike Warp's coupled client binary, Sharbh separates `srx-pty` (`<15 MB` base RSS, surviving UI/daemon restarts with N-1 `proto_minor` skew) from `srxd` (`<50 MB` idle RSS) and runs LLM routing inside lazy `srx-llm` processes supporting offline local weights (`mistral.rs`, `llama-server`, `mlx-lm`) alongside remote APIs.
* **Unified ADE scope:** Blocks live in the same workspace as the in-process `ropey` + Tree-sitter editor, copy-on-write worktree DAG, Refinery sequential merge queue, `ast-grep-core` structural checks, and `VerificationEnvelope` holdout gates.
* **Security & authorization:** Every shell/agent action passes through Z3-analyzable `Cedar` policies, OS-level isolation (`Landlock`/seccomp on Linux, Tier 1 microVMs where available, Seatbelt Tier 2 best-effort on native macOS), and a host credential-injecting egress proxy — enforcing offline `Airgap-Local` operation without mandatory cloud accounts.
* **Strict license hygiene:** Sharbh's core remains `MIT OR Apache-2.0`. Neither AGPL-3.0 Warp client crates nor proprietary backend protocols are linked or copied.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory cloud accounts or proprietary backend routing for agent orchestration (`Oz`), workflow sync (Warp Drive), or AI features.
* AGPL-3.0 copyleft license obligations inside a permissive ADE workspace.
* Terminal-only architecture lacking crash-isolated daemon persistence, local multi-agent worktree orchestration, and fail-closed `Cedar` policy enforcement.
* Clean-room boundary: Sharbh copies zero AGPL-3.0 source code, prompts, templates, or verbatim schemas.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
