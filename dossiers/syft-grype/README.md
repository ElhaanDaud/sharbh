# Syft / Grype

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anchore/syft](https://github.com/anchore/syft)
* **Access & License:** **Anchore** (`anchore/syft`, `anchore/grype`): **`Apache-2.0`**; separate vulnerability database feed terms apply to Grype DB packs
* **Language / Stack:** **Go** CLI binaries and libraries
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`syft` / `grype` (`anchore/syft`, `anchore/grype`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anchore/syft` | SPDX `Apache-2.0` | release `v1.58.0` | stars `10,095` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Anchore builds `Syft` and `Grype` as a paired SBOM and vulnerability workflow for container images, archives, and source directories.

* **`Syft` SBOM generation:** `Syft` catalogs OS packages and language dependencies and outputs CycloneDX (`JSON` / `XML`) and SPDX (`JSON` / tag-value) SBOMs.
* **`Grype` vulnerability checks:** `Grype` reads container images, filesystems, or `Syft` SBOMs and matches packages against a local vulnerability database.
* **`SARIF 2.1.0` output:** `Grype` exports findings in `SARIF 2.1.0` for CI security tabs and local verification pipelines.
* **Decoupled database updates:** Anchore compiles Grype databases with `Vunnel` from NVD, GHSA, and OS feeds. Callers run `grype db update` or load cached archives offline.
* **Gate 2 complement:** Sharbh generates native Rust SBOMs and `NOTICE` bundles with `cargo-about` and CycloneDX `1.6` in Gate 2. `Syft` and `Grype` complement that pipeline for container images and non-Rust artifacts.

```mermaid
flowchart LR
    Target["Container image or archive"] --> Syft["User-installed syft"]
    Syft --> Sbom["CycloneDX or SPDX SBOM"]
    Sbom --> Grype["User-installed grype"]
    Grype -->|"SARIF 2.1.0"| Verify["srx-verify VerifyLane 2"]
    Gate2["Native cargo-about + CycloneDX 1.6"] --> Verify
```

---

## Surface Audit

| Surface | Upstream Status | Sharbh Replacement or Notes |
| --- | --- | --- |
| `CLI` | `syft` and `grype` Go CLIs with `-o cyclonedx-json`, `-o spdx-json`, `-o sarif`, and `db` subcommands. | `srx doctor` detects both binaries for optional `VerifyLane 2` runs. |
| `TUI` | None. Upstream prints live progress bars and summary tables. | Sharbh displays imported `Grype` matches beside native Gate 2 results in its verification pane. |
| `Desktop GUI` | None in OSS CLIs. Anchore Enterprise UI is commercial. | Sharbh shows SBOM diffs and CVE lists inside its desktop verification view. |
| `IDE` | None upstream. Community wrappers run `syft` and `grype` in terminals. | Sharbh maps `SARIF 2.1.0` findings into inline diagnostics in `srx-editor`. |
| `Web` | None in OSS CLIs. | Sharbh renders read-only SBOM and vulnerability summaries in its local web view. |
| `Mobile` | None. | Sharbh shows Gate 2 SBOM counts and CVE totals on mobile companion views. |
| `Tablet` | None. | Sharbh displays filterable CycloneDX and SPDX component tables in tablet mode. |
| `TV` | None. | Sharbh shows release Gate 2 pass or fail indicators on TV status boards. |

---

## Architectural Trade-offs & Limitations

* **Separate feed terms:** Both Go binaries use `Apache-2.0`. Grype vulnerability database packs aggregate external feeds with separate terms that Sharbh must not redistribute.
* **Go runtime duplication:** `Syft` and `Grype` repeat dependency checks that Sharbh runs in Rust via `cargo-about` and CycloneDX `1.6`.
* **Container focus:** `Syft` targets Linux image layers and OS packages, yet adds extra weight to pure-Rust developer loops.
* **Auto-update network calls:** Default `grype` runs check for database updates online unless configured with `--by-cve` and offline DB flags.
* **Schema drift:** Upstream CycloneDX and SPDX versions evolve apart from Sharbh pinned CycloneDX `1.6` Gate 2 checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Separate `Syft` SBOM generation and `Grype` vulnerability checks allow teams to store and re-scan immutable SBOM artifacts.
* Broad OS and language catalog coverage inspects container images beyond `Cargo.lock`.
* Native CycloneDX, SPDX, and `SARIF 2.1.0` outputs fit standard supply-chain pipelines.

### How Sharbh Outperforms or Uses It

* Sharbh classifies `Syft` and `Grype` as optional **`Interop`** binaries discovered by `srx doctor` and never bundled.
* Sharbh keeps native **`cargo-about` + CycloneDX `1.6`** as the primary Gate 2 pipeline for Rust crates and `NOTICE` bundles.
* `srx-verify` runs `syft` and `grype` out-of-process in **`VerifyLane 2`** inside `srx-sandbox` to inspect container images and polyglot artifacts.
* Sharbh disables online Grype DB updates inside `AirgapLocal` workspaces and records local database checksums in scan envelopes.
* Sharbh ingests `Grype` `SARIF 2.1.0` output beside native RustSec and OSV findings.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sharbh refuses to replace native Rust `cargo-about` and CycloneDX `1.6` Gate 2 checks with external Go binaries.
* Sharbh refuses to bundle Anchore binaries or redistribute Grype vulnerability database feeds.
* Sharbh refuses automatic network DB downloads inside `AirgapLocal` workspaces.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
