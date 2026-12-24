# Gitleaks

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [gitleaks/gitleaks](https://github.com/gitleaks/gitleaks)
* **Access & License:** Core CLI and native TOML rules: **`MIT`**; `gitleaks/gitleaks-action` v2+: **Proprietary commercial EULA**; Semgrep `p/gitleaks` port: **`Semgrep Rules License v1.0`** *(excluded)*
* **Language / Stack:** **Go** (`RE2` regex engine) + TOML rule definitions
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Gitleaks** (`gitleaks/gitleaks`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gitleaks/gitleaks` | SPDX `MIT` | release `v8.30.1` | stars `31,980` | pushed `2026-12-09` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Gitleaks finds hard-coded credentials across Git history, staged files, directories, and `stdin` streams. Its core CLI runs as a single static Go binary with linear-time regular expressions.

* **Go `RE2` matcher:** The engine uses Go `RE2` to avoid exponential regex delays on untrusted files. Rules pair regex patterns with keyword prefilters and Shannon entropy limits.
* **Three scan modes:** The CLI inspects Git commit graphs (`git`), local folders (`dir`), and piped text (`stdin`). The `--redact` flag hides secret bytes in reports.
* **Rule configuration:** Teams customize detectors and allowlists with `.gitleaks.toml` and `.gitleaksignore`. Native upstream rules ship under `MIT`.
* **Standard report output:** Gitleaks writes **`SARIF 2.1.0`**, JSON, CSV, and JUnit outputs. CI platforms and editors read `SARIF 2.1.0` without conversion.
* **`SHA-1` and `SHA-256` drift:** `.gitleaksignore` fingerprints embed Git commit IDs and rule IDs. Legacy `SHA-1` commit entries do not match Git 3.0 `SHA-256` repositories.
* **License split caveats:**
  * Core `gitleaks` CLI and native TOML rules stay `MIT`.
  * `gitleaks/gitleaks-action` v2 and later versions require a proprietary EULA and license keys for multi-repo organizations. Personal GitHub accounts remain free.
  * Semgrep distributes a ported `p/gitleaks` ruleset under `Semgrep Rules License v1.0`. That license bars use by rival developer tools.
* **Legacy and format flags:** Retains legacy `detect` and `protect` aliases alongside `--config`, `--redact`, and `--report-format`.
* **Inline suppression markers:** Reads `gitleaks:allow` comments, which Sharbh flags under `TrustRank::RepoUnverified` instead of honoring silently.
* **Offline `AirgapLocal` posture:** Performs zero network calls during scans inside `srx-sandbox`, matching offline laptop security rules.
* **Unified `srx-verify` ingestion:** Maps `SARIF 2.1.0` reports into `VerificationEnvelope` alongside Sharbh's shared pure-Rust linear-time matcher.

```mermaid
flowchart LR
  Repo["Workspace Files or Git History"] --> Matcher["Sharbh Shared Linear-Time Matcher"]
  Repo --> Optional["Optional MIT gitleaks CLI (srx-sandbox)"]
  Optional -->|"SARIF 2.1.0"| Verify["srx-verify Triage"]
  Matcher --> Verify
  Config[".gitleaks.toml (Read-Only Import)"] -->|"TrustRank::RepoUnverified"| Verify
  Verify --> Gate["Policy Gate and Diff View"]
```

---

## Surface Audit

| Surface | Upstream Support Status | Notes |
| --- | --- | --- |
| `CLI` | Primary | Single Go binary (`gitleaks git`, `gitleaks dir`, `gitleaks stdin`, `--config`, `--redact`, `--report-format sarif`). Hidden/legacy flags (`detect`, `protect`) remain for old scripts. |
| `TUI` | None | No interactive terminal UI ships upstream. Users read plain stdout or JSON tables. |
| `Desktop GUI` | None | No native desktop application exists. |
| `IDE` | Community wrappers only | Third-party VS Code extensions and `pre-commit` hooks call the CLI externally. No official first-party IDE plugin ships. |
| `Web` | CI wrapper only | `gitleaks/gitleaks-action` (v2+ commercial EULA) uploads SARIF results to GitHub Code Scanning web tabs. No standalone web dashboard ships. |
| `Mobile` | None | No iOS or Android client exists. |
| `Tablet` | None | No tablet client exists. |
| `TV` | None | No TV dashboard client exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Primary scan modes:** `gitleaks git`, `dir`, and `stdin` inspect commit graphs, folders, and pipes; legacy `detect` and `protect` flags remain for older scripts.
* **Redaction and format flags:** `--config`, `--redact`, and `--report-format sarif|json|csv|junit` mask secret bytes and emit standard CI output.
* **Suppression files:** `.gitleaks.toml`, `.gitleaksignore`, and inline `gitleaks:allow` comments configure rules and allowlists.

---

## Release Notes and Feature Evolution

* **`v8.30.1` (`pushed 2026-12-09`, `31,955` stars, `MIT` core CLI):** Single static Go `RE2` secret scanner supporting `git`/`dir`/`stdin`, `--redact`, and `SARIF 2.1.0`, separated from commercial `gitleaks-action` v2+ and excluded Semgrep `p/gitleaks`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / File / Comment | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Scan subcommands** | `gitleaks git\|dir\|stdin` | Offline commit, directory, or pipe scans | Optional `srx-verify` `Interop` |
| **Secret redaction** | `--redact` | Masks secret bytes in report output | Mandatory across all sinks |
| **Output format** | `--report-format sarif\|json\|csv\|junit` | Writes `SARIF 2.1.0` reports | Unified `VerificationEnvelope` |
| **Rule configuration** | `--config`, `.gitleaks.toml` | Custom regex, entropy, and allowlists | Read-only import (`TrustRank::RepoUnverified`) |
| **Suppression entries** | `.gitleaksignore`, `gitleaks:allow` | Commit-ID allowlists (`SHA-1` fragile) | Hash-agnostic content digests |

---

## Developer Workflow Analysis

1. **Detect optional CLI:** `srx doctor` checks for a user-installed `MIT` `gitleaks` binary on `PATH`.
2. **Run offline scan:** `srx-verify` executes `gitleaks dir --redact --report-format sarif` inside `AirgapLocal` `srx-sandbox`.
3. **Import rules cautiously:** Sharbh reads `.gitleaks.toml` rules while flagging repo suppressions as `TrustRank::RepoUnverified`.
4. **Keep Git 3.0 parity:** Suppression receipts anchor to normalized rule IDs and content digests rather than `SHA-1` commit IDs.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `31,955` GitHub stars (`gitleaks/gitleaks`, release `v8.30.1`, pushed `2026-12-09`).
* **ReDoS resilience:** Linear-time Go `RE2` avoids exponential stalls on adversarial files.
* **Throughput parity:** Exact speed versus Sharbh's shared pure-Rust linear-time matcher remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Silent-bypass hazard:** Untrusted `.gitleaksignore` or `gitleaks:allow` entries can mask real credentials unless flagged.
* **Git 3.0 hash breakage:** `SHA-1` fingerprints inside `.gitleaksignore` stop matching inside `SHA-256` repositories.
* **License confusion:** Commercial `gitleaks-action` v2+ and Semgrep `p/gitleaks` (`Semgrep Rules License v1.0`) sit outside `MIT`.

---

## Architectural Trade-offs & Limitations

* **Runtime dependency boundary:** Gitleaks requires a separate Go binary on the host. Sharbh does not embed Go runtimes in Rust crates.
* **Allowlist trust hazard:** Repository `.gitleaks.toml`, `.gitleaksignore`, and `gitleaks:allow` comments can hide active leaks. Sharbh marks repo suppressions as `TrustRank::RepoUnverified` and never skips scans without notice.
* **Git 3.0 hash migration:** Fingerprints bound to `SHA-1` commit hashes break when repositories migrate to `SHA-256` object IDs. Allowlists drift unless tools anchor entries to content hashes or rule IDs.
* **License trap outside core:** Developers often confuse `gitleaks-action` v2+ and Semgrep `p/gitleaks` with the `MIT` CLI. Sharbh blocks both non-`MIT` artifacts from core releases.
* **No live verification:** Gitleaks checks pattern and entropy rules offline. It does not call external APIs, so it respects `AirgapLocal` isolation.
* **Verdict rationale:** The `MIT` CLI runs offline and emits `SARIF 2.1.0`. It stays an optional external `Interop` target, never a required runtime.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Static `MIT` Go CLI (`v8.30.1`, `31,955` stars), linear-time `RE2` regex safety, zero network calls, `--redact`, and native `SARIF 2.1.0`, JSON, CSV, and JUnit output. |
| **Weaknesses** | Requires a separate Go binary, `SHA-1` `.gitleaksignore` fingerprints break on Git 3.0 `SHA-256` repos, and untrusted allowlists can hide real leaks. |
| **Opportunities** | Pair Sharbh's shared pure-Rust linear-time matcher with optional `MIT` `gitleaks` `Interop` inside `srx-sandbox` and hash-agnostic suppression receipts. |
| **Threats** | License confusion around commercial `gitleaks-action` v2+ and excluded Semgrep `p/gitleaks` (`Semgrep Rules License v1.0`) creates accidental compliance risk. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Gitleaks` CLI** | `MIT` core (`$0` software license) | Offline `git`, `dir`, and `stdin` secret scanning with `SARIF 2.1.0`. | External Go binary; no live credential verification API calls. |
| **`gitleaks-action` v2+** | Proprietary EULA (free personal; commercial org key, `Undisclosed` price) | GitHub Actions PR scanning wrapper. | Excluded from Sharbh core due to commercial multi-repo EULA. |
| **Semgrep `p/gitleaks`** | `Semgrep Rules License v1.0` (excluded) | Ported ruleset for Semgrep engines. | License bars use by rival developer tools; strictly excluded. |
| **`Sharbh` shared matcher** | `MIT` (`$0` core software) | Zero-subprocess pure-Rust secret scan across all six surfaces and telemetry sinks. | Exact throughput parity vs. Go `RE2` remains `Unmeasured`. |

* **Compliance and TCO note:** Core `gitleaks` CLI is free (`MIT`); multi-repo `gitleaks-action` v2+ commercial pricing is `Undisclosed` in the dossier. Exact speed parity vs. Sharbh's Rust matcher remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Local Developer (Pre-Commit):** Scans staged changes and local folders offline with `gitleaks dir --redact` before pushing commits.
* **Security / AppSec Engineer:** Audits Git commit history (`gitleaks git`) and customizes detectors in `.gitleaks.toml`.
* **Compliance Reviewer:** Separates `MIT` core CLI usage from proprietary `gitleaks-action` v2+ and excluded Semgrep `p/gitleaks` packs.
* **Switching costs:** Low for `.gitleaks.toml` regex rules (read-only import) and `SARIF 2.1.0` pipelines; moderate when migrating legacy `SHA-1` `.gitleaksignore` files to hash-agnostic digests.

---

## STRIDE Threat Model

| Threat | Mechanism in `Gitleaks` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Altered repository rules or wrapper impersonates official `MIT` `gitleaks` binary. | Verify user-installed `gitleaks` via `srx doctor` and isolate out-of-process execution. |
| **Tampering** | Untrusted `.gitleaksignore` or inline `gitleaks:allow` suppresses real credentials silently. | Mark repository allowlists as `TrustRank::RepoUnverified` and emit audit warnings on every skip. |
| **Repudiation** | Legacy `SHA-1` `.gitleaksignore` fingerprints lose provenance on Git 3.0 `SHA-256` migrations. | Anchor Sharbh suppression receipts to normalized rule IDs and keyed content digests. |
| **Information Disclosure** | Omitting `--redact` leaks raw matched secret bytes into terminal logs or `SARIF` reports. | Always invoke `--redact` and block raw secret bytes from logs, `SARIF` snippets, and telemetry. |
| **Denial of Service** | Adversarial diffs trigger backtracking regex stalls in naive matchers. | Use Go `RE2` (when invoking `gitleaks`) and Sharbh's linear-time Rust matcher natively. |
| **Elevation of Privilege** | Commercial wrapper or third-party CI action executes with elevated repository token scope. | Exclude `gitleaks-action` v2+ and run only optional offline `MIT` CLI scans in `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Real secret masked by untrusted `gitleaks:allow`** | High | Medium | `TrustRank::RepoUnverified` warning count | Never skip findings silently; require explicit trusted suppression receipts. |
| **Git 3.0 `SHA-256` breaks `.gitleaksignore` matches** | Medium | Medium | Sudden duplicate alerts after hash migration | Re-anchor suppressions to rule IDs and keyed content digests. |
| **Raw credential printed in stdout or `SARIF`** | High | Low | Secret-redaction sink test | Enforce `--redact` and run Sharbh's shared redactor on all output sinks. |
| **Non-`MIT` rule pack or action enters release** | High | Low | Cargo/archive license audit | Block `gitleaks-action` v2+ and Semgrep `p/gitleaks` from core Sharbh archives. |
| **Go `gitleaks` binary absent on host** | Low | Medium | `srx doctor` `PATH` check | Continue with Sharbh's native shared pure-Rust linear-time secret matcher. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local developers running pre-commit secret scans, AppSec engineers auditing Git history, and compliance teams separating `MIT` CLI from commercial CI tools. |
| **Positioning & Messaging** | Static `MIT` Go binary (`v8.30.1`, `31,980` stars) using linear-time `RE2` regex and entropy rules to emit `SARIF 2.1.0` reports offline. |
| **Distribution & Acquisition Channels** | Open-source `gitleaks/gitleaks` releases, Homebrew and Docker packages, `pre-commit` hooks, and commercial `gitleaks/gitleaks-action` v2+ on GitHub Marketplace. |
| **Pricing, Packaging & Monetization** | Core CLI and native TOML rules stay `MIT` (`$0`); `gitleaks-action` v2+ uses a proprietary EULA (free personal; org pricing `Undisclosed`), while Semgrep `p/gitleaks` is excluded. |
| **Sales Motion & Adoption Loop** | Bottom-up CLI adoption (`gitleaks dir`, `git`, `stdin`) plus `.gitleaks.toml` customization feeds commercial multi-repo GitHub Actions license upsells. |
| **Ecosystem, Partnerships & Moats** | De facto standard `.gitleaks.toml` rule format, `SARIF 2.1.0` compatibility, linear-time `RE2` safety, and zero outbound network calls. |
| **Retention, Expansion & Risks** | Commercial EULA confusion around `gitleaks-action` v2+ creates compliance friction, while `SHA-1` `.gitleaksignore` fingerprints break on Git 3.0 `SHA-256` repositories. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Detect host-installed `MIT` `gitleaks` via `srx doctor` and invoke `gitleaks dir --redact --report-format sarif` out of process inside `srx-sandbox` (`AirgapLocal`).
* **Zero-lock-in local expansion:** Normalize `SARIF 2.1.0` into `VerificationEnvelope`, import `.gitleaks.toml` rules read-only (`TrustRank::RepoUnverified`), and anchor suppressions to hash-agnostic digests alongside `srx-verify` and `srx-telemetry`.
* **Boundary messaging:** Keep `gitleaks` strictly optional while blocking proprietary `gitleaks-action` v2+ and Semgrep `p/gitleaks` from Sharbh's `Apache-2.0` core and preserving Git 3.0 `SHA-256` parity.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Linear-time Go `RE2` execution avoids regex denial-of-service stalls on large diffs and binary fixtures.
* Zero network calls keep local scans compatible with offline builds and air-gapped laptops.
* Standardized `SARIF 2.1.0` reports integrate with code review queues and CI gates.

### How Sharbh Outperforms or Uses It

* **Single shared Rust matcher:** Sharbh builds one shared linear-time secret matcher in pure Rust (`srx-verify` and `srx-telemetry`). All six surfaces, transcript imports, and trace sinks reuse that same matcher without Go subprocess overhead.
* **Optional `MIT` CLI `Interop`:** `srx doctor` detects a host-installed `gitleaks` binary. `srx-verify` runs it out-of-process inside `srx-sandbox` with `AirgapLocal` egress limits and reads `SARIF 2.1.0` output.
* **Read-only `.gitleaks.toml` import:** Sharbh parses `.gitleaks.toml` as read-only input. Imported custom rules extend detection, while repo allowlists and inline `gitleaks:allow` markers emit audit warnings under `TrustRank::RepoUnverified`.
* **Hash-agnostic fingerprints:** Sharbh anchors suppression receipts to normalized rule IDs and keyed content digests, never raw `SHA-1` commit IDs. Receipts stay valid across Git 3.0 `SHA-256` repositories.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles `gitleaks/gitleaks-action` v2+ commercial wrappers or Semgrep `p/gitleaks` (`Semgrep Rules License v1.0`) packs.
* Never obeys untrusted repository `.gitleaksignore` files or `gitleaks:allow` comments as silent bypasses.
* Never prints matched raw secret bytes into terminal logs, `SARIF` snippets, or telemetry labels.
* Never relies on `SHA-1`-only commit allowlists that drift on Git 3.0 `SHA-256` repositories.

---

## Primary Sources

* [gitleaks/gitleaks GitHub Repository](https://github.com/gitleaks/gitleaks)
* [Gitleaks Releases (`v8.30.1`)](https://github.com/gitleaks/gitleaks/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
