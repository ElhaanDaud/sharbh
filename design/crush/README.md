# Crush (`charmbracelet/crush`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [charmbracelet/crush](https://github.com/charmbracelet/crush)
* **Access & License:** **Source-available, NOT OSI open source** — **FSL-1.1-MIT** *(Functional Source License 1.1; converts each release to MIT 2 years after release; prohibits competing commercial products/services)*
* **Language / Stack:** **Go** (single binary; Bubble Tea, Bubbles, Lip Gloss, Glamour); continuation of the archived original Go `opencode-ai/opencode` repository (mid-2025 transition to Charm)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crush** (`charmbracelet/crush`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `charmbracelet/crush` | SPDX `NOASSERTION` | release `v1.1.0` | stars `29,787` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Reactive Go TUI & granular prompts:** Multi-session terminal UI with interactive edit/shell permission prompts (overridable via `--yolo`/allowlists).
* **MCP + push Channels, LSP & `SKILL.md`:** Supports MCP (`stdio`, HTTP, SSE, OAuth, Docker MCP Catalog) plus experimental push **Channels** delivering MCP/webhook events into active sessions, integrated **LSP** clients, and `SKILL.md` Agent Skills packages.
* **No native ACP support:** Open upstream feature requests (`#990`, `#2091`) track unimplemented server and client ACP roles.

---

## Architectural Trade-offs & Limitations

* **Incompatible FSL-1.1-MIT license:** Competing-use restriction fails Sharbh's immediate permissive `MIT` redistribution allowlist and prohibits embedding or adapting Crush code for 2 years post-release.
* **No native ACP server mode & Go binary mismatch:** Lacks stdio ACP framing for clean external attachment and relies on Go rather than linkable pure-Rust crates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Polished Go Bubble Tea terminal UX combining real-time LSP context, MCP OAuth/Catalog support, experimental push Channels, and `SKILL.md` packages.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, and interop list due to non-OSI **FSL-1.1-MIT** restrictions and lack of native ACP support.
* **Clean-room pure-Rust replacement:** Sharbh delivers `Ratatui` TUI + GPU desktop surfaces, native **MCP** (`rmcp`), **ACP**, `SKILL.md` discovery stubs, LRU-bounded LSP tooling (`srx-index`), and `srx-kernel` push `EventBus` channels natively under `MIT OR Apache-2.0` with OS-level `srx-sandbox` confinement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Source-available non-compete licensing (**FSL-1.1-MIT**) blocking permissive open redistribution.
* Interactive-only permission prompts unbacked by `Landlock`/`seccomp`/microVM confinement or native ACP interoperability.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
