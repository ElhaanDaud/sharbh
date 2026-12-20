# OSV-Scanner (`google/osv-scanner`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/osv-scanner](https://github.com/google/osv-scanner) | [osv.dev](https://osv.dev)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF / Google)
* **Language / Stack:** **Go** (`OSV-Scanner V2` backed by **`OSV-Scalibr`** extraction engine, OSV schema, CycloneDX SBOM, `deps.dev` API)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/osv-scanner` | SPDX `Apache-2.0` | release `v2.8.0` | stars `11,833` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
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

```mermaid
flowchart LR
    Src["Lockfiles / Binaries / Container Layers"] --> Scal["OSV-Scalibr Extractor (V2)"]
    Scal --> Match["OSV Schema Matcher (osv.dev / Offline DB)"]
    Match --> Reach["Call-Graph Reachability + osv-scanner.toml"]
    Reach --> Out["Table / JSON (PURL) / CycloneDX / osv-scanner fix"]
```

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
