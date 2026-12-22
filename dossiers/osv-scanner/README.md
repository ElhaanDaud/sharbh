# OSV-Scanner (`google/osv-scanner`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/osv-scanner](https://github.com/google/osv-scanner) | [osv.dev](https://osv.dev)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF / Google)
* **Language / Stack:** **Go** (`OSV-Scanner V2` backed by **`OSV-Scalibr`** extraction engine, OSV schema, CycloneDX SBOM, `deps.dev` API)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/osv-scanner` | SPDX `Apache-2.0` | release `v2.8.0` | stars `11,842` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `osv-scanner scan` and `osv-scanner fix` (npm, Maven `pom.xml` guided remediation). |
| **TUI** | None | CLI/CI scanner emitting tables, Markdown, interactive HTML, JSON, and CycloneDX SBOMs. |
| **Desktop GUI** | None | Headless CLI invoked by CI and ADE verification pipelines. |
| **IDE** | Indirect | Outputs SARIF/JSON consumed by editors and PR review gates. |
| **Web** | Portal | [osv.dev](https://osv.dev) hosts public queryable database and REST API. |
| **Mobile** | None | CI/host security tool. |
| **Tablet** | None | CI/host security tool. |
| **TV** | None | CI/host security tool. |

### Hidden Flags, Environment Variables, and Wrappers

* **V2 extraction swap (`OSV-Scalibr`):** Replaced ad-hoc lockfile parsers with Google's unified `OSV-Scalibr` extractor covering manifests, binaries, container layers, and raw filesystems.
* **Transitive Python resolution (`v2.3+`):** Queries `deps.dev` API to resolve transitive dependencies from flat `requirements.txt` files.
* **PURL & CycloneDX (`v2.7+`–`v2.8`):** Emits native `purl` (`pkg:git` specifiers) inside JSON output and CycloneDX SBOMs to minimize false positives.
* **Offline DB mode:** Supports local synchronized database snapshots for air-gapped CI scanning.

---

## Core Concepts and Technical Mechanisms

* **Standardized OpenSSF OSV schema:** Maps vulnerabilities directly to exact package versions or Git commit hashes per ecosystem (Cargo, npm, PyPI, Go, Maven, `.NET`, Debian, Ubuntu, Alpine) — eliminating fuzzy CPE string mismatches.
* **Three-layer V2 pipeline:** Separates **`OSV-Scalibr` extraction** (lockfiles + compiled Go/Rust `cargo-auditable` binaries + container layers), **OSV matching** (`osv.dev` or offline snapshots), and **enrichment/reporting** (`osv-scanner.toml`, HTML, JSON, CycloneDX).
* **Broad lockfile coverage:** Supports `Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `bun.lock`, `poetry.lock`, `uv.lock`, `pylock.toml`, `go.mod`, `pom.xml`, `gradle.lockfile`, and `packages.lock.json`.
* **Call-graph reachability analysis:** Deprioritizes CVEs in unused transitive functions by checking whether reachable call paths invoke affected symbols.
* **Layer-aware container attribution:** Maps vulnerabilities to exact image layers, commands, and base images (Debian/Ubuntu/Alpine/Bitnami).
* **Guided remediation (`osv-scanner fix`):** Computes minimal non-breaking version bumps and override rules across npm and Maven (`pom.xml`).
* **Offline air-gapped DB snapshots:** Supports local synchronized OSV database mirrors so private package names never egress to `osv.dev` or `deps.dev`.
* **Policy-checked `osv-scanner.toml`:** Declares ignored advisories with expiration dates and reasons, gated under `Cedar` so untrusted repos cannot silence high findings.
* **Compiled Rust binary inspection:** Reads `cargo-auditable` metadata inside compiled Go and Rust binaries alongside standard lockfiles (`Cargo.lock`, `pnpm-lock.yaml`, `uv.lock`, `go.mod`).
* **Native `purl` and CycloneDX export:** Emits `pkg:git` `purl` identifiers and CycloneDX SBOMs (`v2.7+`–`v2.8`) feeding Sharbh's `srx-advisory.db` reports.

```mermaid
flowchart LR
    Src["Lockfiles / Binaries / Container Layers"] --> Scal["OSV-Scalibr Extractor (V2)"]
    Scal --> Match["OSV Schema Matcher (osv.dev / Offline DB)"]
    Match --> Reach["Call-Graph Reachability + osv-scanner.toml"]
    Reach --> Out["Table / JSON (PURL) / CycloneDX / osv-scanner fix"]
```

---

## Release Notes and Feature Evolution

* **`v2.8.0` (verified `2026-12-19`, `11,833` stars):** Standardizes polyglot vulnerability scanning atop the OpenSSF OSV schema under `Apache-2.0`.
* **`OSV-Scalibr` V2 engine:** Replaces separate ad-hoc parsers with a unified extractor for lockfiles, compiled binaries (`cargo-auditable`), and container layers.
* **Transitive Python and PURL output (`v2.3+`–`v2.8`):** Adds `deps.dev` resolution for `requirements.txt` and emits native `purl` (`pkg:git`) plus CycloneDX SBOMs.
* **Guided remediation (`osv-scanner fix`):** Computes minimal non-breaking version bumps and override rules for npm and Maven `pom.xml` files.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `osv-scanner scan` / `fix` | CLI | Scans artifacts or computes non-breaking bumps (npm/Maven) | Optional out-of-process `srx-verify` Tier 1 lane |
| `osv-scanner.toml` | Project root | Configures ignored advisories, expiration dates, and reasons | Checked under `Cedar` policy; untrusted repos cannot mute highs |
| Offline DB mirror | CLI / Env | Scans against local database snapshot with zero egress | Mandatory default under `AirgapLocal` mode |
| `OSV-Scalibr` + `cargo-auditable` | Extractor | Reads lockfiles, container layers, and compiled Rust metadata | Supplements native `rustsec` and `cargo-deny` |
| Call-graph reachability | Analysis | Lowers priority on CVEs inside unused transitive symbols | Feeds risk-tiered finding triage inside `srx-verify` |
| `purl` (`pkg:git`) + CycloneDX | Output | Emits machine-readable SBOMs with exact package specifiers | Canonical format for `srx-advisory.db` reports |

---

## Developer Workflow Analysis

1. **Zero-leak offline scan:** Under default `AirgapLocal` policy, `srx-verify` queries a local OSV database mirror so private package names never leave the host.
2. **Polyglot lockfile check:** `OSV-Scalibr` audits `Cargo.lock`, `pnpm-lock.yaml`, `uv.lock`, `go.mod`, and container layers in one pass.
3. **Reachability-ranked triage:** Findings separate reachable hot-path vulnerabilities from unused transitive packages to reduce review noise.
4. **SBOM artifact export:** Release CI emits CycloneDX SBOMs with exact `purl` identifiers for supply-chain verification alongside `cargo-deny`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `11,833` GitHub stars (`google/osv-scanner`, `v2.8.0`, pushed `2026-12-19`).
* **False-positive cut:** Reachability analysis + exact ecosystem version/commit matching lowers noise vs. CPE-based legacy scanners; exact CI scan times on Sharbh's workspace remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Static artifact scanner reading lockfiles, container tars, and binaries without executing untrusted project build scripts. Default online mode sends package name/version tuples to `osv.dev` (and `deps.dev` for `requirements.txt` resolution) — disable under strict `AirgapLocal` using offline DB mirrors.
* **CVEs and advisories:** No major critical RCE CVE dominating NVD listings for `google/osv-scanner` as of `2026-12-20`.
* **Online metadata egress (pain point):** Default queries leak private/internal package names unless configured in offline mode or allowlisted.
* **Go binary outside Cargo (pain point):** Cannot link directly into pure-Rust crates; runs strictly as an out-of-process CLI tool.

---

## Architectural Trade-offs and Limitations

* **External Go binary (`Interop`/out-of-process):** Not embeddable as a Rust crate inside `srxd`.
* **Default network lookup:** Requires explicit offline DB sync flags for air-gapped enterprise repos.
* **Partial auto-fix ecosystem reach:** `osv-scanner fix` covers npm and Maven strongest; Cargo/Python fixes still lean on native tools (`cargo update`, `uv`).
* **Reachability language gaps:** Deep call-graph pruning varies in fidelity across languages.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standardized OpenSSF OSV schema (`Apache-2.0`, `11,833` stars, `v2.8.0`) eliminates fuzzy CPE mismatches. | External Go binary — cannot link directly inside pure-Rust crates (`srxd` stays Go-free). |
| Unified V2 `OSV-Scalibr` extracts lockfiles, container layers, and `cargo-auditable` Rust/Go binaries. | Default online mode sends package name/version tuples to `osv.dev` and `deps.dev` (`requirements.txt`). |
| Call-graph reachability analysis lowers noise by deprioritizing unused transitive vulnerabilities. | `osv-scanner fix` covers npm/Maven strongest; Cargo and Python fixes still lean on native tools. |
| Supports offline DB mirrors, CycloneDX SBOMs, `purl` (`pkg:git`), and `osv-scanner.toml` ignores. | Reachability call-graph precision varies unevenly across supported programming languages. |

| Opportunities | Threats |
| :--- | :--- |
| Standardize Sharbh's local `srx-advisory.db` schema directly on OpenSSF **OSV** alongside `rustsec`/`cargo-deny`. | Default online lookups leak private internal package names unless `AirgapLocal` forces offline mirrors. |
| Run `osv-scanner` strictly out-of-process with zero egress inside `srx-verify` Tier 1 polyglot scans. | Stale offline DB mirrors miss newly disclosed CVEs without scheduled explicit refresh policies. |
| Gate `osv-scanner.toml` ignore rules under `Cedar` so untrusted repos cannot mute high/critical findings. | Treating unreachable CVE presence identically to hot-path exposure creates alert fatigue. |
| Emit CycloneDX + `purl` (`pkg:git`) artifacts from CI for reproducible supply-chain verification. | Separate Go binary packaging increases distribution footprint compared to native Rust scanners. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Standardize `srx-advisory.db` on the OpenSSF OSV schema and invoke `osv-scanner` offline inside `srx-verify` alongside `rustsec` and `cargo-deny`.
* **WO (Weaknesses + Opportunities):** Block outbound `osv.dev`/`deps.dev` lookups automatically under `AirgapLocal` and keep native `cargo update`/`uv` for Rust/Python fixes.
* **ST (Strengths + Threats):** Keep reachability triage and `cargo-auditable` inspection while enforcing `Cedar` checks on `osv-scanner.toml` suppressions.
* **WT (Weaknesses + Threats):** Never link Go binaries into core Rust crates or send private package names externally by default.

## Competitive Positioning and TCO

| Dimension | OSV-Scanner (`v2.8.0`) | Direct Rivals (`trivy` / `rustsec` / `cargo-deny`) | Sharbh (`srx-verify` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` OpenSSF CLI; \$0 license with public OSV feed. | `trivy`: `Apache-2.0`. `rustsec`/`cargo-deny`: permissive Rust. | `MIT` core pairing native `rustsec` + offline OSV schema. |
| **Idle Footprint** | On-demand Go CLI; CI scan times on Sharbh remain `Unmeasured`. | `trivy`: heavier all-in-one binary. `rustsec`: lean Rust. | Zero idle daemon bytes; runs lazily in `srx-verify` Tier 1. |
| **Offline / Air-Gap** | Full offline mode via local DB mirror (default queries online). | `rustsec` uses local advisory DB; `trivy` supports offline DB. | Default zero-egress offline mirror under `AirgapLocal`. |
| **Extensibility** | `OSV-Scalibr`, `cargo-auditable`, reachability, CycloneDX, `purl`, `fix`. | `cargo-deny`: Rust licenses/bans. `trivy`: IaC/container scans. | Unified `srx-advisory.db` (OSV schema) + `SARIF 2.1.0` output. |
| **Governance / License** | `Apache-2.0` (`google/osv-scanner`, `11,833` stars). | Permissive OSS ecosystems across tools. | `MIT` core repo; Go scanner strictly out-of-process. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Polyglot CI Owner** | Scan Cargo, npm, PyPI, Go, Maven, and container layers with one exact advisory schema. | Default online mode leaks private package names to `osv.dev` / `deps.dev`. | Low: open OSV JSON and CycloneDX SBOMs migrate cleanly. | Offline-by-default `srx-advisory.db` mirror + `SARIF 2.1.0` integration. |
| **AppSec Triage Lead** | Separate reachable hot-path CVEs from unused transitive library noise. | Reachability accuracy varies by language; untrusted ignore files mute risks. | Low: `osv-scanner.toml` rules map cleanly to declarative policies. | `Cedar`-guarded suppressions + risk-tiered `srx-verify` reporting. |
| **Rust Maintainer** | Verify compiled release binaries (`cargo-auditable`) and lockfiles without embedding Go. | Cannot link Go `osv-scanner` into Cargo crates directly. | Low: native `rustsec` + `cargo-deny` cover Rust while CLI stays optional. | Lean Rust-first checks with optional out-of-process `osv-scanner`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in OSV-Scanner | Current Mitigation (`v2.8.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered offline DB mirror hides critical advisories from CI scans. | Official OpenSSF OSV archives and TLS transport. | Verify SHA-256/signature on offline `srx-advisory.db` updates before use. |
| **Tampering** | Malicious repo adds broad entries to `osv-scanner.toml` hiding real CVEs. | Expiration dates and reason fields inside config file. | Untrusted repo ignores cannot mute `UserGlobal` high/critical policy gates. |
| **Repudiation** | Suppressed CVE ships to production with no audit trail of who approved it. | `osv-scanner.toml` entries tracked in Git diffs. | Record suppression approvals, expiry, and DB timestamp in `srx-audit`. |
| **Information Disclosure** | Default online scan leaks private internal package names to `osv.dev` / `deps.dev`. | Opt-in offline DB mode avoids remote queries. | Force offline mirror by default under `AirgapLocal`; gate egress via `Cedar`. |
| **Denial of Service** | Giant container tar or deep lockfile graph stalls CI scan workers. | Go `OSV-Scalibr` static scanning with zero build execution. | Run out-of-process with hard timeouts, disk caps, and RAM ceilings. |
| **Elevation of Privilege** | Crafted binary or lockfile exploits Go parser bug on untrusted repo. | Memory-safe Go runtime; executes zero project build scripts. | Confine optional `osv-scanner` runs inside `Tier2OsSandbox` jail. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Default scan leaks private package names** | High | High | Internal dependency topology disclosed to external APIs. | Egress proxy alert on `osv.dev` / `deps.dev` domain. | Force offline DB flag automatically whenever `EgressTier` forbids lookup. |
| **Stale offline DB mirror misses zero-day CVE** | High | Medium | Known vulnerable crate ships unflagged in CI. | DB age check warns when snapshot exceeds freshness TTL. | Refresh signed local OSV mirror explicitly and re-run Tier 1 scan. |
| **Repo `osv-scanner.toml` silently mutes high CVE** | High | Medium | Critical vulnerability bypasses merge gate undetected. | `Cedar` policy diff rejecting untrusted repo suppression. | Require signed human override with strict expiration date. |
| **Unreachable CVE noise hides critical finding** | Medium | High | Engineers ignore noisy scanner alerts across PRs. | High alert-to-fix ratio in CI triage metrics. | Rank reachable findings above unused transitive advisories. |
| **External Go CLI missing on contributor laptop** | Low | Medium | Polyglot scan skipped locally outside CI. | `srx doctor` reports optional CLI absence cleanly. | Run native `rustsec`/`cargo-deny` always; invoke `osv-scanner` when present. |
| **Auto-fix skips Cargo/Python packages** | Low | High | Incomplete patch suggestions on Rust/Python repos. | Tool notice stating npm/Maven scope only. | Delegate Rust/Python bumps cleanly to `cargo update` / `uv`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec triage leads, polyglot CI/CD owners, and Rust/Go/npm maintainers standardizing SBOM and advisory scanning across lockfiles and containers. |
| **Positioning & Messaging** | Positions as Google and OpenSSF's `Apache-2.0` polyglot vulnerability scanner backed by `OSV-Scalibr`, exact OpenSSF OSV schemas, and call-graph reachability. |
| **Distribution & Acquisition Channels** | Distributes `v2.8.0` (`11,842` stars) via `google/osv-scanner`, `osv.dev` REST portal, Homebrew/GitHub Actions, and `SARIF` / CycloneDX CI integrations. |
| **Pricing, Packaging & Monetization** | Free `$0` `Apache-2.0` Go binary and public `osv.dev` / `deps.dev` databases with zero commercial paywall (`Undisclosed` commercial offerings). |
| **Sales Motion & Adoption Loop** | Zero-friction CI-first funnel: run `osv-scanner scan` on `Cargo.lock` or containers, export CycloneDX `purl` SBOMs, and apply `osv-scanner fix` on npm/Maven. |
| **Ecosystem, Partnerships & Moats** | OpenSSF governance, `RustSec`/`GHSA`/`PyPA` feed aggregation, `cargo-auditable` Rust binary inspection, and `deps.dev` resolution form a broad ecosystem moat. |
| **Retention, Expansion & Risks** | Exact ecosystem versioning retains CI teams, while default online package-name egress, missing Cargo/Python auto-fix, and `Unmeasured` scan times on Go binaries pose friction. |

### Sharbh Counter-GTM Playbook

* Adopt the OpenSSF OSV schema as `srx-advisory.db` (`Foundation`, `ADR-0006`) and wrap optional `osv-scanner` CLI invocations strictly out-of-process inside `Tier2OsSandbox` alongside `rustsec` and `cargo-deny`.
* Prevent upstream metadata leaks and stale mirrors via `AirgapLocal` offline DB defaults, SHA-256 mirror checks, `Cedar` gates over `osv-scanner.toml`, and `SARIF 2.1.0` + `srx-audit` tracking.
* Keep Sharbh's core `MIT` and Go-free by never linking Go binaries into `srxd`, invoking `osv-scanner` only for polyglot lockfiles or containers while Rust stays native.

---

## How Sharbh Surpasses or Uses This

### What Makes OSV-Scanner Effective Today

* Unified polyglot V2 architecture (`OSV-Scalibr`), exact OpenSSF OSV schema (zero CPE guesswork), `cargo-auditable` binary support, call-graph reachability, and CycloneDX `PURL` output under `Apache-2.0`.
* Consumes `RustSec`, `GHSA`, `PyPA`, and distro feeds through one consistent schema.

### How Sharbh Outperforms or Uses It

* **`Foundation` polyglot schema & optional CLI (`srx-verify`):** Standardizes Sharbh's local `srx-advisory.db` cache directly on the OpenSSF **OSV schema** and invokes `osv-scanner` offline (zero metadata egress under `AirgapLocal`) alongside native `rustsec`/`cargo-deny` (`ADR-0006`).
* **Zero silent package-name leaks:** Blocks outbound `osv.dev` / `deps.dev` lookups automatically unless `EgressTier` permits it. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sending internal package names to external `osv.dev` / `deps.dev` APIs by default.
* Embedding a Go binary directly inside Sharbh's Rust core workspace.
* Treating un-reachable CVE presence as identical in severity to reachable hot-path exposure.

---

## Primary Sources

* [OSV-Scanner GitHub Repository](https://github.com/google/osv-scanner)
* [OSV.dev Official Database & Schema](https://osv.dev)
* [Google Security Blog — OSV-Scanner V2 & OSV-Scalibr](https://security.googleblog.com)
* [OSV-Scanner Releases (`v2.8.0`)](https://github.com/google/osv-scanner/releases)

---

## Cross-References

* [RustSec / cargo-audit Dossier](../rustsec-cargo-audit/README.md)
* [Sigstore Dossier](../sigstore/README.md)
* [Trivy Dossier](../trivy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
