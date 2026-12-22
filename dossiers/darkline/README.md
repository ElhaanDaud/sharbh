# Darkline

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/darkline](https://github.com/anomalyco/darkline)
* **Access & License:** Open-source, **Apache-2.0** (upstream notes dual `MIT` / `Apache-2.0` licensing; GitHub API reports `Apache-2.0`)
* **Language / Stack:** Pure Rust (`rune` UI framework) native PDF reader/editor with decoupled headless CLI (`darkline`, `darkline batch`, `darkline schema`) and `stdio` `MCP` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Darkline** (`anomalyco/darkline`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/darkline` | SPDX `Apache-2.0` | release `v1.4.0` | stars `1,337` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `darkline` headless CLI including `darkline batch` (`JSONL`) and `darkline schema`. |
| **TUI** | None | Headless `JSON`/`JSONL` CLI and native desktop GUI. |
| **Desktop GUI** | Full | Native pure-Rust GUI (`rune`) with tabs, splits, annotations, forms, OCR, and redaction. |
| **IDE** | Partial | Connects to coding agents and IDEs via built-in `stdio` `MCP` server. |
| **Web** | None | Native local desktop/CLI binary; no cloud web viewer. |
| **Mobile** | None | No mobile client documented here. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Batch automation:** `darkline batch` runs parallel `JSON Lines` jobs headlessly for CI and document pipelines.
* **Schema discovery:** `darkline schema` prints versioned `JSON` schemas so agents validate payloads before execution.
* **`rune` build-time note:** Building against pre-1.0 `anomalyco/rune` entails `25-60` min fat-LTO builds, favoring prebuilt binary `Interop`.
* **License dual note:** Upstream site highlights `MIT`/`Apache-2.0` dual permissive terms while GitHub API reports `Apache-2.0`.

---

## Core Concepts and Technical Mechanisms

`Darkline` (`v1.2.0`, `Apache-2.0`) is a pure-Rust PDF reader/editor with zero AI bloat or telemetry, pairing a `rune` desktop GUI with decoupled headless `CLI`, `batch`, `schema`, and `stdio` `MCP` interfaces.

* **Native GPU rendering:** Draws PDF pages through native `Rust` pipelines with no `Electron` or browser viewer overhead.
* **True in-place PDF editing:** Modifies text, vector objects, annotations, and page layout directly inside source PDFs.
* **Permanent redaction:** Deletes glyphs, vectors, pixels, and hidden metadata rather than painting black boxes over live text.
* **Offline local `OCR`:** Recognizes text on-device with zero cloud document uploads.
* **Forms, signing, and `JBIG2`:** Supports interactive form fills, e-signatures, and local scanner capture with `JBIG2`.
* **Workspace tabs and splits:** Provides horizontal/vertical tabs, side rails, split panes, and color-coded tab groups.
* **Zero built-in AI bloat:** Ships no embedded chatbots, summaries, or outbound LLM API keys inside the PDF tool.
* **Headless `darkline batch`:** Streams parallel `JSONL` jobs for reproducible CI and document automation.
* **Versioned `darkline schema`:** Emits `JSON` schemas so coding agents verify tool arguments before calls.
* **Native `stdio` `MCP` server:** Exposes structured inspect, search, redact, form, and edit tools to `Sharbh` and other `MCP` hosts.

```mermaid
flowchart LR
  Human["Human Desktop GUI (rune Tabs / Split Views)"] --> Core["Darkline Pure-Rust PDF Core"]
  Agent["Coding Agent / Sharbh srx-mcp"] --> Gate["AgentPolicyGate (Cedar Read vs Mutate)"]
  Gate --> MCP["darkline stdio MCP / batch JSONL"]
  MCP --> Core
  Core --> Ops["In-Place Edit / Redact / Offline OCR / JBIG2 Scan"]
```

---

## Release Notes and Feature Evolution

* **Headless dual `CLI` + `MCP` contract:** Decoupled PDF engine from `rune` UI so agents avoid brittle screenshot scraping.
* **`v1.2.0` (`973` stars, pushed `2026-12-20`):** Active `Apache-2.0` (`MIT`/`Apache-2.0` upstream note) release with permanent redaction, offline `OCR`, and `JBIG2`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `CLI` / `stdio` `MCP` **`Interop`** binary outside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `darkline batch` | CLI cmd | Parallel `JSONL` headless jobs | External document CI |
| `darkline schema` | CLI cmd | Prints versioned `JSON` schema | Pre-call arg validation |
| `stdio` `MCP` server | IPC | Structured PDF read/edit tools | Attached via `srx-mcp` |
| Read vs. mutate split | Policy | Inspection vs. permanent redact | Gated by `Cedar` rules |
| Zero telemetry default | Privacy | No analytics or cloud upload | Matches `AirgapLocal` |

---

## Developer Workflow Analysis

1. **Install prebuilt binary:** User keeps `darkline` external to avoid `25-60` min `rune` fat-LTO rebuilds.
2. **Read specs freely:** `srx-mcp` allows read-only PDF text/layout extraction under `AgentPolicyGate`.
3. **Validate with `schema`:** Agent checks `darkline schema` before sending edit or batch `JSONL` requests.
4. **Gate permanent mutations:** Edits, redactions, and e-signatures need explicit `Cedar` approval inside `srx-sandbox`.
5. **Stay fully offline:** Coding workflows stay 100% functional whether or not `darkline` is installed.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `973` GitHub stars, release `v1.2.0`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Compile trade-off:** Existing Sharbh notes record `25-60` minute fat-LTO build times for `rune`-based Rust GUIs, favoring out-of-process prebuilt binary interop.
* **Benchmark note:** Sharbh holds no local PDF render-time or `OCR` throughput benchmark run against `Darkline` `v1.2.0` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Domain outside core ADE:** PDF rendering, `JBIG2`, `OCR`, and e-signatures belong outside `srxd` to keep builds lean.
* **Pre-1.0 `rune` churn:** Embedding `darkline` or `rune` pulls pre-1.0 UI churn and long LTO link times.
* **External binary need:** Tasks touching PDFs require users to install `darkline` separately.
* **Irreversible mutations:** Permanent redaction, form fills, and signatures need strict approval gates before agent execution.
* **Embedded PDF taint risk:** Untrusted external PDFs/RFCs can hide prompt-injection text unless tagged `UntrustedExternal`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.2.0` as of `2026-12-20`; irreversible mutations and hostile PDF parsing stay key risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust zero-telemetry PDF suite (`973` stars, `v1.2.0`, `Apache-2.0`); true redaction; offline `OCR`; clean `CLI`+`batch`+`schema`+`MCP` parity. |
| **Weaknesses** | Pre-1.0 `rune` UI dependency with `25-60` min LTO builds; domain outside core code ADE; external install needed. |
| **Opportunities** | Copy dual `CLI` + `MCP` parity across Sharbh panes and attach `darkline` externally for RFC/compliance PDFs (`FF-DSN-002`). |
| **Threats** | Agents firing irreversible redaction/signing calls or reading prompt-injected text from untrusted PDFs. |

### Strategic Takeaways

* **SO:** Call user-installed `darkline` out-of-process over `CLI`/`stdio` `MCP` for PDF tasks (`FF-DSN-002`).
* **WO:** Mirror `darkline`'s dual `CLI` + `MCP` + `schema` contract across Sharbh's own panes (`ADR-0001`, `ADR-0002`).
* **ST:** Split `Cedar` policy between read-only extraction and approval-gated mutations/redactions (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never embed `PDF`, `OCR`, or pre-1.0 `rune` fat-LTO crates inside `srxd` (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Darkline` (`Apache-2.0` `Interop`) | Electron / Cloud PDF Tools | `Sharbh` Core (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` / `MIT` note (`$0`) | Paid SaaS / heavy desktop | `MIT` core (`$0`) | Permissive OSS |
| **Idle Footprint** | On-demand prebuilt Rust binary | High browser/Electron RAM | Zero PDF code in `srxd` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline `OCR` & zero telemetry | Cloud upload common | Full `AirgapLocal` | Local-first |
| **Agent Interface** | Structured `batch`/`schema`/`MCP` | UI click scraping | Native `CLI`+`MCP` parity | No screenshot hacks |
| **Sharbh Status** | Optional binary `Interop` | Excluded from core | Pattern adopted | Clean separation |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Compliance / Spec Eng** | Redact & inspect PDFs offline. | Cloud PDFs leak docs. | Zero; install `darkline` CLI. | `srx-mcp` + read/write gate. |
| **Rust ADE Maintainer** | Keep `srxd` builds fast. | `rune` adds `25-60` min LTO. | Zero; out-of-process binary. | Fast core compile. |
| **Coding Agent** | Parse RFC PDFs reliably. | UI scraping breaks easily. | Zero; `schema` + `JSONL`. | Structured `MCP` tools. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong binary answers `stdio` `MCP`. | Explicit configured path. | Pin binary path in `srx-mcp`. |
| **Tampering** | Agent redacts/overwrites source PDF. | Irreversible op awareness. | Gate mutating ops with `Cedar`. |
| **Repudiation** | Disputed redaction or e-signature. | `batch` `JSONL` records. | Emit output hash in receipt. |
| **Information Disclosure** | Hostile PDF leaks prompt text. | Zero telemetry + offline `OCR`. | Tag extracted text `UntrustedExternal`. |
| **Denial of Service** | Malformed PDF stalls `OCR`/parser. | Out-of-process binary. | Apply `srx-sandbox` timeouts/mem cap. |
| **Elevation of Privilege** | Parser bug hits host OS. | Rust memory safety. | Confine binary inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unapproved permanent redaction** | Critical | Low | Destroyed original PDF | `Cedar` mutate gate | Edit copies; keep backups untouched. |
| **Prompt injection in RFC PDF** | High | Medium | Poisoned agent plan | `UntrustedExternal` tag | Require user review on actions. |
| **Missing `darkline` binary** | Low | High | PDF tool unavailable | `srx doctor` check | Degrade cleanly; core ADE works. |
| **`25-60` min `rune` LTO build** | Medium | High | Slow CI/local compile | Build policy | Consume prebuilt binary externally. |
| **Corrupt `JBIG2`/PDF crash** | Low | Low | Failed single batch item | Child exit code | Isolate per file in `srx-sandbox`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused knowledge workers, compliance engineers, and coding-agent builders who need local PDF editing, permanent redaction, and offline `OCR`. |
| **Positioning & Messaging** | Pure-Rust, zero-telemetry native PDF suite (`v1.4.0` snapshot / `v1.2.0` body) with zero AI bloat, structured `darkline batch` `JSONL`, `darkline schema`, and `stdio` `MCP`. |
| **Distribution & Acquisition Channels** | GitHub releases (`1,337` stars snapshot on `anomalyco/darkline`), `anoma.ly` product site, prebuilt desktop/CLI binaries, and `MCP` server directories. |
| **Pricing, Packaging & Monetization** | Free open-source distribution (`Apache-2.0` SPDX on GitHub API; upstream notes dual `MIT` / `Apache-2.0` terms) with zero cloud subscription or upsell tiers. |
| **Sales Motion & Adoption Loop** | Bottom-up prebuilt install: replace Electron/cloud PDF viewers with `darkline`, verify schemas via `darkline schema`, and connect `stdio` `MCP` to local coding agents. |
| **Ecosystem, Partnerships & Moats** | Clean `CLI` + `batch` + `schema` + `MCP` parity, genuine glyph/pixel/metadata redaction, `JBIG2` scanner support, and `anomalyco/rune` GPU UI heritage. |
| **Retention, Expansion & Risks** | Pre-1.0 `rune` UI dependency requires `25-60` minute fat-LTO rebuilds from source. Permanent redaction and hostile PDF parsing demand strict approval gates. |

### Sharbh Counter-GTM Playbook

* **Optional prebuilt bridge:** Attach user-installed `darkline` out-of-process over `CLI` or `stdio` `MCP` (`FF-DSN-002`) for RFC and compliance PDFs. Keep `rune` outside `srxd` (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in native workflow:** Apply `AgentPolicyGate` and `Cedar` splits between read-only extraction and permanent redactions (`ADR-0004`, `ADR-0005`, `ADR-0007`). Copy `CLI` + `MCP` + `schema` parity across Sharbh panes (`ADR-0002`, `ADR-0003`).
* **Optional-tool boundary:** Keep PDF rendering, `OCR`, and `25-60` minute fat-LTO `rune` builds outside `<50 MB` `srxd`. Coding stays offline without `darkline` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pure-Rust, zero-telemetry native PDF suite with in-place editing, permanent metadata/pixel redaction, offline `OCR`, and `JBIG2` scanning.
* Clean `CLI` + `batch` `JSONL` + `schema` + `MCP` parity gives coding agents structured access without screenshot scraping.
* Permissive `Apache-2.0` (`MIT`/`Apache-2.0` note) licensing fits open-source enterprise toolchains.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Calls user-installed `darkline` strictly over `CLI` or `stdio` `MCP` for PDF tasks (specs, RFCs, compliance reports) with zero Cargo or UI coupling in `srxd` (`ADR-0001`, `ADR-0006`, `FF-DSN-002`).
* **Read vs. mutate `Cedar` gating:** Allows read-only text/layout extraction under `AgentPolicyGate` while gating edits, permanent redactions, and signatures behind explicit approval and `srx-sandbox` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Architectural pattern reuse:** Adopts the same dual `CLI` + `MCP` parity principle across Sharbh's panes (diffs, worktrees, diagnostics, verification artifacts) (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No PDF rendering, `OCR`, or pre-1.0 `rune` fat-LTO builds inside `<50 MB` idle `srxd`.
* No GUI screenshot scraping when structured `CLI`/`MCP` contracts exist.
* Offline coding workflows stay 100% functional when `darkline` is not installed.

---

## Primary Sources

* [anomalyco/darkline GitHub repository](https://github.com/anomalyco/darkline)
* [Darkline official product page](https://anoma.ly/)
* [anomalyco/darkline releases (v1.2.0)](https://github.com/anomalyco/darkline/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
