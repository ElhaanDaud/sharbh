# Factory SaaS

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Factory](https://factory.ai)
* **Access & License:** **Proprietary** SaaS (`factory.com`, formerly `factory.ai`; Pro $20/mo, Plus $100/mo, Max $200/mo, Teams/Enterprise) *(distinct from Factory Droid CLI in Section 4)*
* **Language / Stack:** Proprietary Droid 1.0 harness, CLI, desktop apps, TypeScript SDK, managed cloud environments ("Droid Computers" on Plus+) *(internal runtime language unverified)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Factory SaaS**

---

## Core Concepts & Technical Mechanisms

Factory SaaS packages specialized autonomous software-engineering "droids" running inside managed cloud environments integrated with team chat, issue trackers, and CI pipelines.

* **Model-Independent Routing ("Droid Core Pool"):** Automatically routes tasks across frontier models and open-weight fallback pools with Zero Data Retention (ZDR) enterprise options.
* **Script-Mode Tool Calling:** Replaces fragile turn-by-turn text/JSON tool loops with structured programmatic script execution against a typed API layer.
* **Markdown-Defined Custom Subagents:** Encodes repository rules, checks, and domain checklists as Markdown specs triggered from Slack, Jira, Linear, or CI events.

---

## Architectural Trade-offs & Limitations

* **Closed-source SaaS & rolling rate limits:** Proprietary harness and subscription tiers lock teams into Factory's hosted control plane and "Droid Computers" infrastructure.
* **No local open sandbox runtime:** Does not offer a permissive `MIT OR Apache-2.0` self-hostable local execution kernel.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Script-mode programmatic tool calling reduces token overhead and parsing errors compared to verbose turn-by-turn JSON round-trips.
* Markdown-defined subagents keep domain playbooks readable and Git-versioned alongside code.
* Model-independent fallback pools prevent single-vendor outage stalls.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust `srx-agent`:** Sharbh clean-room delivers multi-agent workflows natively via Task DAG IR waves, `SKILL.md` Markdown subagent/playbook directories (CAS-pinned + `sigstore`-verified), and sandboxed **Programmatic Tool Calling (PTC)** (`psychoscript` / `WASI 0.3` with zero ambient OS access).
* **Local-first model fallback & optional cluster burst:** `srx-llm` routes across local open-weight models and BYOK cloud fallbacks under Resource Lease Broker limits, bursting to optional `srx-cluster` (`k3s`/`kind`/`Argo`/`kagent` CRDs) only when configured—with zero SaaS subscription lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary hosted droid control planes and rolling subscription rate limits.
* Copying closed Factory harness internals, prompts, or SaaS schemas.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
