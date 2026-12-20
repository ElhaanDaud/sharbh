# RustSec and `cargo-audit` (`rustsec/rustsec`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [rustsec/rustsec](https://github.com/rustsec/rustsec) | [rustsec.org](https://rustsec.org)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** *(GitHub classifier reports `NOASSERTION` due to monorepo crates)*
* **Language / Stack:** **Rust** (`rustsec` crate, `cargo-audit` CLI, `advisory-db` TOML/Markdown repo, `cargo-auditable` integration)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rustsec/rustsec` | SPDX `NOASSERTION` | release `platforms/v4.4.1` | stars `2,018` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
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

* **Decoupled advisory data plane (`advisory-db`):** Stores community-curated `RUSTSEC-YYYY-NNNN` TOML+Markdown files mapped to affected semver ranges, categories (`memory-corruption`, `unmaintained`, `denial-of-service`, `unsound`), and CVE/GHSA aliases.
* **Cross-ecosystem sync:** Publishes advisories continuously into **OSV** and **GitHub Advisory Database** so `osv-scanner`, Dependabot, and Trivy consume identical Rust data.
* **Pure-Rust `rustsec` matcher crate:** Parses `Cargo.lock` dependency graphs directly against local Git `advisory-db` clones — zero SaaS API calls needed during air-gapped CI builds.
* **Remediation guidance (`v0.23+`):** Suggests unaffected patched crate versions for both hard vulnerabilities and informational warnings.
* **Binary auditability:** Pairs with `cargo-auditable` to embed compressed dependency manifests inside compiled ELF/Mach-O/PE release artifacts.

```mermaid
flowchart LR
    Db["rustsec/advisory-db (TOML + MD)"] --> Crate["rustsec Crate (Local Git Clone)"]
    Lock["Cargo.lock / cargo-auditable Binary"] --> Crate
    Crate --> Audit["cargo-audit CLI (v0.23+)"]
    Crate --> Deny["cargo-deny (deny.toml Licenses + Bans)"]
    Db --> Osv["OSV / GHSA Upstream Sync"]
```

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
