# Strix

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [usestrix/strix](https://github.com/usestrix/strix)
* **Access & License:** Open-source core **Apache-2.0**; managed cloud platform (`usestrix.com`) **Proprietary**
* **Language / Stack:** Python CLI (`pip install strix-agent`), Kali-based **Docker** sandbox (`nmap`, `sqlmap`, `nuclei`, browser driver, proxy), `SARIF 2.1.0` / JSON / CSV / Markdown output, GitHub Actions
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strix** (`usestrix/strix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `usestrix/strix` | SPDX `Apache-2.0` | release `v1.8.1` | stars `81,249` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `strix --target --scan-mode -n` (`pip install strix-agent` or release binary) drives headless local and CI scans. |
| **TUI** | Full | Interactive terminal UI tracking recon, active hypotheses, and confirmed PoC exploits. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | Indirect | Integrates via GitHub Actions and `SARIF 2.1.0` reports. |
| **Web** | Partial | Proprietary `usestrix.com` managed cloud dashboard. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Target selection:** `strix --target <dir|repo|url|openapi.yaml|postman://>` (alias `-t`) and `--target-list <file>` accept codebases, live apps, and API specs.
* **Scan depth & CI mode:** `--scan-mode <quick|standard|deep>` balances speed versus exhaustive exploration; `-n` runs non-interactively in CI and scopes changed files.
* **Model config env vars:** `STRIX_LLM="provider/model-name"` and `LLM_API_KEY` select the reasoning model (`OpenAI`, `Anthropic`, `Vertex/Gemini`, `Bedrock`, `OpenRouter`, `Ollama`, `vLLM`).
* **Output formats:** Emits structured `SARIF 2.1.0`, JSON, CSV, and Markdown reports into disk directories for CI and `srx-audit.db` ingestion.

---

## Core Concepts & Technical Mechanisms

Strix (`v1.8.1`) deploys autonomous multi-agent penetration testers combining static source inspection with live dynamic execution, enforcing **PoC-gated reporting**: candidate findings stay unconfirmed until an agent produces a working Proof-of-Concept (`PoC`) exploit and drafts a patch proposal.

### Execution Loop

```mermaid
flowchart LR
    A["Target Repo + App Spec"] --> B["Static Recon Agents"]
    B --> C["Hypothesis Queue"]
    C --> D["Kali Container Sandbox (nmap / sqlmap / nuclei)"]
    D --> E{"Working PoC?"}
    E -- "Yes" --> F["SARIF 2.1.0 + Patch Proposal"]
    E -- "No" --> G["Drop / Mark Unverified"]
```

* **Dynamic PoC validation:** Cuts false-positive noise common in pure-static SAST scanners by requiring runtime exploit evidence against a live HTTP or CLI target.
* **Kali-based Docker sandbox:** Isolates active payloads, intercepting proxies, browser drivers, and classic scanners (`nmap`, `sqlmap`, `nuclei`) per scan.
* **Multi-target CLI inputs:** Accepts local folders, remote Git repos, live HTTP URLs, OpenAPI/Swagger specs, and Postman UUIDs through `--target` or `--target-list`.
* **Tiered scan depth:** Runs `quick` (PR-diff scoped), `standard`, or `deep` multi-agent explorations controlled by `--scan-mode`.
* **CI workflow integration:** Runs headless (`-n`) inside GitHub Actions or container runners, emitting `SARIF 2.1.0`, JSON, CSV, and Markdown reports.
* **Optional cloud offload:** Connects the open-source CLI to `usestrix.com` for managed sandboxes, scheduling, and dashboards.

---

## Release Notes and Feature Evolution

* **`v1.8.1` (`pushed 2026-12-19`, `81,249` stars, `Apache-2.0` core plus proprietary `usestrix.com`):** Active PoC-gated pentest harness adding multi-target `--target`/`--target-list` inputs, `quick`/`standard`/`deep` modes, and headless `-n` CI scans.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Env Var | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Target spec** | `--target` (`-t`), `--target-list` | Directory, repo URL, live URL, OpenAPI, Postman | Sandboxed `VerifyLane 2` target |
| **Scan depth** | `--scan-mode` | `quick`, `standard`, `deep` | Task-scoped `srx-verify` lane |
| **Headless CI flag** | `-n` | Non-interactive PR-diff mode | Automated CI check runner |
| **Model routing** | `STRIX_LLM`, `LLM_API_KEY` | LiteLLM-style `provider/model-name` | Pure-Rust `srx-llm` (no LiteLLM) |
| **Cloud offload** | `usestrix.com` | Proprietary managed sandboxes | Denied under `AirgapLocal` |

---

## Developer Workflow Analysis

1. **Set model env:** Operator exports `STRIX_LLM` and `LLM_API_KEY` for the scan run (never injected into untrusted target containers).
2. **Launch isolated scan:** Operator invokes `strix --target ./app --scan-mode quick -n` inside an ephemeral container or microVM.
3. **Validate with PoC:** Agent runs exploit hypotheses dynamically and drops unverified candidates lacking working PoCs.
4. **Ingest `SARIF`:** Confirmed findings and patch proposals write `SARIF 2.1.0` reports into `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `81,249` GitHub stars (`usestrix/strix`, release `v1.8.1`, pushed `2026-12-19`, SPDX license `Apache-2.0`).
* **PoC recall & overhead:** Python plus Docker runtime cost and recall versus native `cargo-fuzz`/`bolero` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Dynamic exploit risk:** Misconfigured Docker networking exposes developer LAN services or local sockets to live `nmap`/`sqlmap`/`nuclei` payloads.
* **Upstream LLM coupling:** `STRIX_LLM` depends on LiteLLM-compatible provider stacks flagged inside Sharbh's `Disqualified` boundary.
* **Cloud egress split:** Enabling `usestrix.com` uploads proprietary target artifacts off-device.
* **Container fidelity limits:** Apps needing complex IAM or hardware devices fail to boot inside generic local containers.
* **Credential leak risk:** Passing `LLM_API_KEY` directly into untrusted exploit containers exposes secrets if target code attacks the runner.

---

## Architectural Trade-offs & Limitations

* **Python + Docker runtime footprint:** Requires external Python tooling, container daemons, and large Kali images — unfit for `<50 MB` idle `srxd`.
* **Dangerous dynamic execution:** Live exploit payloads need strict network and filesystem isolation to avoid touching host services.
* **Open-core split:** Open-source core is `Apache-2.0`; managed `usestrix.com` cloud control plane is proprietary.
* **Environment fidelity gaps:** Complex cloud IAM, hardware devices, or SaaS dependencies often fail to boot inside local Docker sandboxes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enforces a clear empirical gate: findings carry concrete PoC reproduction steps rather than speculative LLM claims.
* Open-source `Apache-2.0` core emits machine-readable `SARIF 2.1.0` results runnable outside proprietary SaaS platforms.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Discovered via `srx doctor` and never bundled in Sharbh release archives. Runs strictly inside a **Tier 1 microVM or Tier 2 namespace+Landlock `srx-sandbox`** with `Airgap-Local` egress (or allowlisted loopback target only) and emits **`SARIF 2.1.0`** into `srx-audit.db`.
* **PoC-gated verification built natively for Rust/workspace targets:** Pairs deterministic Tier 0 checks (`ast-grep-core`), Tier 1 `cargo-fuzz`/`bolero` crash reproducers, and Tier 2 isolated exploit-verification lanes without Python orchestration.
* **Resource Lease Broker control:** Tracks ephemeral sandbox CPU/RAM and lifetime limits centrally so runaway pentest containers cannot starve editors or live PTYs.

### Structural Weaknesses Sharbh Refuses to Inherit
* No dynamic exploit scripts executed directly on the host OS or with inherited host credentials/sockets.
* No dependence on `usestrix.com` or managed cloud SaaS for solo local verification.
* No Python + Docker orchestration required in Sharbh's core ADE runtime.

---

## Primary Sources

* [usestrix/strix GitHub Repository](https://github.com/usestrix/strix)
* [Strix Releases (`v1.8.1`)](https://github.com/usestrix/strix/releases)
* [Strix Official Website](https://strix.ai)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
