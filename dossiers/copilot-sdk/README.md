# Microsoft Copilot SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [microsoft/copilot-sdk](https://github.com/microsoft/copilot-sdk) *(redirected from `github/copilot-sdk`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Multi-language SDK** (Python, TypeScript, Go, .NET, Java, and **Rust**) communicating over in-memory C ABI JSON-RPC (`sdk-protocol-version.json`, `BUILD.bazel`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Microsoft Copilot SDK** (`microsoft/copilot-sdk`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/copilot-sdk` | SPDX `MIT` | release `v2.0.16` | stars `10,803` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Optional external Copilot CLI install; core SDK embeds without requiring the CLI binary. |
| **TUI** | None | Library SDK rather than a terminal UI application. |
| **Desktop GUI** | None | Embeddable into third-party desktop apps via language bindings. |
| **IDE** | Partial | Integrates GitHub Copilot agent workflows into editors and services. |
| **Web** | Partial | Embeddable in Node/TypeScript and web-backend services. |
| **Mobile** | None | No mobile companion app documented in the root README. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Six official language directories:** Ships `python/`, `nodejs/`, `go/`, `dotnet/`, `java/`, and `rust/` bindings inside one Bazel-managed monorepo (`BUILD.bazel`).
* **Wire-protocol pin:** Declares compatibility version explicitly inside `sdk-protocol-version.json`.
* **No separate CLI required:** Connects SDK clients directly over in-memory C ABI JSON-RPC without spawning an external Copilot CLI.

---

## Core Concepts and Technical Mechanisms

* **In-memory C ABI JSON-RPC bridge:** Exposes one shared agent core across Python, TypeScript, Go, .NET, Java, and Rust via in-memory JSON-RPC over C ABI.
* **Portable elicitation schemas:** Standardizes interactive elicitation payloads as `type: "object"` with modeled `properties` and optional `required` fields across all six languages.
* **Agent Finder Skill installation APIs:** Provides APIs to locate and install agent skills across SDK applications.
* **Optional CLI decoupling:** Lets apps embed Copilot agentic workflows directly without a separate CLI binary.
* **Language directory layout:** Organizes official SDK bindings under `python/`, `nodejs/`, `go/`, `dotnet/`, `java/`, and `rust/`.
* **Protocol version lock:** Tracks wire compatibility inside `sdk-protocol-version.json` alongside `BUILD.bazel` build definitions.
* **Repository metadata:** Ships `LICENSE`, `SECURITY.md`, `SUPPORT.md`, `CHANGELOG.md`, and `CODE_OF_CONDUCT.md` at the repo root.
* **Contributor tooling:** Includes `.editorconfig`, `.vscode/`, and `docs/` for multi-language maintenance.
* **Repository scope:** Tracks upstream `github/copilot-sdk` (distinct from `microsoft/copilot-sdk`) under `MIT`.
* **Sharbh integration posture:** Treats the SDK as `Interop` while keeping native `ACP v2`, `MCP`, and `llguidance` contracts inside `#![deny(unsafe_code)]` Rust crates.

```mermaid
flowchart LR
    Sdk["SDK Client (Python / TS / Go / .NET / Java / Rust)"] --> Rpc["In-Memory JSON-RPC (C ABI)"]
    Rpc --> Proto["sdk-protocol-version.json"]
    Rpc --> Core["Copilot Agent Workflows"]
    Core --> Elicit["Portable Elicitation Schemas (object)"]
    Core --> Skills["Agent Finder Skill APIs"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.16` (`2026-12-18`, pushed `2026-12-21`, `10,803` stars, `1,565` forks, `MIT`):** Redirected from `github/copilot-sdk` to `microsoft/copilot-sdk`. Active multi-language SDK across `6` languages (including `rust/`), shipping in-memory C ABI JSON-RPC, portable elicitation schemas, Agent Finder Skill installation APIs, and `sdk-protocol-version.json`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Monorepo layout:** Organizes language SDKs under `dotnet/`, `go/`, `java/`, `nodejs/`, `python/`, and `rust/` with `samples/` and `docs/`.
* **Build and test tooling:** Uses `BUILD.bazel`, `vitest.config.ts`, `.editorconfig`, and `.vscode/`.
* **Governance files:** Ships `LICENSE`, `SECURITY.md`, `SUPPORT.md`, `CHANGELOG.md`, and `CODE_OF_CONDUCT.md`.
* **Schema constraint:** Multi-language consumers must stick to modeled `properties` and `required` fields for guaranteed cross-SDK elicitation preservation.

---

## Developer Workflow Analysis

1. **Choose language SDK:** Engineer installs the target package (for example, Rust, Python, TypeScript, Go, .NET, or Java) with no separate CLI required.
2. **Initialize JSON-RPC bridge:** Application connects to the in-memory C ABI agent runtime matching `sdk-protocol-version.json`.
3. **Define elicitation schemas:** Team models interactive inputs using portable `type: "object"` definitions.
4. **Embed workflows and skills:** App calls Agent Finder Skill APIs and delegates optional Copilot-backed tasks.

---

## Empirical Metrics and Benchmarks

* **Language coverage:** `6` official SDK bindings (`python`, `nodejs`, `go`, `dotnet`, `java`, `rust`).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (SDK library binding over in-memory C ABI runtime).
* **GitHub traction:** `10,803` stars and `1,565` forks on `microsoft/copilot-sdk` (`MIT`), release `v2.0.16`.

---

## Security Posture, CVEs, and User Pain Points

* **C ABI memory-safety boundary:** In-memory C ABI bridges require strict bounds and ownership auditing when linked from Rust (`unsafe` FFI surface).
* **Closed cloud/subscription dependency:** Although the SDK wrapper is `MIT`, actual Copilot backend execution requires proprietary Microsoft/GitHub Copilot service access.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `187` open issues; proprietary backend lock-in; extra cross-language schema constraints for portable elicitation.

---

## Architectural Trade-offs and Limitations

* **Optional `Interop` target only:** Sharbh avoids linking vendor-tied C ABI runtimes into its core `MIT` daemon; treat strictly as optional BYO-subscription escape hatch (`ADR-0006`).
* **Vendor ecosystem scope:** Connects Copilot workflows rather than providing open multi-provider local inference, CoW worktrees, or `Refinery` merge gates.
* **FFI boundary:** `unsafe` C ABI calls conflict with Sharbh's `#![deny(unsafe_code)]` preference in core protocol crates.

---

## SWOT Analysis

* **Strengths:** Official `MIT` Microsoft SDK (`10,803` stars, `v2.0.16`), `6` languages including Rust, clean `sdk-protocol-version.json` pinning, portable elicitation schemas, and zero mandatory CLI install.
* **Weaknesses:** Ties to proprietary GitHub Copilot service terms, introduces C ABI `unsafe` FFI boundary, and offers no local-first inference or ADE surfaces.
* **Opportunities:** Clean reference for portable elicitation JSON schemas and explicit protocol version pinning inside Sharbh's `ACP v2` / `MCP` boundary (`Interop`).
* **Threats:** Tight vendor coupling and opaque C ABI internals prevent full air-gapped sovereignty or clean auditability.

---

## Competitive Positioning and TCO

| Dimension | Microsoft Copilot SDK (`v2.0.16`) | Sharbh `srx` Role / Target |
| --- | --- | --- |
| Primary license | `MIT` wrapper (proprietary backend) | Clean-room `MIT` core + local models |
| Runtime role | Optional BYO `Interop` target | Primary engine stays `srx-agent` |
| Transport ABI | In-memory C ABI JSON-RPC | Pure-Rust IPC + open `MCP`/`ACP v2` |
| Elicitation schema | Portable modeled `object` schema | `serde` + `schemars` + `llguidance` |
| Offline sovereignty | Requires Copilot service | Full local-first `AirgapLocal` mode |
| Multi-agent VCS | Workflow embedding only | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Using open `MCP`/`ACP v2` and pure-Rust IPC avoids C ABI maintenance and single-vendor subscription lock-in.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise Copilot team:** Wants to embed existing paid GitHub Copilot subscriptions cleanly inside internal apps across `6` languages.
* **Rust SDK engineer:** Wants typed bindings (`rust/`) plus versioned JSON-RPC protocol contracts.
* **Sovereign ADE operator:** Needs full offline/local-model execution without mandatory Microsoft cloud services.
* **Switching costs:** Low; Sharbh treats Copilot SDK strictly as an optional `Interop` escape hatch behind a first-party trait.

---

## STRIDE Threat Model

| Category | Risk in Copilot SDK (`v2.0.16`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Protocol version skew across bindings | Verify `sdk-protocol-version.json` pin |
| **Tampering** | Unsafe C ABI memory corruption | Isolate optional adapter out-of-process |
| **Repudiation** | Cloud-side calls lack local audit proof | Mirror receipts inside `srx-audit.db` |
| **Information Disclosure** | Source code sent to cloud Copilot service | Require explicit consent & `AirgapLocal` gate |
| **Denial of Service** | Cloud rate limits stall workflow | Timeout + local model fallback in `srx-router` |
| **Elevation of Privilege** | Installed skill executes host actions | Gate Agent Finder skills behind `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| C ABI crash inside host process | Daemon panic or exit | High | Process isolation test | Run optional adapter out-of-process |
| Elicitation field dropped cross-SDK | Broken interactive prompt | Medium | Schema validation error | Use portable modeled `object` fields only |
| Copilot outage or auth expiry | Cloud workflow failure | Medium | Health probe alert | Fall back to `srx-agent` + local model |
| Unapproved skill installed via API | Supply-chain exposure | High | Unsigned skill warning | Require CAS digest pin + user approval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise engineering teams and SDK developers embed paid GitHub Copilot seats across Python, TypeScript, Go, .NET, Java, and Rust services. Buyers already hold commercial Copilot subscriptions. |
| **Positioning & Messaging** | Microsoft positions the SDK as a zero-CLI-dependency library that embeds Copilot agent workflows directly into apps. Messaging highlights portable `type: "object"` elicitation schemas and pinned `sdk-protocol-version.json` contracts. |
| **Distribution & Acquisition Channels** | Distribution runs through the `microsoft/copilot-sdk` Bazel monorepo (`10,803` stars, `1,565` forks, `v2.0.16`) and six language package directories. Redirects from `github/copilot-sdk` funnel GitHub developers straight to the SDK. |
| **Pricing, Packaging & Monetization** | The SDK bindings ship open-source under `MIT`, while backend execution requires paid Microsoft or GitHub Copilot subscriptions. Exact per-seat or API pricing remains `Undisclosed` inside the repository. |
| **Sales Motion & Adoption Loop** | Developers pick a native binding (`python/`, `nodejs/`, `go/`, `dotnet/`, `java/`, or `rust/`) with no separate CLI install. Teams expand usage through Agent Finder Skill APIs and `samples/` templates. |
| **Ecosystem, Partnerships & Moats** | Six-language parity over one shared in-memory C ABI JSON-RPC core locks application integrations into Copilot workflows. Standardized elicitation schemas and GitHub enterprise trust deepen adoption. |
| **Retention, Expansion & Risks** | Retention relies on active organizational Copilot licenses and multi-language SDK uniformity. Risks include `unsafe` C ABI memory boundaries, proprietary cloud lock-in, `187` open issues, and zero `AirgapLocal` support. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Sharbh treats `microsoft/copilot-sdk` (`MIT`, `v2.0.16`) as an optional out-of-process `Interop` adapter behind a first-party trait (`ADR-0006`). Attribute upstream portable elicitation and `sdk-protocol-version.json` patterns clearly.
* **Permissive fallback hedge & supply-chain governance:** Keep `unsafe` C ABI bindings isolated outside `#![deny(unsafe_code)]` `srxd` core crates (`ADR-0007`). Route skill APIs through `Cedar` gates and fall back to `srx-agent` plus local weights on Copilot outages.
* **Boundary messaging:** Frame Copilot SDK strictly as a BYO-subscription escape hatch rather than Sharbh's primary runtime. Preserve `AirgapLocal` sovereignty, CoW worktrees, and `Refinery` merge queues (`ADR-0005`) natively inside `MIT` Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes Microsoft Copilot SDK Effective Today

* Embeds Copilot agentic workflows cleanly across `6` languages (including Rust) with explicit `sdk-protocol-version.json` versioning and portable modeled elicitation schemas (`MIT`, `10,803` stars).

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` adapter:** Sharbh wraps optional BYO Copilot subscriptions strictly behind a first-party trait without linking C ABI binaries into `srxd` (`ADR-0006`).
* **Adopts portable elicitation hygiene:** Mirrors modeled `type: "object"` elicitation schemas and explicit protocol-version pins inside Sharbh's pure-Rust `ACP v2` / `MCP` layers.
* **Local-first sovereignty:** Runs zero-cloud offline coding workflows by default under pure `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking opaque vendor C ABI runtimes into a memory-safe `#![deny(unsafe_code)]` Rust daemon.
* Mandatory proprietary cloud-backend coupling.
* Allowing skill-finder APIs to bypass `Cedar` approval and CAS pinning.

---

## Primary Sources

* [microsoft/copilot-sdk Repository (MIT)](https://github.com/microsoft/copilot-sdk)
* [microsoft/copilot-sdk Releases](https://github.com/microsoft/copilot-sdk/releases)

---

## Cross-References

* [GitHub Copilot CLI Dossier](../github-copilot-cli/README.md)
* [ACP Dossier](../acp/README.md)
* [Cross-Lang Agent SDKs Cluster](../cross-lang-agent-sdks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
