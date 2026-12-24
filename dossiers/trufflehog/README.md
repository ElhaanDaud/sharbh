# TruffleHog

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [trufflesecurity/trufflehog](https://github.com/trufflesecurity/trufflehog)
* **Access & License:** v3+: **`AGPL-3.0`**; pre-v3 legacy: **`GPL-2.0`**; Enterprise tier: **Proprietary commercial** *(all excluded from Sharbh core)*
* **Language / Stack:** **Go** CLI + SaaS/cloud connectors + live API verifiers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **TruffleHog** (`trufflesecurity/trufflehog`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trufflesecurity/trufflehog` | SPDX `AGPL-3.0` | release `v3.100.2` | stars `30,255` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Go CLI (`trufflehog git`, `filesystem`, `github`, `s3`, `docker`, `analyze`, `--only-verified`, `--no-verification`, `--json`). |
| **TUI** | None | No interactive terminal UI ships upstream; outputs JSON lines or plain summaries. |
| **Desktop GUI** | None | No standalone native desktop client exists. |
| **IDE** | Partial | Community extensions and `pre-commit` hooks wrap the Go binary; no first-party IDE plugin ships. |
| **Web** | Commercial | TruffleHog Enterprise provides a proprietary web console for org-wide scans, NHI maps, and audit logs. |
| **Mobile** | None | No native iOS or Android client ships. |
| **Tablet** | None | No native tablet client ships. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Live API verification (default ON):** Calls `800+` vendor APIs (e.g., AWS `GetCallerIdentity`) unless explicitly disabled via `--no-verification`.
* **Isolated temp clone (`--clone-path`):** Mitigates `CVE-2025-41390` by cloning local Git repositories into temporary directories away from hostile hooks/configs.
* **`--only-verified`:** Filters output down to credentials confirmed active via outbound HTTP calls.
* **Inline suppressions (`trufflehog:ignore`):** Marks lines inside source files to skip detection; also supports `--exclude-detectors`.

---

## Core Concepts & Technical Mechanisms

TruffleHog scans Git history, filesystems, container registries, and SaaS platforms for leaked secrets. Version 3 rewrote the Python tool in Go and added default live API verification under `AGPL-3.0`.

* **Multi-source connectors:** Scans Git repos, local filesystems, GitHub, GitLab, S3, GCS, Docker registries, Slack, Jira, Confluence, and CI logs.
* **`800+` Go detector modules:** Combines vendor token prefix patterns, structured key parsers, and entropy checks to spot candidate credentials.
* **Active live verification:** Sends matched tokens outbound to provider APIs (e.g., AWS STS) to prove whether credentials remain active and cut false positives.
* **Strong copyleft (`AGPL-3.0`):** TruffleHog `v3+` mandates `AGPL-3.0` (network copyleft); pre-v3 is `GPL-2.0`; Enterprise features are proprietary commercial.
* **Local-repo hardening:** Clones local Git targets into isolated temporary paths (`--clone-path` override) to guard against malicious Git config/hook execution (`CVE-2025-41390`).
* **Verification side-effect risk:** Passing attacker-planted tokens or endpoints outbound creates SSRF and canary-leak exposure (`CVE-2024-43379` class).
* **Inline ignore markers:** Supports `trufflehog:ignore` comments in scanned code, creating bypass risk in untrusted pull requests.
* **Non-Human Identity (Enterprise):** Commercial tier maps active keys into org-wide NHI graphs and revocation dashboards.
* **Strict clean-room wall:** Sharbh copies zero TruffleHog Go code, detector regexes, schemas, or prompt text.
* **Permissive alternative (`Gitleaks`):** Teams seeking an optional external CLI install `MIT`-licensed `gitleaks` out-of-process instead.

```mermaid
flowchart LR
    Banned["TruffleHog v3+ (AGPL-3.0 / Default Live Egress)"] -->|"Blocked"| Reject["Excluded from Sharbh Core"]
    Repo["Workspace Files / Git History"] --> Native["Sharbh Clean-Room Linear-Time Matcher (MIT)"]
    Repo --> Gitleaks["Optional gitleaks CLI (MIT Interop, srx-sandbox)"]
    Native --> Verify["srx-verify Offline Triage (AirgapLocal)"]
    Gitleaks -->|"SARIF 2.1.0"| Verify
```

---

## Release Notes and Feature Evolution

* **`v3.100.2` (verified `2026-12-20`, `30,232` stars):** High-velocity detector additions (`800+` types) under `AGPL-3.0` with ongoing live-verifier hardening.
* **`v3.0` Go rewrite and license shift:** Replaced Python `GPL-2.0` codebase with Go `AGPL-3.0` and introduced live credential verification by default.
* **Security hardening (`CVE-2024-43379`, `CVE-2025-41390`):** Tightened verification request targets and isolated local Git clones to defend against malicious repos.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--no-verification` | CLI flag | Disables outbound vendor API probes | Always offline in Sharbh native matcher |
| `--only-verified` | CLI flag | Emits only live-verified tokens | Not compatible with `AirgapLocal` |
| `--clone-path` | CLI flag | Overrides isolated temp clone target | Mitigates `CVE-2025-41390` repo attacks |
| `trufflehog:ignore` | Inline comment | Suppresses matched line in scan | Flagged `TrustRank::RepoUnverified` in Sharbh |
| `--exclude-detectors` | CLI flag | Skips named detector modules | Excluded; zero TruffleHog rules reused |
| `--json` | CLI flag | Emits JSON lines findings | Sharbh consumes `Gitleaks` `SARIF 2.1.0` instead |

---

## Developer Workflow Analysis

1. **Blocked in Sharbh core:** `srx` never bundles, downloads, or invokes `AGPL-3.0` TruffleHog inside core or release artifacts.
2. **Offline native scan:** `srx-verify` and `srx-telemetry` run Sharbh's clean-room linear-time Rust matcher locally under `AirgapLocal` with zero outbound token probes.
3. **Optional `MIT` second opinion:** Operators who want an external scanner install `gitleaks` (`MIT`) and let `srx-verify` invoke it inside `srx-sandbox`.
4. **Suppression audit:** Any `trufflehog:ignore` comment found inside untrusted code triggers a visible `TrustRank::RepoUnverified` audit warning during review.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `30,232` GitHub stars on `trufflesecurity/trufflehog`, release `v3.100.2`, pushed `2026-12-19`, SPDX `AGPL-3.0`.
* **Detector catalog:** `800+` Go detector modules across cloud, SaaS, and developer platforms.
* **Scan throughput & RSS:** Exact comparisons between TruffleHog Go runtime and Sharbh's clean-room Rust matcher remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Disclosed CVEs:**
  * **`CVE-2024-43379` (verification SSRF/side-effect class):** Malicious tokens or endpoints inside untrusted repos could cause outbound verification probes to hit unintended targets.
  * **`CVE-2025-41390` (local Git execution risk):** Scanning untrusted local repos risked malicious Git config/hook execution, leading upstream to clone into isolated temporary directories.
* **`AGPL-3.0` network copyleft (pain point):** Strong copyleft terms block embedding or wrapping TruffleHog inside permissive `MIT` ADE services or SaaS distributions.
* **`AirgapLocal` egress clash (pain point):** Default live verification transmits candidate secret strings over the public internet during scans.
* **Silent ignore bypasses (pain point):** Inline `trufflehog:ignore` comments in PR diffs attempt to hide leaked keys from automated gates.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`30,232` stars); `800+` detectors; active live verification cuts false positives; broad SaaS/cloud connectors (S3, Slack, Jira, Confluence). |
| **Weaknesses** | `AGPL-3.0` (`v3+`) and `GPL-2.0` (legacy) violate `MIT` allowlist; default live verification violates `AirgapLocal`; disclosed `CVE-2024-43379` and `CVE-2025-41390`; broad SaaS connector tokens expand blast radius. |
| **Opportunities** | Observable UX (low-false-positive secret triage + safe repo cloning) informs Sharbh's clean-room `MIT` offline Rust matcher without license taint. |
| **Threats** | Enterprises accidentally pulling `AGPL-3.0` binaries into hosted services; malicious repo lures turning live verifiers into canary exfiltration triggers. |

### Strategic Takeaways

* **SO:** Keep TruffleHog strictly `Disqualified` while shipping a fast, zero-egress clean-room `MIT` secret matcher inside `srx-verify` and `srx-telemetry`.
* **WO:** Pair the native matcher with optional user-installed `gitleaks` (`MIT` `Interop`) for teams wanting an external CLI second opinion.
* **ST:** Flag `trufflehog:ignore` markers as `TrustRank::RepoUnverified` audit warnings rather than silent bypasses.
* **WT:** Never transmit candidate secret strings outbound under `AirgapLocal` and never grant ADE daemons broad Slack/Jira/S3 tokens.

---

## Competitive Positioning and TCO

| Dimension | `TruffleHog` (`v3.100.2`) | `Gitleaks` | Sharbh Native Matcher | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` / Enterprise SaaS | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core + optional `Gitleaks` |
| **Idle Footprint** | On-demand Go binary | On-demand Go binary | In-process Rust matcher | Zero extra daemon RSS |
| **Offline / Air-Gap** | Needs `--no-verification` | Fully offline | Fully offline (`AirgapLocal`) | Zero outbound secret probes |
| **Extensibility** | `800+` Go detectors + SaaS | TOML rules | Linear-time Rust rules | Clean-room `MIT` + `SARIF 2.1.0` |
| **Governance / Risk** | Copyleft taint + SSRF CVEs | Permissive `MIT` | Full clean-room audit | Zero copyleft / zero egress |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ADE / Product Legal Lead** | Ship secret scanning without `AGPL-3.0` obligations. | `v3+` copyleft blocks hosted or embedded reuse. | High legal risk if bundled. | Clean-room `MIT` Rust matcher + optional `MIT` `gitleaks`. |
| **Air-Gapped Developer** | Catch leaked keys with zero outbound HTTP calls. | Default live verification pings vendor APIs. | Low; disable verification or switch to offline tool. | Always-offline `srx-verify` matcher under `AirgapLocal`. |
| **AppSec Reviewer** | Prevent PR authors from muting secret scanners silently. | Inline `trufflehog:ignore` comments bypass checks. | Low; diff-level policy check. | Mandatory `TrustRank::RepoUnverified` audit warnings. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Fake secret lure triggers probe to attacker canary host. | Hardening after `CVE-2024-43379` restricts targets. | Default live verification still makes external calls. |
| **Tampering** | Malicious repo injects `trufflehog:ignore` or Git hook. | Isolated temp clone (`CVE-2025-41390`). | Inline ignore markers still hide findings unless audited. |
| **Repudiation** | Developer runs `--no-verification` or skips detectors silently. | JSON logs capture run flags if archived. | Needs signed `srx-audit.db` scan receipts. |
| **Information Disclosure** | Candidate real secret transmitted over network to wrong API. | `--no-verification` flag opts out of probes. | Opt-out default creates leak risk on misconfig. |
| **Denial of Service** | Massive repo history or regex backtracking stalls scanner. | Go concurrency + bounded clone paths. | Sharbh uses guaranteed linear-time Rust matching. |
| **Elevation of Privilege** | Malicious local Git config executes arbitrary hook code. | Clones local repos to isolated temp dir. | Any CLI scanning untrusted repos still needs `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` taint inside `MIT` product** | Critical | Low | Licensing breach on release | `cargo-deny` / legal gate | Strictly forbid TruffleHog code, binary, or regex reuse. |
| **Verification SSRF / canary leak** | High | Medium | Internal endpoint probe or leak | Egress proxy deny logs | Block outbound probes via `AirgapLocal`. |
| **Malicious local Git hook execution** | Critical | Low | Host RCE on local scan | `srx-sandbox` / temp clone | Always run repo scanners sandboxed with hooks disabled. |
| **Inline `trufflehog:ignore` bypass** | High | Medium | Exposed key merged to `main` | `srx-verify` suppression audit | Surface as `RepoUnverified` warning requiring sign-off. |
| **Over-broad SaaS connector token** | Critical | Low | Org-wide Slack/Jira/S3 read leak | Token-scope audit | Never store SaaS connector tokens inside ADE daemon. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec teams, DevSecOps engineers, and enterprise security buyers who track leaked secrets and Non-Human Identities across Git and SaaS. |
| **Positioning & Messaging** | High-precision secret scanner with `800+` Go detectors and live vendor API checks to separate active keys from dead test tokens. |
| **Distribution & Acquisition Channels** | Open-source Go CLI (`trufflesecurity/trufflehog`, `30,255` stars, `v3.100.2`), `pre-commit` hooks, IDE wrappers, and TruffleHog Enterprise outreach. |
| **Pricing, Packaging & Monetization** | Dual open-core model: `AGPL-3.0` (`v3+`) and legacy `GPL-2.0` CLI alongside a proprietary Enterprise SaaS console (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Bottom-up CLI scans on Git repos and S3/Slack/Jira connectors convert security teams into Enterprise NHI governance contracts. |
| **Ecosystem, Partnerships & Moats** | Large `800+` detector catalog, broad SaaS connectors, and default live verification built into the Go v3 architecture. |
| **Retention, Expansion & Risks** | Enterprise security lock-in meets `AGPL-3.0` copyleft blocks, `AirgapLocal` outbound probe leaks, and `CVE-2024-43379` / `CVE-2025-41390` risks. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark TruffleHog `Disqualified` to remove `AGPL-3.0` / `GPL-2.0` copyleft taint. Eliminate default outbound secret probes (`AirgapLocal` leaks) and `CVE-2024-43379` SSRF exposure.
* **Migration path to `MIT` pure-Rust crates:** Replace TruffleHog scans with Sharbh's clean-room linear-time Rust secret matcher inside `srx-verify` and `srx-telemetry`. Teams can add user-installed `MIT` `gitleaks` (`Interop`) inside `srx-sandbox`.
* **Auditability & governance counter-messaging:** Keep zero copied regexes or copyleft code inside Sharbh's `Apache-2.0` core, and grant zero org-wide Slack/Jira daemon tokens. Flag every `trufflehog:ignore` comment as `TrustRank::RepoUnverified`.

---

## How Sharbh Surpasses or Uses This

### What Makes TruffleHog Effective Today

* Live verification distinguishes active credentials from revoked tokens or test fixtures, and broad connectors locate secrets beyond Git repos.

### How Sharbh Outperforms or Uses It

* **Zero code or rule reuse (`Disqualified`):** Copies zero TruffleHog Go code, detector regexes, schemas, or prompts; all native secret detection stays clean-room `MIT`.
* **Shared linear-time Rust matcher:** Runs Sharbh's offline matcher inside `srx-verify` and `srx-telemetry` under `AirgapLocal` with zero outbound token probes and linear-time safety.
* **Permissive `Interop` option:** Teams wanting an external second opinion install `MIT` [Gitleaks](../gitleaks/README.md) out-of-process inside `srx-sandbox`.
* **Strict suppression audit:** Flags inline `trufflehog:ignore` markers as `TrustRank::RepoUnverified` warnings rather than silent exemptions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles, links, wraps, or copies `AGPL-3.0`, `GPL-2.0`, or Enterprise TruffleHog binaries, detectors, or regex catalogs.
* Never sends candidate secrets over the internet for automatic live verification under `AirgapLocal`.
* Never grants an ADE daemon org-wide Slack, Jira, or S3 tokens to scan source trees.

---

## Primary Sources

* [trufflesecurity/trufflehog GitHub repository](https://github.com/trufflesecurity/trufflehog)
* [NVD Entry — CVE-2024-43379](https://nvd.nist.gov/vuln/detail/CVE-2024-43379)
* [TruffleHog Releases (`v3.100.2`)](https://github.com/trufflesecurity/trufflehog/releases)

---

## Cross-References

* [Gitleaks Dossier](../gitleaks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
