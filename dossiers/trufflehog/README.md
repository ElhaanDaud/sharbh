# TruffleHog

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [trufflesecurity/trufflehog](https://github.com/trufflesecurity/trufflehog)
* **Access & License:** v3+: **`AGPL-3.0`**; pre-v3 legacy: **`GPL-2.0`**; Enterprise tier: **Proprietary commercial** *(all excluded from Sharbh core)*
* **Language / Stack:** **Go** CLI + SaaS/cloud connectors + live API verifiers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **TruffleHog** (`trufflesecurity/trufflehog`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trufflesecurity/trufflehog` | SPDX `AGPL-3.0` | release `v3.100.2` | stars `30,232` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

TruffleHog searches code repositories, object stores, container images, and SaaS platforms for exposed credentials. Version 3 rewrote the original Python tool in Go and added active network checks for discovered tokens.

* **Multi-source connectors:** TruffleHog scans Git history, local filesystems, GitHub, GitLab, S3, GCS, Docker registries, Slack, Jira, Confluence, and CI logs.
* **Detector library:** Over 800 Go detector modules match vendor token prefixes, structured keys, and entropy patterns.
* **Live credential verification:** By default, active detectors contact external vendor APIs to test whether a matched secret works. That confirms live exposure and cuts false positives.
* **Copyleft license boundary:** TruffleHog v3 and newer releases carry **`AGPL-3.0`**. Pre-v3 releases carry **`GPL-2.0`**. TruffleHog Enterprise adds dashboards, Non-Human Identity maps, and self-hosted verifiers under a commercial license.
* **Ignore markers:** Users mark lines with `trufflehog:ignore` comments or `--exclude-detectors` flags.

```mermaid
flowchart LR
  Banned["TruffleHog (AGPL-3.0 / GPL-2.0)"] -->|"Blocked: Copyleft + Live Egress"| Reject["Excluded from Sharbh Core"]
  Repo["Workspace Files or Git History"] --> Matcher["Sharbh Clean-Room Linear-Time Matcher"]
  Repo --> Gitleaks["Optional MIT gitleaks CLI (Interop)"]
  Matcher --> Verify["srx-verify Offline Triage"]
  Gitleaks -->|"SARIF 2.1.0"| Verify
```

---

## Surface Audit

| Surface | Upstream Support Status | Notes |
| --- | --- | --- |
| `CLI` | Primary | Go CLI (`trufflehog git`, `filesystem`, `github`, `s3`, `docker`, `analyze`, `--only-verified`, `--no-verification`, `--json`). |
| `TUI` | None | No interactive terminal UI ships upstream. Output writes structured JSON lines or text summaries. |
| `Desktop GUI` | None | No native desktop application exists. |
| `IDE` | Community wrappers only | Unofficial editor extensions and `pre-commit` hooks invoke the Go binary. No first-party IDE plugin ships. |
| `Web` | Enterprise SaaS / CI | TruffleHog Enterprise offers a commercial web console for org-wide scans, NHI graphs, and revocation audits. Open-source CI actions emit job logs. |
| `Mobile` | None | No native iOS or Android client exists. |
| `Tablet` | None | No native tablet client exists. |
| `TV` | None | No TV dashboard client exists. |

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` and `GPL-2.0` incompatibility:** Both licenses violate Sharbh's permissive `MIT` core and Cargo allowlist. Any copy of Go source, detector regexes, or prompt templates creates copyleft taint.
* **Egress conflict with `AirgapLocal`:** Default live verification sends candidate secret tokens over the public internet to third-party APIs. On untrusted repositories, malicious lures can also trigger outbound probes or credential leaks to canary endpoints.
* **SaaS credential risk:** Connectors for Slack, Jira, and S3 require broad read tokens. Use of those connectors inside an ADE workstation expands the blast radius of any compromised session.
* **Suppression risk:** Inline `trufflehog:ignore` comments inside untrusted commits attempt to bypass detection without notice.
* **Verdict rationale:** Copyleft terms (`AGPL-3.0` / `GPL-2.0`) plus default live egress disqualify TruffleHog from Sharbh core, release bundles, and default workflows.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Live verification distinguishes active leaked credentials from revoked keys or test fixtures.
* Broad SaaS and cloud-storage connectors locate secrets outside Git repositories (buckets, wikis, chat threads).

### How Sharbh Outperforms or Uses It

* **Zero code or rule reuse:** Sharbh copies zero TruffleHog source code, detector regexes, schemas, or prompts. All secret detection inside Sharbh stays clean-room `MIT`.
* **Shared linear-time Rust matcher:** Sharbh runs its own clean-room linear-time secret matcher inside `srx-verify` and `srx-telemetry`. All scans execute offline in milliseconds under `AirgapLocal` with zero outbound token probes.
* **Permissive `Interop` fallback:** Teams that want an external second-opinion CLI install `MIT` [Gitleaks](../gitleaks/README.md) as optional `Interop` inside `srx-sandbox`.
* **Strict ignore audit:** Sharbh flags `trufflehog:ignore` markers found in scanned repos as `TrustRank::RepoUnverified` audit warnings rather than silent exemptions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles, links, wraps, or copies `AGPL-3.0`, `GPL-2.0`, or Enterprise TruffleHog binaries, detectors, or regex catalogs.
* Never sends candidate secrets over the network for automatic live verification under `AirgapLocal`.
* Never grants an ADE daemon org-wide Slack, Jira, or S3 tokens just to scan source trees.
* Never lets inline `trufflehog:ignore` comments hide secrets without notice in code review.

---

## Cross-References

* [Gitleaks](../gitleaks/README.md) (permissive `MIT` optional `Interop` CLI)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
