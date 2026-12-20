# Gitleaks

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [gitleaks/gitleaks](https://github.com/gitleaks/gitleaks)
* **Access & License:** Core CLI and native TOML rules: **`MIT`**; `gitleaks/gitleaks-action` v2+: **Proprietary commercial EULA**; Semgrep `p/gitleaks` port: **`Semgrep Rules License v1.0`** *(excluded)*
* **Language / Stack:** **Go** (`RE2` regex engine) + TOML rule definitions
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Gitleaks** (`gitleaks/gitleaks`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gitleaks/gitleaks` | SPDX `MIT` | release `v8.30.1` | stars `31,955` | pushed `2026-12-09` | verified `2026-12-20` (`github-api`)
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

---

## Architectural Trade-offs & Limitations

* **Runtime dependency boundary:** Gitleaks requires a separate Go binary on the host. Sharbh does not embed Go runtimes in Rust crates.
* **Allowlist trust hazard:** Repository `.gitleaks.toml`, `.gitleaksignore`, and `gitleaks:allow` comments can hide active leaks. Sharbh marks repo suppressions as `TrustRank::RepoUnverified` and never skips scans without notice.
* **Git 3.0 hash migration:** Fingerprints bound to `SHA-1` commit hashes break when repositories migrate to `SHA-256` object IDs. Allowlists drift unless tools anchor entries to content hashes or rule IDs.
* **License trap outside core:** Developers often confuse `gitleaks-action` v2+ and Semgrep `p/gitleaks` with the `MIT` CLI. Sharbh blocks both non-`MIT` artifacts from core releases.
* **No live verification:** Gitleaks checks pattern and entropy rules offline. It does not call external APIs, so it respects `AirgapLocal` isolation.
* **Verdict rationale:** The `MIT` CLI runs offline and emits `SARIF 2.1.0`. It stays an optional external `Interop` target, never a required runtime.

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
