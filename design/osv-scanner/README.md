# OSV-Scanner

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/osv-scanner](https://github.com/google/osv-scanner)
* **Access & License:** **Google** (`google/osv-scanner`): **`Apache-2.0`**; aggregated OSV data mixes **`CC0-1.0`** and **`CC-BY-4.0`** upstream licenses (attribute in `NOTICE`)
* **Language / Stack:** **Go** CLI binary and library; open **OSV 1.x** JSON schema
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`osv-scanner` / OSV 1.x schema**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/osv-scanner` | SPDX `Apache-2.0` | release `v2.8.0` | stars `11,833` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Google created `OSV-Scanner` to match project lockfiles against the Open Source Vulnerability (`OSV`) 1.x schema. The OSV ecosystem aggregates advisories from RustSec, PyPI, npm, Go, Maven, GHSA, and Linux distributions into one JSON format.

* **OSV 1.x open schema:** Each advisory record defines an `id`, `modified` timestamp, `affected` package ranges, `severity` scores, and `references` in JSON.
* **Lockfile checks:** The scanner parses manifests and lockfiles across ecosystems (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `go.mod`, `poetry.lock`, `pom.xml`, and `composer.lock`).
* **Offline database mode:** `OSV-Scanner` supports `--offline` and `--download-offline-databases` flags to load local ZIP archives without live queries.
* **Clean-room Sharbh parser:** Sharbh consumes the open OSV 1.x schema through minimal `serde` structs in pure Rust. It does not bundle the Go `osv-scanner` binary.
* **Signed delta packs:** Sharbh syncs ecosystem advisory feeds outside `AirgapLocal` as signed offline delta packs. Each pack carries a SHA-256 manifest and `CC0-1.0` / `CC-BY-4.0` attribution notices.

```mermaid
flowchart LR
    Pack["Signed OSV delta pack"] --> Verify["Signature and SHA-256 check"]
    Verify --> Store["Local advisory store"]
    Lock["Multi-ecosystem lockfiles"] --> Match["Clean-room serde OSV matcher"]
    Store --> Match
    Match --> Out["SARIF 2.1.0 and VerificationEnvelope"]
```

### Critical Dependency Trap (`reqwest`, `native-tls`, `chrono`, and Online Lookups)

Do not pull heavy HTTP or date client crates into `srx-verify` for OSV decode tasks. Avoid per-package online API calls to `api.osv.dev` in every default workflow.

1. Define minimal clean-room `serde` structs for the OSV 1.x schema fields that Sharbh needs.
2. Exclude `reqwest`, `native-tls`, and `chrono` from the OSV matcher crate.
3. Parse RFC 3339 timestamps with lightweight standard or allowlisted pure-Rust logic.
4. Block per-package HTTP queries under `AirgapLocal` so private dependency names never leave the host.
5. Apply signed offline ecosystem delta packs through explicit policy-approved sync commands.

---

## Surface Audit

| Surface | Upstream Status | Sharbh Replacement or Notes |
| --- | --- | --- |
| `CLI` | `osv-scanner` Go CLI with `scan`, `--offline`, `--format sarif`, and `--lockfile` flags. | `srx audit` matches OSV 1.x delta packs locally without the Go binary. |
| `TUI` | None. Upstream emits tables, JSON, or SARIF text. | Sharbh displays cross-ecosystem matches and pack age in its verification pane. |
| `Desktop GUI` | None. | Sharbh groups vulnerable packages by ecosystem in its desktop verification view. |
| `IDE` | None upstream. Community plugins invoke `osv-scanner` externally. | Sharbh emits lockfile diagnostics in `srx-editor` from local OSV snapshots. |
| `Web` | `osv.dev` hosts a web search portal and REST API. | Sharbh shows offline scan results inside its local web workspace view. |
| `Mobile` | None. | Sharbh shows ecosystem summary counts and pack freshness on mobile views. |
| `Tablet` | None. | Sharbh displays filterable advisory lists in the tablet layout. |
| `TV` | None. | Sharbh shows pass, fail, or stale pack states on TV status boards. |

---

## Architectural Trade-offs & Limitations

* **Online privacy leak:** Default `osv-scanner` queries send package names and versions to `api.osv.dev`. Private internal crate or package names leak over the network.
* **Go runtime weight:** The Go binary adds duplicate lockfile parsers and extra archive size compared to a Rust `serde` matcher.
* **Upstream license mix:** Aggregated OSV feeds combine `CC0-1.0` and `CC-BY-4.0` records. Redistribution requires attribution in `NOTICE`.
* **Call-graph limits:** Lockfile checks flag packages present on disk even when code paths never invoke vulnerable functions.
* **Delta pack size:** Full multi-ecosystem archives grow large. Per-ecosystem signed delta packs reduce disk and transfer cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* The OSV 1.x schema unifies vulnerability feeds across dozens of language ecosystems and Linux distributions.
* `OSV-Scanner` matches exact versions from lockfiles rather than noisy heuristic file guesses.
* Its `Apache-2.0` license and open JSON specification permit clean-room Rust implementations.

### How Sharbh Outperforms or Uses It

* Sharbh treats the OSV 1.x schema and data standard as **`Foundation`** and builds a clean-room pure-Rust matcher behind a first-party trait.
* Sharbh keeps `reqwest`, `native-tls`, and `chrono` out of the matcher crate through minimal `serde` structs.
* Sharbh loads signed offline ecosystem delta packs inside `srx-verify` so `AirgapLocal` workspaces keep private dependency names local.
* Sharbh preserves `CC0-1.0` and `CC-BY-4.0` upstream attribution inside `NOTICE`.
* Sharbh emits unified `SARIF 2.1.0` records alongside RustSec results inside one verification envelope.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sharbh refuses per-package online lookups that transmit private dependency names to external APIs.
* Sharbh refuses to pull `reqwest`, `native-tls`, or `chrono` for offline advisory reads.
* Sharbh refuses to bundle a Go scanner binary when minimal Rust `serde` structs match the open schema.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
