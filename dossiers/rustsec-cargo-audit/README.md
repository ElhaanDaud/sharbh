# RustSec and `cargo-audit` (`rustsec/rustsec`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [rustsec/rustsec](https://github.com/rustsec/rustsec) | [rustsec.org](https://rustsec.org)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** *(GitHub classifier reports `NOASSERTION` due to monorepo crates)*
* **Language / Stack:** **Rust** (`rustsec` crate, `cargo-audit` CLI, `advisory-db` TOML/Markdown repo, `cargo-auditable` integration)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rustsec/rustsec` | SPDX `NOASSERTION` | release `platforms/v4.4.1` | stars `2,019` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cargo audit` (including `cargo audit update-db`) scans `Cargo.lock` and auditable binaries. |
| **TUI** | None | CLI/CI reporter and embeddable Rust crate. |
| **Desktop GUI** | None | Feeds CI gates and ADE security badges (`srx-verify`). |
| **IDE** | Indirect | Surfaces advisories through `cargo-deny` / CI diagnostics. |
| **Web** | Portal | [rustsec.org](https://rustsec.org) hosts browsable advisory catalog synced with OSV and GHSA. |
| **Mobile** | None | Build/CI security tooling. |
| **Tablet** | None | Build/CI security tooling. |
| **TV** | None | Build/CI security tooling. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dedicated DB command (`v0.23.0`):** `cargo audit update-db` manages local `advisory-db` Git sync state explicitly (offline-friendly with `--no-fetch`).
* **`abscissa` removal (`v0.23.0`):** Stripped legacy `abscissa` framework dependency from `cargo-audit` for leaner builds and simpler maintenance.
* **Ecosystem companion (`cargo-deny`):** Combines `rustsec` advisories with license allowlists, source/registry pinning, duplicate-version checks, and crate bans via `deny.toml`.
* **Malicious-crate tracking:** `advisory-db` flags removed typosquatted/compromised `crates.io` payloads (for example `pretty-changelog-logger`, `microsoftsystem64`).

---

## Core Concepts and Technical Mechanisms

* **Decoupled `advisory-db` repository:** Stores community-curated `RUSTSEC-YYYY-NNNN` TOML and Markdown files with semver ranges and `CVE` or `GHSA` aliases.
* **Typed advisory categories:** Classifies findings across `memory-corruption`, `denial-of-service`, `unsound`, and `unmaintained` states for deterministic CI triage.
* **Pure-Rust `rustsec` matcher:** Parses `Cargo.lock` dependency graphs directly against a local Git `advisory-db` clone with zero SaaS API calls.
* **Explicit `cargo audit update-db`:** Separates local database synchronization from scans (`v0.23.0`) and supports offline `--no-fetch` execution in `AirgapLocal` CI.
* **Leaner `cargo-audit` binary:** Drops the legacy `abscissa` framework (`v0.23.0`) to simplify builds and shrink tool dependency trees.
* **Static `build.rs` isolation:** Inspects `Cargo.lock` statically without compilation or untrusted `build.rs` script execution on developer machines.
* **Upstream `OSV` and `GHSA` sync:** Publishes advisories continuously so `osv-scanner`, Dependabot, and `Trivy` consume identical Rust vulnerability records.
* **Malicious `crates.io` alerts:** Records removed typosquatted or compromised `crates.io` packages such as `pretty-changelog-logger` and `microsoftsystem64`.
* **Patched semver remediation:** Suggests unaffected upgrade targets for both hard vulnerability hits and informational maintenance warnings.
* **Workspace `cargo-deny` policy:** Enforces license allowlists, source registries, crate bans, and rationale-tagged `ignore` rules inside `deny.toml`.
* **Embedded `cargo-auditable` manifests:** Stores compressed dependency lists inside compiled `ELF`, `Mach-O`, and `PE` binaries for post-build verification.
* **Non-Cargo `srx-verify` pairing:** Complements `rustsec` with `srx-advisory.db` freshness checks, `osv-scanner`, and SBOM audits for `scanner.c` and `simdutf`.

```mermaid
flowchart LR
    Db["rustsec/advisory-db (TOML + MD)"] --> Crate["rustsec Crate (Local Git Clone)"]
    Lock["Cargo.lock / cargo-auditable Binary"] --> Crate
    Crate --> Audit["cargo-audit CLI (v0.23+)"]
    Crate --> Deny["cargo-deny (deny.toml Licenses + Bans)"]
    Db --> Osv["OSV / GHSA Upstream Sync"]
```

---

## Release Notes and Feature Evolution

* **`platforms/v4.4.1` (verified `2026-12-17`, `2,018` stars):** Maintains the canonical `rustsec/rustsec` monorepo and `advisory-db` ecosystem synced to OSV and GHSA.
* **`cargo audit update-db` (`v0.23.0`):** Splits local `advisory-db` Git updates into an explicit command supporting offline `--no-fetch` runs.
* **Leaner dependency tree (`v0.23.0`):** Removes legacy `abscissa` framework dependencies from `cargo-audit` for simpler builds and smaller binaries.
* **Malware and remediation hints:** Tracks removed compromised `crates.io` payloads and suggests patched non-vulnerable semver targets.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cargo audit update-db` / `--no-fetch` | CLI | Updates or skips remote `advisory-db` Git fetch | Offline default inside `AirgapLocal` CI |
| `deny.toml` (`cargo-deny`) | Repo root | Enforces license allowlist, bans, sources, advisories | Mandatory workspace gate (`MIT` core) |
| `cargo-auditable` manifest | Build artifact | Embeds compressed dependency list inside binary | Used on release ELF/Mach-O/PE builds |
| `advisory-db` local clone | Cache path | TOML + Markdown `RUSTSEC-YYYY-NNNN` entries | Mirrored into rebuildable `srx-advisory.db` |
| `ignore` entries with rationale | `deny.toml` | Suppresses specific advisories when justified | Requires expiry date and maintainer note |

---

## Developer Workflow Analysis

1. **Pre-commit and CI scan:** `cargo-audit` and `cargo-deny` inspect `Cargo.lock` offline without executing untrusted `build.rs` scripts.
2. **License and source check:** `deny.toml` rejects copyleft, source-available, and unapproved registry sources before merge.
3. **Polyglot + C/C++ pairing:** `srx-verify` pairs `rustsec` with `osv-scanner` and non-Cargo SBOM checks covering `scanner.c` and `simdutf`.
4. **Freshness check:** `srx-advisory.db` records local mirror timestamps so air-gapped teams spot stale advisory snapshots early.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `2,018` GitHub stars (`rustsec/rustsec`, pushed `2026-12-17`); canonical advisory source for the Rust ecosystem.
* **Scan speed:** Local `Cargo.lock` matching completes in sub-second time once `advisory-db` is cloned; exact offline cache timings inside `srx-verify` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Reads `Cargo.lock` statically without executing `build.rs` scripts or untrusted workspace code. Offline `--no-fetch` mode avoids outbound network egress.
* **Ecosystem toolchain CVE lesson (`CVE-2026-5222`):** Cargo itself had a sparse-registry URL normalization flaw risking auth-token exposure under niche multi-registry setups — underscoring that build-tool versions must be audited alongside crate lockfiles.
* **Unmaintained noise (pain point):** Informational `unmaintained` advisories on transitive crates occasionally break strict CI pipelines unless explicitly triaged with justification comments.
* **Non-Cargo blind spot (pain point):** `cargo-audit` / `cargo-deny` cannot inspect bundled C/C++/Zig dependencies (`libghostty-vt`, `simdutf`, `scanner.c`), requiring separate SBOM checks.

---

## Architectural Trade-offs and Limitations

* **Cargo-only scope:** Leaves npm, Python, Go, OS packages, and C/C++ vendored code to `osv-scanner` and non-Cargo SBOM gates.
* **No call-graph reachability:** Reports version presence in `Cargo.lock`, even when vulnerable functions are unused at runtime.
* **Manual Git DB freshness:** Air-gapped deployments must mirror `advisory-db` periodically into local caches (`srx-advisory.db`).
* **Advisory latency:** Novel zero-days appear only after community or GHSA publication.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Canonical `MIT OR Apache-2.0` Rust vulnerability DB (`2,018` stars); offline `--no-fetch` scans; zero `build.rs` execution; syncs natively with OSV and GHSA; tracks `crates.io` malware. |
| **Weaknesses** | Cargo-only blind spot misses C/C++/Zig vendored deps; no call-graph reachability analysis; `unmaintained` warnings create CI noise. |
| **Opportunities** | Anchors Sharbh's offline `srx-advisory.db` alongside `osv-scanner` and `cargo-deny` for deterministic supply-chain gating. |
| **Threats** | Build-tool vulnerabilities (`CVE-2026-5222` in Cargo sparse-registry URLs) escape lockfile-only scans; zero-day lag before publication. |

### Strategic Takeaways

* **SO:** Mirror `advisory-db` into `srx-advisory.db` with `cargo-audit --no-fetch` and `cargo-deny` for fast offline CI gates.
* **WO:** Pair `rustsec` with `osv-scanner` and non-Cargo SBOM checks to close C/C++/Zig blind spots.
* **ST:** Pin and audit `cargo`/`rustc` toolchain versions alongside `Cargo.lock` (`CVE-2026-5222` lesson).
* **WT:** Require expiry dates and explicit rationale on every `deny.toml` `ignore` entry.

---

## Competitive Positioning and TCO

| Dimension | `rustsec` / `cargo-audit` | Alternatives (`osv-scanner`, `Trivy`, SaaS SCA) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | SaaS SCA bills per seat/repo | Zero license fee; CI-native |
| **Idle Footprint** | `0 MB` in `srxd`; sub-second CLI scan | `Trivy` larger binary/DB cache | Offline `srx-verify` Tier 1 gate |
| **Offline / Air-Gap** | Full via local Git `advisory-db` + `--no-fetch` | SaaS requires outbound repo uploads | `AirgapLocal` zero-egress default |
| **Extensibility** | Rust crate + `cargo-deny` + `cargo-auditable` | `osv-scanner` adds polyglot/reachability | Combined `rustsec` + `osv-scanner` |
| **Governance / License** | `MIT OR Apache-2.0` (community curated) | Proprietary SaaS scoring | `MIT` core + timestamped cache |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Maintainer** | Block known CVEs and copyleft crates in CI | `unmaintained` noise breaks strict builds | Low; standard `Cargo.lock` + `deny.toml` | Triaged expiry-tracked ignores |
| **Air-Gapped Security Lead** | Audit Rust lockfiles with zero outbound leaks | SaaS SCA uploads private dependency trees | Low; Git mirror syncs offline | Local `srx-advisory.db` + freshness alert |
| **Release Engineer** | Prove shipped binaries match audited graphs | Bundled C/C++ deps escape `Cargo.lock` | Low with `cargo-auditable` + SBOM | Dual Cargo + non-Cargo SBOM gate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised mirror serves fake `advisory-db` | Git TLS/commit signing on DB mirror updates | Compromised mirror maintainer key |
| **Tampering** | Malicious PR adds silent `ignore` in `deny.toml` | Code-review gate + expiry/rationale check | Human reviewer misses broad ignore |
| **Repudiation** | Unrecorded waiver hides vulnerable crate | Audit timestamp + author in `deny.toml` Git log | Stale local DB without check date |
| **Information Disclosure** | Online lookup leaks private crate names | Offline `--no-fetch` mirror in `AirgapLocal` | Enabled fetch in misconfigured CI |
| **Denial of Service** | Unbounded advisory clone stalls CI startup | Cached shallow mirror + `srx-advisory.db` | Slow first clone on poor links |
| **Elevation of Privilege** | Typosquatted `crates.io` crate executes `build.rs` | Lockfile scan + malware advisory flags | Zero-day malicious publish |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale local `advisory-db` hides new CVE** | High | Medium | Release pipeline blind spot | Freshness age warning in `srx-advisory.db` | Refresh mirror and rerun CI gate |
| **Non-Cargo C/C++ CVE missed** | High | Medium | Bundled native libs | Non-Cargo SBOM + `osv-scanner` gate | Patch vendored source and rebuild |
| **Cargo toolchain flaw (`CVE-2026-5222`)** | High | Low | Registry auth token leak | Toolchain version audit in CI | Upgrade `rustup` stable baseline |
| **Permanent `ignore` rots in `deny.toml`** | Medium | Medium | Accepted risk outlives fix | Expiry date check in CI | Re-evaluate and remove ignore |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust maintainers, air-gapped security leads, and release engineers who audit `Cargo.lock` graphs and compiled ELF/Mach-O/PE binaries (`cargo-auditable`). |
| **Positioning & Messaging** | Canonical community-curated Rust vulnerability database (`RUSTSEC-YYYY-NNNN`) and offline `cargo-audit` CLI (`v0.23.0`) that executes zero `build.rs` code. |
| **Distribution & Acquisition Channels** | `crates.io`, `rustsec/rustsec` GitHub (`2,019` stars, `platforms/v4.4.1`), `rustsec.org` portal, `cargo-deny` CI actions, and native OSV/GHSA upstream sync. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0 OR MIT` open-source tools and `advisory-db` (GitHub API reports `NOASSERTION` due to monorepo crate layout); zero SaaS billing. |
| **Sales Motion & Adoption Loop** | Standard Rust CI hygiene drives universal `cargo audit` and `cargo-deny` adoption across open-source and enterprise `Cargo.lock` pipelines. |
| **Ecosystem, Partnerships & Moats** | Deep RustSec Foundation stewardship, continuous OSV/GHSA sync, `crates.io` malware alerts, and `cargo-auditable` adoption make it the ecosystem standard. |
| **Retention, Expansion & Risks** | Cargo-only blind spot misses C/C++/Zig deps (`scanner.c`, `simdutf`), `unmaintained` noise breaks strict CI, and build-tool flaws (`CVE-2026-5222`) escape lockfile scans. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait attribution:** Integrate `rustsec`, `cargo-audit` (`--no-fetch`), and `cargo-deny` (`deny.toml`) as `Foundation` inside `srx-verify` (`ADR-0006`) under `MIT OR Apache-2.0` attribution.
* **Fallback hedge and supply-chain governance:** Mirror `advisory-db` into `srx-advisory.db` with staleness timestamps for `AirgapLocal`, and enforce expiry-dated `ignore` rules. Audit `cargo`/`rustc` versions (`CVE-2026-5222`), and pair with `osv-scanner` plus non-Cargo C/C++/Zig SBOM gates.
* **Boundary messaging:** Consume the canonical RustSec intelligence plane rather than a duplicate Rust CVE feed. Keep Sharbh's core `MIT` codebase whole.

---

## How Sharbh Surpasses or Uses This

### What Makes RustSec and `cargo-audit` Effective Today

* Canonical `MIT OR Apache-2.0` Rust vulnerability intelligence syncing natively with OSV and GHSA, supporting fully offline CI scans.
* Clean remediation hints (`v0.23+`) and malware-removal tracking directly on `crates.io`.

### How Sharbh Outperforms or Uses It

* **`Foundation` supply-chain gate (`srx-verify` + CI):** Combines `rustsec` / `cargo-audit` / `cargo-deny` (`deny.toml`) for Rust crates with `osv-scanner` for polyglot repos and Sharbh's non-Cargo SBOM gate for C/C++/Zig helpers (`ADR-0006`).
* **Rebuildable `srx-advisory.db` cache:** Mirrors advisories locally with timestamped freshness warnings so air-gapped workspaces audit dependencies deterministically without leaking repo metadata. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on `Cargo.lock` scans alone while ignoring bundled C/C++/Zig code (`scanner.c`, `simdutf`).
* Allowing un-triaged `ignore` entries in `deny.toml` without explicit expiry or rationale.
* Unaudited build-tool (`cargo`/`rustc`) version drift (`CVE-2026-5222` lesson).

---

## Primary Sources

* [RustSec GitHub Repository](https://github.com/rustsec/rustsec)
* [RustSec Official Advisory Portal](https://rustsec.org)
* [RustSec Advisory Database](https://github.com/rustsec/advisory-db)
* [Rust Blog — CVE-2026-5222](https://blog.rust-lang.org)

---

## Cross-References

* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [Sigstore Dossier](../sigstore/README.md)
* [Trivy Dossier](../trivy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
