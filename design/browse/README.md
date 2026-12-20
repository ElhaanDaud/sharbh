# `anomalyco/browse`

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [anomalyco/browse](https://github.com/anomalyco/browse)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Local **MCP server / CLI relay** + Playwright execution + **Chromium-family browser extension**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`anomalyco/browse`** (`anomalyco/browse`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/browse` | SPDX `MIT` | release `v0.5.1` | stars `1,544` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`anomalyco/browse` bridges coding agents to a user's **real, everyday Chromium-family browser** (Chrome, Edge, Brave, Arc) through an explicit extension-mediated local relay:

* **Extension-mediated real sessions:** Avoids re-authenticating inside sterile headless browsers by acting through tabs inside the user's authenticated profile only where permitted by the extension.
* **Background "Agents" tab groups:** Executes agent navigation, accessibility-tree snapshots, form fills, screenshots, recordings, and HAR network capture inside collapsed background tab groups.
* **Explicit tab lending & human handoff:** Users explicitly lend a single tab via the toolbar icon (and can reclaim it immediately). On logins, 2FA prompts, passkeys, or payment gates, the relay pauses, returns control to the human, and resumes after confirmation.

---

## Architectural Trade-offs & Limitations

* **High ambient-auth blast radius:** Driving a developer's real browser profile exposes authenticated SaaS cookies, internal admin consoles, and SSO sessions to indirect prompt injection from malicious web pages unless strictly gated.
* **Chromium extension coupling:** Requires installing and maintaining a browser extension; not usable in headless CI pipelines (where `Playwright MCP` with an ephemeral profile fits better).
* **Resource contention:** Long-lived Chromium tabs, video recording, and HAR capture compete with builds and local LLM inference for unified memory.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves real-world authenticated QA and docs/dashboard debugging cleanly via explicit tab lending and human-in-the-loop pause/resume on auth/2FA/passkeys.
* MIT license and standard MCP server surface make it easy to treat as an isolated external runner.

### How Sharbh Outperforms or Uses It
* **Opt-in external `Interop` runner (never default):**
  * **Ephemeral profile remains default:** Sharbh uses `Playwright MCP` with isolated, throwaway profiles for routine verification and E2E testing. `anomalyco/browse` activates only when a user explicitly enables real-browser tab lending.
  * **Strict `Cedar` + `AgentPolicyGate` gating:** Tab-lending sessions require explicit per-task confirmation, tag all scraped DOM/network/HAR payloads with low **`TrustRank`**, and forbid agent outputs derived from web tabs from silently triggering mutating shell commands or secret reads without human review.
  * **Egress & Resource Lease Broker tracking:** Logs active browser runner memory under Sharbh's Resource Lease Broker and never passes raw host API keys or `srxd` sockets into the relay process.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never defaults autonomous coding agents to a user's authenticated primary browser profile.
* Never bundles Chromium or browser extensions inside Sharbh's core `MIT` Rust workspace.
* Never bypasses human confirmation on login, 2FA, passkey, or payment walls.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
