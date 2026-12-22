# Cosine (Genie / Lumen / `CosineAI/cli`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [CosineAI/cli](https://github.com/CosineAI/cli)
* **Access & License:** **Proprietary** commercial software (closed-source `cos` CLI, desktop app, cloud platform, and custom **Lumen** / **Genie** models)
* **Language / Stack:** Closed proprietary CLI / Desktop / Cloud stack
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Cosine** (`CosineAI/cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CosineAI/cli` | release `latest` | stars `0` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Closed-source `cos` terminal agent with `Plan`, `Auto`, and `Swarm` modes. |
| **TUI** | Partial | Interactive terminal session interface inside proprietary `cos`. |
| **Desktop GUI** | Partial | Closed desktop application tied to Cosine cloud/enterprise accounts. |
| **IDE** | None | Operates primarily outside VS Code/JetBrains; uses `AGENTS.md` and `git`. |
| **Web** | Partial | Hosted workspace and cloud sandbox platform (`cosine.sh`). |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels:** Homebrew tap `CosineAI/tap/cos`, Windows `winget`, and Linux shell bootstrapper (`cosine.sh/install`).
* **Mode & model controls:** Switches between `Plan`, `Auto`, and `Swarm` execution modes and overrides between `Lumen` tiers or third-party provider keys.
* **Community wrappers:** Public GitHub mirror `CosineAI/cli` carries `0` stars and minimal source transparency; no major open-source wrapper ecosystem exists.

---

## Core Concepts & Technical Mechanisms

Cosine pairs custom fine-tuned software-engineering models (`Lumen`, evolved from `Genie`) with a closed-source terminal coding CLI (`cos`), desktop client, and enterprise air-gapped deployment offering.

* **Three autonomous execution modes:** Switches `cos` between `Plan` (read-only architecture mapping), `Auto` (autonomous code edits), and `Swarm` (parallel subagent orchestration).
* **`Lumen Scout` model:** Handles lightweight codebase mapping, utility queries, and retrieval steps to reduce flagship inference cost.
* **`Lumen Outpost` model:** Serves as Cosine's flagship coding model tuned for patches and legacy languages including `COBOL`, `ABAP`, `Fortran`, and `Verilog`.
* **`Lumen Sovereign` model:** Targets regulated defense, finance, and government teams with private localized deployment options.
* **Model-agnostic routing layer:** Routes requests through third-party frontier models (`Claude`, `GPT`, `Gemini`, `Kimi`) via credit multipliers or personal `BYOK` credentials.
* **`MCP` compiler-grade tooling:** Connects external `MCP` servers for symbol resolution, type diagnostics, and exact file/line references plus browser/computer-use drivers.
* **`Git` commit checkpointing:** Saves every agent edit as a local `git` commit automatically so developers roll back faulty steps immediately.
* **Persistent project memory:** Stores repository conventions and session rules inside `AGENTS.md` alongside persistent session history.
* **Cross-platform binary install:** Distributes `cos` via Homebrew (`brew install CosineAI/tap/cos`), `winget`, and a shell installer (`https://cosine.sh/install`).
* **Air-gapped enterprise tier:** Offers on-premises installations with zero outbound internet connectivity, dedicated tenants, and enterprise audit logs.

```mermaid
flowchart LR
    Dev["Developer / Enterprise"] --> Cos["Closed cos CLI (Plan / Auto / Swarm)"]
    Cos --> Ctx["AGENTS.md + MCP + Browser Drivers"]
    Cos --> Router["Model Router (Credit / BYO Key)"]
    Router --> Lumen["Lumen Scout / Outpost / Sovereign"]
    Router --> External["Claude / GPT / Gemini / Kimi"]
    Cos --> Git["Auto Git Commit Checkpoints"]
```

---

## Release Notes and Feature Evolution

* **`Genie` -> `Lumen` model family:** Expanded from early coding models into `Scout`, `Outpost` (including legacy `COBOL`/`ABAP`/`Fortran`/`Verilog`), and `Sovereign` tiers.
* **Mirror snapshot (`latest`, pushed `2026-12-17`, `0` stars):** Distributes closed `cos` binary installers via `CosineAI/cli`, Homebrew, and `winget` without source code.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to proprietary closed binaries, opaque credit billing, and paywalled air-gapped deployment.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Tier | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Plan` / `Auto` / `Swarm` | Mode | Read-only, edit, parallel subagent modes | Typed `srx-kernel` DAG + `Refinery` |
| `Lumen` / `BYOK` router | Models | Credit-multiplied or personal keys | Direct `srx-llm` + local weights |
| `AGENTS.md` | Memory | Persistent repo conventions | Canonical `.agents/` rules + doors |
| Auto `git` commit | VCS | Local commit per agent edit | CoW worktrees + `ChangeId` logs |
| `brew` / `winget` / shell | Install | Closed binary installer | Open pure-Rust `MIT` binary |

---

## Developer Workflow Analysis

1. **Install closed binary:** Operator runs `brew install CosineAI/tap/cos`, `winget`, or `cosine.sh/install`.
2. **Choose mode:** Developer runs `Plan`, `Auto`, or `Swarm` over `AGENTS.md` rules and `MCP` tool servers.
3. **Checkpoint & bill:** Agent saves local `git` commit checkpoints while metering credits or calling `BYOK` endpoints.
4. **Sharbh approach:** Ships zero-cost `AirgapLocal` OS egress policy, open-weight local inference (`srx-llm` / `llama-server` / `mlx-lm`), parallel worktree DAGs, and canonical `.agents/` rules in `MIT` Rust.

---

## Empirical Metrics and Benchmarks

* **Published pricing tiers:** Public plans list Starter at `$19/mo`, Team at `$199/mo`, and Enterprise at `$999/mo` (credit-based billing); air-gapped deployments require custom contracts.
* **Runtime benchmarks:** Upstream publishes no independent CLI cold-start latency, idle-RSS, or open reproducible SWE benchmark harnesses (`Unmeasured` runtime overhead).
* **Repository snapshot:** Mirror repo `CosineAI/cli` shows `0` stars with release tag `latest` and push timestamp `2026-12-17`.

---

## Security Posture, CVEs, and User Pain Points

* **Fully closed runtime and weights:** Proprietary `cos` binary, cloud control plane, and `Lumen` weights block source auditing, local forks, and `MIT` redistribution.
* **Credit-multiplier opacity (pain point):** Mixing native `Lumen` quotas with multiplier-priced third-party models makes overnight batch cost harder to predict than direct API billing.
* **Commercial air-gap paywall (pain point):** On-premises offline operation requires custom enterprise sales contracts rather than shipping as a zero-config local binary.
* **Opaque mirror repository:** Public `CosineAI/cli` distributes installers without inspectable runtime source code.
* **No public CVE history:** Closed-source distribution limits external security auditing and independent vulnerability disclosure tracking (`Undisclosed`).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Tiered coding models (`Scout`/`Outpost`/`Sovereign`) covering legacy languages (`COBOL`/`ABAP`/`Fortran`/`Verilog`); `Plan`/`Auto`/`Swarm` modes; auto `git` checkpoints. |
| **Weaknesses** | Closed proprietary `cos` binary and weights; opaque credit multipliers (`$19`–`$999/mo`); air-gap paywalled behind custom contracts; `0`-star opaque mirror repo. |
| **Opportunities** | Shipping free `AirgapLocal` execution, open-weight routing, parallel worktree DAGs, and sanitized JSONL distillation traces for custom LoRA training in `MIT` Rust. |
| **Threats** | Supply-chain risk from curl-to-shell closed binaries and unpredictable batch costs under credit multipliers. |

### Strategic Takeaways

* **SO:** Ship `AirgapLocal` egress policy, local `srx-llm` routing, and CoW `git` checkpoints at `$0` in `MIT` core (`FF-LLM-001`).
* **WO:** Export sanitized JSONL traces so teams train domain-specific LoRA adapters (including legacy languages) with zero vendor lock-in.
* **ST:** Exclude closed Cosine binaries, cloud services, and curl-to-shell installers strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Expose exact direct API token/cost accounting instead of opaque credit multipliers.

---

## Competitive Positioning and TCO

| Dimension | `Cosine` (Proprietary) | `Claude Code` (CLI) | `Sharbh` (`srx-llm` + `srx`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `$19`/`$199`/`$999/mo` closed | Subscription / API | `MIT` core (`$0` + `BYOK`) | Zero markup |
| **Idle Footprint** | Closed binary + cloud | Closed CLI | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Custom enterprise contract | `0%` cloud only | Full `AirgapLocal` default | Free default |
| **Auditability** | Closed weights & binary | Closed binary | Full `MIT` Rust source | Auditable |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Regulated Enterprise** | Run air-gapped coding agents. | Paywalled behind custom contract. | High on closed `Sovereign` tier. | Free `AirgapLocal` + open weights. |
| **Legacy Repo Eng** | Patch `COBOL`/`Fortran`/`Verilog`. | Locked to proprietary `Outpost`. | Medium migrating custom rules. | LoRA JSONL traces + `.agents/`. |
| **Budget-Focused Dev** | Predict overnight batch spend. | Opaque credit multipliers. | Low; keep standard `AGENTS.md`. | Direct `BYOK` + circuit breakers. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered curl-to-shell installer replaces `cos`. | `HTTPS` download URL. | Reproducible signed `MIT` builds. |
| **Tampering** | Autonomous `Auto`/`Swarm` corrupts repo. | Auto `git` commit checkpoints. | CoW worktrees + blind `srx-oracle`. |
| **Repudiation** | Disputed spend under credit multipliers. | Vendor billing portal. | Local exact-cost ledger in `srx-audit.db`. |
| **Information Disclosure** | Source sent to third-party router unintentionally. | Enterprise air-gap tier. | Built-in `AirgapLocal` default. |
| **Denial of Service** | `Swarm` mode drains monthly credit pool. | Tier quota cap. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | Closed binary runs unrestricted local tools. | Opaque internal controls. | Auditable `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Opaque credit multiplier cost spike** | High | High | Monthly budget drained | Billing alert | Direct `BYOK` + local circuit breakers. |
| **Closed binary supply-chain risk** | Critical | Low | Host compromise | Checksum check | Use auditable open-source `MIT` binaries. |
| **Enterprise air-gap contract lapse** | High | Medium | Regulated team stalled | License expiry | Zero-cost local `AirgapLocal` default. |
| **No public CVE visibility on binary** | Medium | Medium | Unpatched host flaw | Advisory gap | Open Rust deps audited via `cargo-audit`. |
| **Rollback clutter from auto-commits** | Low | Medium | Noisy `git log` history | Branch review | Clean CoW worktrees + atomic commits. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated defense, finance, and government engineering teams maintain legacy `COBOL`, `ABAP`, `Fortran`, and `Verilog` codebases alongside modern stacks. Enterprise buyers pay for vendor-managed air-gapped deployments and autonomous `Swarm` workflows. |
| **Positioning & Messaging** | Cosine positions `Lumen` (`Scout`, `Outpost`, `Sovereign`) as specialized engineering models paired with `Plan`, `Auto`, and `Swarm` CLI execution. Messaging stresses legacy-language accuracy, auto `git` commit checkpoints, and sovereign on-premises isolation. |
| **Distribution & Acquisition Channels** | Acquisition routes through `cosine.sh`, Homebrew (`CosineAI/tap/cos`), Windows `winget`, and a shell bootstrapper (`cosine.sh/install`). The public `CosineAI/cli` mirror (`0` stars, `latest` tag) distributes binaries without source visibility. |
| **Pricing, Packaging & Monetization** | Published SaaS tiers list Starter at `$19/mo`, Team at `$199/mo`, and Enterprise at `$999/mo` under credit-based plans. Air-gapped on-premises installations require custom enterprise contracts (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Individual developers test `cos` via Homebrew or `winget` with `AGENTS.md` and `MCP` servers through credit pools or `BYOK` keys. Regulated accounts convert to custom sales contracts for `Lumen Sovereign` air-gap nodes. |
| **Ecosystem, Partnerships & Moats** | Custom weights tuned for legacy `COBOL`/`ABAP`/`Fortran`/`Verilog` repos plus `Plan`/`Auto`/`Swarm` orchestration form the product moat. `AGENTS.md` and `MCP` compatibility lower initial setup friction. |
| **Retention, Expansion & Risks** | Retention relies on legacy-code LoRA quality and enterprise tenant contracts. Risks include closed binaries, unpredictable credit-multiplier batch bills, paywalled offline mode, and zero public CVE transparency (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Exclude closed `cos` binaries, curl-to-shell installers, opaque credit multipliers, and paywalled air-gap contracts completely (`ADR-0001`, `ADR-0006`).
* **Migration path to `MIT` pure-Rust crates:** Carry forward `AGENTS.md` files into Sharbh's `.agents/` rules (`FF-LLM-001`) with `$0` `AirgapLocal` execution, `srx-llm` local weights (`llama-server`, `mlx-lm`), CoW worktrees, and sanitized JSONL traces for custom legacy-language LoRA adapters (`ADR-0002`–`ADR-0008`).
* **Auditability & governance counter-messaging:** Replace black-box binaries and vendor billing portals with inspectable `MIT` Rust source, `Cedar` tool confinement, `5` SQLite spend circuit breakers, and exact `srx-audit.db` cost ledgers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Aligns specialized coding models (`Lumen Scout` / `Outpost` / `Sovereign`) with legacy-language support (`COBOL`, `ABAP`, `Fortran`, `Verilog`) and automatic `git` commit checkpoints.
* Addresses real regulated-enterprise demand for zero-egress air-gapped coding agents.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes Cosine completely from its `MIT` workspace, runtime dependencies, and interop defaults (`ADR-0001`, `ADR-0006`).
* **Open air-gapped default:** Every Sharbh installation supports `Airgap-Local` OS egress policy enforcement, local open-weight inference (`srx-llm` / `llama-server` / `mlx-lm`), and zero-cost `git` worktree checkpoints (`ADR-0002`, `ADR-0004`, `FF-LLM-001`).
* **Native `Swarm` and `AGENTS.md`:** Sharbh executes parallel worktree DAGs, canonical `.agents/` rules, and sanitized JSONL distillation traces for teams training custom LoRA adapters without vendor lock-in (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Shipping opaque closed-source CLI binaries distributed via curl-to-shell installers.
* Paywalling air-gapped local execution behind custom enterprise contracts.
* Tying automated rollback checkpoints to vendor-specific credit-metered cloud sandboxes.

---

## Primary Sources

* [CosineAI/cli GitHub repository](https://github.com/CosineAI/cli)
* [Cosine official website](https://cosine.sh)
* [Cosine pricing tiers](https://cosine.sh/pricing)
* [Cosine CLI installation documentation](https://docs.cosine.sh)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
