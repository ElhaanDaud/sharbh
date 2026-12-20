# Anthropic Computer Use / OpenAI CUA

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Anthropic Computer Use](https://docs.anthropic.com/en/docs/agents-and-tools/computer-use) | [OpenAI CUA Sample](https://github.com/openai/openai-cua-sample-app) | [Claude Quickstarts](https://github.com/anthropics/claude-quickstarts)
* **Access & License:** Sample demos **MIT** (`anthropics/claude-quickstarts`, `openai/openai-cua-sample-app`); underlying frontier models, APIs, and hosted execution **Proprietary**
* **Language / Stack:** **Python** reference loops, Docker / X11 / VNC or Playwright browser containers, and cloud vision-action APIs (OpenAI Responses API, Anthropic Messages API)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Anthropic Computer Use / OpenAI CUA**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `Anthropic Computer Use + OpenAI CUA (Responses API) + retired Project Mariner` | sample demos `MIT` / APIs `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python sample scripts launch headless Docker/X11 or Playwright action loops. |
| **TUI** | None | Visual GUI automation requires screenshot streams rather than terminal buffers. |
| **Desktop GUI** | Indirect | Operates arbitrary target desktop GUIs inside isolated X11/VNC containers. |
| **IDE** | Indirect | Embedded as tool loops inside broader IDE or agent harnesses (such as Claude Code). |
| **Web** | Full | Primary OpenAI CUA / Operator lineage targets browser DOM and screenshot automation. |
| **Mobile** | None | No official native mobile host control loop ships in core samples. |
| **Tablet** | None | Not supported as a primary target. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Consolidated vendor products:** Standalone early demos evolved into native API primitives (OpenAI folded early Operator capabilities into the `Responses API`; Google discontinued standalone **Project Mariner** in favor of Chrome/Gemini native tasks).
* **Containerized X11/VNC harness:** Anthropic's `computer-use-demo` runs Xvfb, window manager, and noVNC inside Docker so mouse/keyboard actions stay confined from the host desktop.
* **Action-space primitives:** Both loops emit normalized pixel coordinates (`click`, `double_click`, `drag`, `scroll`, `type`, `key`) paired with post-action screenshot feedback.
* **Zoom / high-res cropping:** Modern Anthropic tool revisions support zooming into dense UI regions to read tiny text and icons accurately.

---

## Core Concepts and Technical Mechanisms

* **Screenshot-reason-act loop:** Captures a PNG framebuffer, sends it to a vision-capable model, executes one mouse or keyboard command, and captures a fresh screenshot to verify state.
* **Reinforcement-learning GUI grounding:** Trains frontier models explicitly on pixel-to-widget alignment across OS desktops and multi-tab browsers.
* **Human-in-the-loop (HITL) safety gates:** Pauses execution before sensitive flows (payments, logins, destructive deletes) to request explicit confirmation.
* **Provider-bound API schema:** Couples tool signatures and image scaling math directly to Anthropic or OpenAI cloud endpoints.

```mermaid
flowchart LR
    Screen["X11 / VNC / Browser Screenshot"] --> Model["Cloud Vision-Action API"]
    Model --> Gate["HITL / Domain Safety Check"]
    Gate --> Action["Click / Drag / Type / Key Action"]
    Action --> Sandbox["Docker / Playwright Sandbox"]
    Sandbox --> Screen
```

---

## Empirical Metrics and Benchmarks

* **OSWorld progression:** Early 2024 baseline lab scores sat around `15-22%`; subsequent frontier RL iterations raised complex multi-app completion substantially, though exact December 2026 scores vary by harness and scaffold (`Unmeasured` inside Sharbh CI).
* **Action-step latency:** Full screenshot upload plus cloud reasoning round-trips take seconds per click compared to millisecond accessibility-tree or CDP commands (`Unmeasured`).
* **Token cost per task:** Sending high-resolution screenshots every step burns orders of magnitude more tokens than structured DOM or `AccessKit` queries (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via pixels:** Malicious text embedded on untrusted web pages or documents steers GUI agents into clicking unintended buttons or leaking data.
* **Host mouse/keyboard blast radius:** Running CUA loops outside strict containers exposes every open app, password manager, and terminal on the user's machine.
* **High latency and brittle pixel targeting:** Window resizing, DPI scaling, font changes, and dynamic JS popups break coordinate-based actions silently.
* **Screenshot data egress:** Capturing and uploading full desktop frames transmits unrelated notifications, tabs, and secrets to cloud model providers.
* **Standalone product churn:** Discontinuations such as Google Project Mariner penalize teams building directly on proprietary single-vendor browser wrappers.

---

## Architectural Trade-offs and Limitations

* **Pixel-first instead of accessibility-first:** Ignores structured `AccessKit` (`NSAccessibility` / `AT-SPI`) and CDP trees whenever structured APIs are available.
* **Vendor cloud dependency:** Proprietary vision-action APIs exclude offline `Airgap-Local` workflows.
* **Python/Docker sample weight:** Reference harnesses add heavy container and Python overhead unsuitable for a lean native Rust ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Operates legacy desktop apps and canvas UIs that lack APIs, CLIs, or MCP servers.
* Establishes clear safety patterns combining container isolation with human confirmation checkpoints before irreversible actions.

### How Sharbh Outperforms or Uses It

* **Structured-first, vision-fallback (`srx-verify` / `srx-browser`):** Prefers CLI, MCP, CDP, and `AccessKit` semantic trees first (sub-second, low-token), escalating to screenshot GUI grounding only when structured trees fail (`ADR-0001`, `ADR-0002`, `FF-QA-001`).
* **Tiered sandbox confinement:** Runs GUI automation strictly inside Tier 1 microVMs or isolated browser profiles with host egress proxies and redacted screenshot capture (`ADR-0004`, `ADR-0006`).
* **Deterministic `TrustRank` + `Cedar` gates:** Tags all screen text and DOM content as untrusted data and enforces mandatory confirmation before logins, shell escalations, or external writes (`ADR-0005`, `ADR-0007`).
* **Provider-neutral runtime:** Works across local vision models (`srx-llm`) or any BYOK API inside pure Rust (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never run uncontained screenshot-to-mouse loops directly against the user's live primary desktop.
* Never upload unredacted full-screen captures containing unrelated apps or secrets to cloud APIs by default.
* Never use slow, expensive pixel clicking where `AccessKit`, CDP, or CLI APIs already exist.

---

## Primary Sources

* [Anthropic Computer Use Documentation](https://docs.anthropic.com/en/docs/agents-and-tools/computer-use)
* [anthropics/claude-quickstarts (`computer-use-demo`)](https://github.com/anthropics/claude-quickstarts)
* [OpenAI CUA Sample App](https://github.com/openai/openai-cua-sample-app)
* [OpenAI Operator / CUA Overview](https://openai.com/index/introducing-operator/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [AccessKit Dossier](../accesskit/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
