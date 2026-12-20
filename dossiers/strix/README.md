# Strix

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [usestrix/strix](https://github.com/usestrix/strix)
* **Access & License:** Open-source core **Apache-2.0**; managed cloud platform (`usestrix.com`) **Proprietary**
* **Language / Stack:** **Python** CLI + Docker/containerized dynamic execution + GitHub Actions workflows
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strix** (`usestrix/strix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `usestrix/strix` | SPDX `Apache-2.0` | release `v1.8.1` | stars `81,249` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `strix --target --scan-mode -n` drives headless local and CI security scans. |
| **TUI** | None | Emits scan progress and findings to terminal output. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | Indirect | Integrates via GitHub Actions and `SARIF 2.1.0` reports. |
| **Web** | Partial | Proprietary `usestrix.com` managed cloud dashboard. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Target selection:** `strix --target <dir|repo|url|openapi.yaml|postman://>` (alias `-t`) and `--target-list <file>` accept codebases, live apps, and API specs.
* **Scan depth & CI mode:** `--scan-mode <quick|standard|deep>` balances speed versus exhaustive exploration; `-n` runs non-interactively in CI and scopes changed files.
* **Model config env vars:** `STRIX_LLM="provider/model-name"` and `LLM_API_KEY` select the reasoning model without dedicated CLI flags.

---

## Core Concepts & Technical Mechanisms

Strix deploys autonomous penetration-testing agents that combine static source inspection with live dynamic execution against a running copy of the target application. Its defining design rule is **PoC-gated reporting**: candidate findings are not reported as confirmed until an agent exercises the target dynamically and produces a working Proof-of-Concept (PoC) exploit, after which it proposes a remediation patch.

### Execution Loop

```mermaid
flowchart LR
    A["Target Repo + App Spec"] --> B["Static Recon Agents"]
    B --> C["Hypothesis Queue"]
    C --> D["Ephemeral Container Sandbox"]
    D --> E{"Working PoC?"}
    E -- "Yes" --> F["SARIF 2.1.0 + Patch Proposal"]
    E -- "No" --> G["Drop / Mark Unverified"]
```

* **Dynamic validation:** Reduces false-positive noise common in pure-static SAST scanners by requiring runtime evidence against an actual HTTP/CLI target.
* **CI workflow integration:** Runs headless inside GitHub Actions or container runners, emitting structured vulnerability reports suitable for PR gates.
* **Optional cloud offload:** Connects the open-source CLI to `usestrix.com` for managed sandboxes, scheduling, and dashboards.
* **Multi-target CLI inputs:** Accepts local folders, remote Git repos, live HTTP URLs, OpenAPI/Swagger specs, and Postman UUIDs through `--target` or `--target-list`.
* **Tiered scan depth:** Runs `quick` (PR-diff scoped), `standard`, or `deep` multi-agent explorations controlled by `--scan-mode`.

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

1. **Set model env:** Operator exports `STRIX_LLM` and `LLM_API_KEY` for the scan run.
2. **Launch isolated scan:** Operator invokes `strix --target ./app --scan-mode quick -n` inside an ephemeral container or microVM.
3. **Validate with PoC:** Agent runs exploit hypotheses dynamically and drops unverified candidates lacking working PoCs.
4. **Ingest `SARIF`:** Confirmed findings and patch proposals write `SARIF 2.1.0` reports into `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `81,249` GitHub stars (`usestrix/strix`, release `v1.8.1`, pushed `2026-12-19`).
* **PoC recall & overhead:** Python plus Docker runtime cost and recall versus native `cargo-fuzz`/`bolero` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Dynamic exploit risk:** Misconfigured Docker networking exposes developer LAN services or local sockets to live test payloads.
* **Upstream LLM coupling:** `STRIX_LLM` depends on LiteLLM-compatible provider stacks outside Sharbh's `Disqualified` boundary.
* **Cloud egress split:** Enabling `usestrix.com` uploads proprietary target artifacts off-device.
* **Container fidelity limits:** Apps needing complex IAM or hardware devices fail to boot inside generic local containers.

---

## Architectural Trade-offs & Limitations

* **Python + Docker runtime footprint:** Requires external Python tooling and container daemon orchestration, making it unsuitable for embedding in Sharbh's `<50 MB` idle `srxd`.
* **Dangerous dynamic execution:** Running live exploit payloads requires strict network and filesystem isolation; misconfigured host networking exposes developer LAN services or local sockets.
* **Open-core split:** While the core harness is **Apache-2.0**, the managed cloud control plane is proprietary and sends target artifacts off-device when enabled.
* **Environment fidelity gaps:** Applications needing complex cloud IAM, hardware devices, or external SaaS dependencies often fail to boot inside generic local Docker sandboxes, causing missed vulnerabilities.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enforces a clear empirical gate: findings carry concrete PoC reproduction steps rather than speculative LLM claims.
* Open-source Apache-2.0 core emits machine-readable results that can run outside proprietary SaaS platforms.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Discovered via `srx doctor` and never bundled in Sharbh release archives (Section 17.2). Executes strictly inside a **Tier 1 microVM or Tier 2 namespace+Landlock `srx-sandbox`** with `Airgap-Local` egress (or explicit allowlisted loopback target only) and emits **SARIF 2.1.0** into `srx-audit.db`.
* **PoC-gated verification built natively for Rust/workspace targets:** Inside `srx-verify` + `srx-oracle`, Sharbh pairs deterministic Tier 0 checks (`ast-grep-core`), Tier 1 `cargo-fuzz`/`bolero` crash reproducers, and Tier 2 isolated exploit-verification lanes without requiring Python orchestration.
* **Resource Lease Broker control:** Tracks ephemeral sandbox CPU/RAM and lifetime limits centrally so runaway fuzz/pentest containers cannot starve interactive editing or live PTYs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never executes dynamic exploit scripts directly on the host OS or with inherited host credentials/sockets.
* Never depends on `usestrix.com` or any managed cloud SaaS for solo local verification.
* Never treats Python + Docker orchestration as a mandatory dependency of Sharbh's core ADE runtime.

---

## Primary Sources

* [usestrix/strix GitHub Repository](https://github.com/usestrix/strix)
* [Strix Releases (`v1.8.1`)](https://github.com/usestrix/strix/releases)
* [Strix Official Website](https://strix.ai)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
