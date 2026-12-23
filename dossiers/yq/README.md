# yq

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [mikefarah/yq](https://github.com/mikefarah/yq) *(`mikefarah.gitbook.io/yq`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go.mod`) portable YAML, JSON, XML, CSV, TOML, HCL, and properties processor (`participle/v2`, `envsubst`, `orderedmap`, `go-ini`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **yq** (`mikefarah/yq`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mikefarah/yq` | SPDX `MIT` | release `v4.55.1` | stars `16,515` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `yq` single Go binary across Linux, macOS, and Windows plus bundled GitHub Action (`action.yml`, `github-action/`). |
| **TUI** | None | Streaming filter CLI only. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Root repo ships `.claude`, `AGENTS.md`, and `CLAUDE.md` configs for AI-assisted development. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Path-write restriction (`v4.54.3`):** Restricts `--split-exp` output paths to the current directory by default; requires explicit `--security-allow-write-any-path` on trusted input to write elsewhere.
* **jq-style string operators (`v4.55.1`):** Adds `startswith(str)` and `endswith(str)` operators (`#2990`) plus Go `1.27` scanner build compatibility (`#3035`).
* **YAML alias hygiene (`v4.54.3`):** Preserves YAML aliases across documents inside one stream without leaking anchors across separate files (`#2956`).
* **GitHub Action packaging:** Ships first-party `action.yml` and `Dockerfile.dev` alongside `acceptance_tests/`.

---

## Core Concepts and Technical Mechanisms

* **Multi-format AST processor:** Parses YAML, JSON, XML, CSV, TOML, HCL, and properties into one ordered tree using `participle/v2` (`v2.1.4`), `orderedmap` (`v1.10.0`), `utfbom` (`v1.2.0`), and `go-ini` (`v1.67.0`).
* **Comment- and style-preserving edits:** Keeps YAML comments, key order, and formatting intact when updating manifests in place (`-i`).
* **Environment substitution (`envsubst`):** Links `github.com/a8m/envsubst` (`v1.4.3`), requiring strict opt-in gating when processing untrusted templates so host secrets never expand silently.
* **Split-output path confinement (`v4.54.3`):** Default-denies path escapes from `--split-exp` unless callers pass `--security-allow-write-any-path`.
* **External Go subprocess model:** Running `yq` from shell pipelines incurs process spawning, Go runtime startup, and cross-shell quoting bugs.
* **Why Sharbh supersedes `yq`:** Sharbh transforms YAML, JSON, and TOML **natively in pure Rust** inside `srx` and `crates/srx-xtask` (`AGENTS.md` Section 1) with strict schema validation, duplicate-key rejection, and zero Go subprocess spawns.

```mermaid
flowchart LR
    File["YAML / JSON / TOML Manifest"] --> Parse["Pure-Rust Bounded Parser (MIT)"]
    Parse --> Policy["Schema + Duplicate-Key Guard"]
    Policy --> Out["Canonical Output (Zero yq Spawn)"]
```

---

## Release Notes and Feature Evolution

* **`v4.55.1` (`2026-12-13`, pushed `2026-12-23`, `16,516` stars, `MIT`):** Adds jq-style `startswith(str)` and `endswith(str)` operators (`#2990`), fixes Go `1.27` scanner compatibility (`#3035`), and updates dependencies.
* **`v4.54.3` (`2026-11-09`):** Fixes cross-file YAML anchor leaks (`#2956`) and confines `--split-exp` output paths to the current directory by default unless `--security-allow-write-any-path` is set.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/mikefarah/yq/v4`, `LICENSE` (`MIT`, Copyright 2017 Mike Farah).
* **Key dependencies:** `envsubst v1.4.3`, `participle/v2 v2.1.4`, `utfbom v1.2.0`, `orderedmap v1.10.0`, `fatih/color v1.19.0`, `go-ini v1.67.0`.
* **Repo tooling:** `action.yml`, `.golangci.yml`, `.goreleaser.yaml`, `AGENTS.md`, `CLAUDE.md`, `SECURITY.md`.

---

## Developer Workflow Analysis

1. **Pure-Rust manifest edits:** Keep all internal YAML, JSON, and TOML transformations inside `srx-xtask` Rust code rather than shelling out to `yq`.
2. **Disable YAML alias bombs & anchor leaks:** Bound YAML alias expansion depth and isolate document anchors per file (matching `v4.54.3`).
3. **Confine file writes:** Never allow expression-driven writes outside the active CoW worktree root (hardening beyond `--split-exp`).
4. **Gate env substitution:** Refuse expanding host environment variables inside untrusted YAML files.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,516` stars and `1,020` forks on `mikefarah/yq` (`MIT`), release `v4.55.1`.
* **Transform benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary path write (`< v4.54.3`):** Earlier `--split-exp` expressions could write outside the current directory before `v4.54.3` added default confinement.
* **Host env leakage via `envsubst`:** Running `envsubst` expressions on untrusted YAML inputs can expand and disclose environment secrets.
* **YAML alias/anchor DoS ("billion laughs"):** Unbounded alias expansion in YAML files can trigger memory exhaustion unless capped.
* **User pain points:** Separate binary from `jq` with subtle expression differences; cross-shell quoting friction in CI scripts; external Go binary drift.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`16,516` stars), multi-format support (YAML/JSON/XML/TOML/CSV/HCL), comment preservation, active `2026` releases (`v4.55.1`), path-write hardening (`v4.54.3`), and `AGENTS.md`/`CLAUDE.md`.
* **Weaknesses:** External Go CLI requiring shell quoting; `envsubst` secret-expansion hazard; YAML alias complexity; subtle divergence from `jq` syntax.
* **Opportunities:** Sharbh provides safe, bounded pure-Rust YAML/JSON/TOML edits natively across `srx-xtask` and workspace tooling.
* **Threats:** Unified pure-Rust config libraries and `nushell` reduce demand for standalone Go YAML processors inside automated toolchains.

---

## Competitive Positioning and TCO

| Dimension | yq (`v4.55.1`) | Sharbh Config Engine (`srx-xtask` / `MIT`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`go.mod`) CLI | Pure Rust (`Edition 2024`) |
| Formats | YAML, JSON, XML, CSV, TOML, HCL | YAML, JSON, TOML (typed Rust) |
| Write confinement | Current dir default (`v4.54.3`) | Strict CoW worktree root |
| Env expansion | Built-in `envsubst` | Disabled on untrusted configs |
| Invocation | Shell subprocess | In-process library call |

* **Operational TCO:** Eliminates installing and versioning both `yq` and `jq` across CI images and developer laptops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CI / DevOps engineer:** Wants deterministic, comment-safe YAML/TOML/JSON updates inside automation pipelines without quoting bugs.
* **Platform operator:** Wants path-confined outputs (`v4.54.3+`) and clean anchor scoping across multi-document Kubernetes manifests.
* **Security team:** Wants zero ambient `envsubst` secret expansion and bounded YAML alias parsing inside untrusted repos.
* **Switching costs:** Low; `yq` stays available ad hoc for shell pipes while Sharbh internal tooling stays pure Rust.

---

## STRIDE Threat Model

| Category | Risk in yq (`v4.55.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Cross-file anchor leak (`< v4.54.3`) | Isolate parser state per file |
| **Tampering** | `--split-exp` writes outside cwd | Hard-confine writes to CoW worktree |
| **Repudiation** | In-place `-i` edits lack provenance | Review diffs + record in `srx-audit.db` |
| **Information Disclosure** | `envsubst` expands host secrets | Block implicit env expansion |
| **Denial of Service** | YAML alias bomb exhausts RAM | Cap alias expansion + file bytes |
| **Elevation of Privilege** | `--security-allow-write-any-path` abused | Never expose host-write bypass flags |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted YAML triggers alias bomb | OOM crash | High | Size/alias cap | Bound parse bytes and alias count |
| `--split-exp` escapes output dir (`< v4.54.3`) | File overwrite | High | Path check | Pin `v4.54.3+`; confine to worktree |
| `envsubst` injects ambient API key | Secret committed | Critical | Policy lint | Reject env substitution on repo YAML |
| Shell quote error corrupts manifest | Broken CI | Low | Cross-OS test | Execute typed Rust edits in `srx-xtask` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps engineers, Kubernetes operators, and CI authors manipulating YAML/JSON/TOML/XML files from shell scripts and GitHub Actions. |
| **Positioning & Messaging** | Markets a portable command-line YAML, JSON, XML, CSV, TOML, HCL, and properties processor (`v4.55.1`) under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `mikefarah/yq` (`16,516` stars), GitHub releases, `action.yml`, Homebrew, Docker, and OS packages. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI and GitHub Action (`$0`); no commercial SaaS tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption alongside `jq` in Kubernetes/CI/GitOps pipelines with strong `jq`-parity ergonomics. |
| **Ecosystem, Partnerships & Moats** | Broad multi-format reach, comment-preserving YAML writes, bundled GitHub Action, and steady maintenance (`v4.55.1`). |
| **Retention, Expansion & Risks** | Low lock-in; native language/build-tool config engines (`srx-xtask`, `nushell`) absorb scripted edits safely. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Execute YAML, JSON, and TOML transforms natively in pure-Rust `srx-xtask` with zero external Go binary installs or shell quoting.
* **Migration path to pure-Rust MIT Sharbh:** Keep Kubernetes/CI config edits typed, schema-checked, and duplicate-key safe across macOS, Linux, and Windows.
* **Auditability & governance counter-messaging:** Block implicit `envsubst` secret expansion, cap YAML alias bombs, and confine every file write to the CoW worktree (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes yq Effective Today

* Combines `MIT` licensing (`16,516` stars, `v4.55.1`), multi-format YAML/JSON/TOML/XML/CSV support, comment-preserving edits, `v4.54.3` write confinement, and `AGENTS.md`/`CLAUDE.md`.

### How Sharbh Outperforms or Uses It

* **In-process pure Rust:** Parses and transforms YAML/JSON/TOML inside `srx` and `srx-xtask` with zero subprocess overhead.
* **Hardened parser posture:** Enforces file-size limits, alias bounds, duplicate-key rejection, and worktree-scoped writes.
* **Zero secret expansion:** Refuses implicit `envsubst` evaluation on untrusted repository manifests.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing `--split-exp` expressions to write outside workspace roots.
* Expanding ambient environment variables inside untrusted YAML inputs.
* Shelling out to separate `jq` and `yq` binaries for internal automation.

---

## Primary Sources

* [mikefarah/yq Repository (MIT)](https://github.com/mikefarah/yq)
* [yq Documentation](https://mikefarah.gitbook.io/yq/)
* [yq `v4.55.1` Release Notes](https://github.com/mikefarah/yq/releases/tag/v4.55.1)
* [yq `v4.54.3` Release Notes](https://github.com/mikefarah/yq/releases/tag/v4.54.3)

---

## Cross-References

* [jq Dossier](../jq/README.md)
* [Nushell Dossier](../nushell/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
