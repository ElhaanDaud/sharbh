# GoReleaser

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [goreleaser/goreleaser](https://github.com/goreleaser/goreleaser) *(`goreleaser.com`)*
* **Access & License:** Open-source, **MIT** (`LICENSE.md`; commercial Pro tier covered by `EULA.md`)
* **Language / Stack:** **Go** (`go 1.27.5`) release automation and packaging CLI (`cmd/`, `internal/`, `pkg/`, `.goreleaser.yaml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **GoReleaser** (`goreleaser/goreleaser`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `goreleaser/goreleaser` | SPDX `MIT` | release `v2.20.7` | stars `16,224` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `goreleaser release`, `build`, `check`, and `init` Go CLI configured via `.goreleaser.yaml`. |
| **TUI** | Partial | Styled terminal status output (`charm.land/lipgloss/v2`). |
| **Desktop GUI** | None | Headless CLI and CI automation tool. |
| **IDE** | Partial | Root repo ships `AGENTS.md` and `.goreleaser.yaml` JSON schema validation. |
| **Web** | None | Docs website (`www/`) only; no hosted control plane. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strong security posture (`v2.20.7`):** Ships `THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`, `SECURITY.md`, `.gitleaksignore`, `.grype.yaml`, and `AGENTS.md`.
* **Symlink write protection (`v2.20.7`):** Commit `4079717a` blocks creating files through symlinks inside archive/release client writers.
* **Template and path fixes (`v2.20.7`):** Escapes `#$`/`#@` and keeps caveats out of Ruby interpolation in Homebrew casks (`#7431`, `#7434`), fails on colliding split checksum paths (`#7430`), and stabilizes archive order (`#7400`).
* **Open-core boundary:** Root repository holds both `LICENSE.md` (`MIT`) and `EULA.md` governing proprietary Pro features.

---

## Core Concepts and Technical Mechanisms

* **Declarative release matrix:** Drives cross-compilation, `archives`, `checksums`, `SBOM`, `cosign` signing, `Homebrew`, `deb`, `rpm`, and container publishing from `.goreleaser.yaml`.
* **Reproducible archive ordering (`#7400`):** Adds binaries to tar/zip archives in deterministic sorted order for reliable checksums and attestation hashes.
* **Split checksum collision guard (`#7430`):** Refuses to overwrite existing checksum paths silently when multi-target artifact names collide.
* **Symlink write confinement:** Prevents release clients from writing artifacts outside target directories through pre-existing symlinks (`v2.20.7`).
* **Homebrew cask escaping:** Sanitizes `#$`, `#@`, and Ruby caveat interpolation (`#7431`, `#7434`) to prevent code injection in generated Ruby formula files.
* **Why Sharbh supersedes it:** Sharbh ships zero-dependency pure-Rust release and packaging automation inside `crates/srx-xtask` (`cargo xtask release`, `srx-xtask` `package` modules for `musl`, `.deb`, `.rpm`, `AppImage`, and `macOS`) with `SSH`-signed tags and zero Go runtime dependency (`AGENTS.md`).

```mermaid
flowchart LR
    Tag["SSH-Signed Tag (vMAJOR.MINOR.PATCH)"] --> XTask["Sharbh srx-xtask release / package (MIT, Rust)"]
    XTask --> Out["musl / deb / rpm / AppImage / macOS"]
    XTask --> Audit["SHA-256 + Deterministic Order + SBOM"]
```

---

## Release Notes and Feature Evolution

* **`v2.20.7` (`2026-12-22`, pushed `2026-12-23`, `16,224` stars, `MIT`):** Fixed archive binary ordering (`#7400`), Homebrew cask Ruby interpolation escaping (`#7431`, `#7434`), colliding split checksum path overwrite (`#7430`), and symlink write-through (`4079717a`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/goreleaser/goreleaser/v2`, `go 1.27.5`, `LICENSE.md` (`MIT`), `EULA.md`.
* **Security & governance docs:** `THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`, `SECURITY.md`, `.grype.yaml`, `AGENTS.md`, `Taskfile.yml`.
* **Config file:** `.goreleaser.yaml` covering builds, archives, checksums, Homebrew, nFPM, Docker, and hooks.

---

## Developer Workflow Analysis

1. **Keep release automation pure Rust:** Run `cargo xtask version sync`, `cargo xtask release prepare`, and pure-Rust packagers in `srx-xtask` instead of installing GoReleaser.
2. **Adopt `v2.20.7` security invariants:** Enforce sorted archive entry order, symlink-safe output writes, and checksum collision errors inside `srx-xtask`.
3. **Escape generated formula strings:** Sanitize template interpolation whenever generating external Homebrew/Scoop/packaging manifests.
4. **Sign tags with SSH:** Require `tag.gpgsign=true` and `VERSION` single-source SemVer checks before publishing artifacts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,224` stars and `1,245` forks on `goreleaser/goreleaser` (`MIT`), release `v2.20.7`.
* **Build and package timings:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Template injection in generated manifests (`#7431`, `#7434`):** Unescaped strings inserted into Ruby Homebrew casks can turn package metadata into executable Ruby interpolation.
* **Symlink traversal in release clients:** Writing release outputs blindly through symlinks risks overwriting arbitrary files during CI packaging.
* **Arbitrary `before`/`after` shell hooks:** `.goreleaser.yaml` hooks execute shell commands inside high-privilege release jobs carrying signing keys and publish tokens.
* **User pain points:** Paywalled features split into GoReleaser Pro (`EULA.md`); Go toolchain dependency for Rust-only repos; YAML hook complexity.

---

## SWOT Analysis

* **Strengths:** Mature Go release standard (`16,224` stars, `MIT`), rich packaging matrix, `THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`, and fast `v2.20.7` hardening fixes.
* **Weaknesses:** Requires Go runtime; Pro features gated behind `EULA.md`; shell hooks in `.goreleaser.yaml` widen secret exposure; cask interpolation hazards.
* **Opportunities:** Sharbh adopts every GoReleaser safety invariant (`#7400`, `#7430`, `#7431`, `#7434`) directly inside zero-Go pure-Rust `srx-xtask`.
* **Threats:** Ecosystem tools (`cargo-dist`, `jreleaser`, `srx-xtask`) replace GoReleaser inside language-native monorepos.

---

## Competitive Positioning and TCO

| Dimension | GoReleaser (`v2.20.7`) | Sharbh Release Engine (`srx-xtask`) |
| --- | --- | --- |
| Primary license | `MIT` OSS + `EULA.md` Pro | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.5`) binary | Pure Rust (`Edition 2024`) |
| Archive stability | Fixed in `v2.20.7` (`#7400`) | Deterministic Rust packers |
| Shell hooks | Arbitrary YAML hooks | Typed pure-Rust subcommands |
| Packaging targets | Brew / nFPM / Docker / OCI | `musl`, `.deb`, `.rpm`, `AppImage`, `macOS` |
| Role in Sharbh | **`Supersede`** (learn patterns) | First-party release tooling |

* **Operational TCO:** Eliminates a separate Go release binary, external shell hooks, and Pro-tier licensing boundaries inside Sharbh's CI.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Release engineer:** Wants repeatable cross-platform builds, deterministic archives, checksums, and signed tags from one command.
* **Maintainer team:** Wants zero-shell, auditable `.deb`/`.rpm`/`AppImage`/`macOS` packaging without paying for Pro-tier features.
* **Security engineer:** Wants symlink-safe writes, checksum collision guards, and escaped manifest generation in release pipelines.
* **Switching costs:** Low for Sharbh (already built on pure-Rust `srx-xtask`); medium for multi-repo Go orgs with heavy `.goreleaser.yaml` templates.

---

## STRIDE Threat Model

| Category | Risk in GoReleaser (`v2.20.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unsigned or altered release binary | SSH-signed tags + SHA-256 receipts |
| **Tampering** | Symlink write-through or checksum clash | Reject symlinks + fail on collisions |
| **Repudiation** | Unreproducible archive order (`#7400`) | Sort entries deterministically in Rust |
| **Information Disclosure** | Hooks leak release signing tokens | Typed `srx-xtask` steps; no shell hooks |
| **Denial of Service** | Broken cask blocks package installs | Escape generated manifest strings |
| **Elevation of Privilege** | Arbitrary YAML hook executes in CI | Zero untrusted shell hooks in `srx-xtask` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Ruby interpolation in cask formula | Code exec on install | Critical | Escaping tests | Escape `#$`/`#@` and forbid raw eval |
| Colliding split checksum filename | Masked corrupted binary | High | Path uniqueness | Abort build on duplicate output paths |
| Symlink inside release staging dir | File overwrite outside dir | High | Path guard | Reject symlinks during artifact writes |
| Non-deterministic archive ordering | Broken reproducible hash | Medium | Hash diff CI | Sort tar/zip entries deterministically |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Go/Rust/Zig OSS maintainers, DevOps engineers, and engineering teams shipping multi-platform CLI binaries. |
| **Positioning & Messaging** | Markets fast, automated multi-platform release engineering (`goreleaser.com`, `v2.20.7`) from one YAML file. |
| **Distribution & Acquisition Channels** | Distributed via `goreleaser/goreleaser` (`16,224` stars), GitHub Actions, Homebrew, Scoop, Docker, and OS packages. |
| **Pricing, Packaging & Monetization** | `MIT` OSS CLI (`$0`) plus commercial GoReleaser Pro (`EULA.md`). Exact Pro pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Classic open-core PLG: free OSS GitHub Action dominates Go repos, upselling Pro for monorepos, nightly/split releases, and AUR/winget extras. |
| **Ecosystem, Partnerships & Moats** | Deep Go ecosystem default, `THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`, and broad package-manager integrations. |
| **Retention, Expansion & Risks** | High YAML switching cost across many repos; native language packagers (`srx-xtask`, `cargo-dist`) erode non-Go adoption. |

### Sharbh Counter-GTM Playbook

* **Native pure-Rust replacement wedge:** Supersede GoReleaser inside Sharbh with zero-Go pure-Rust `srx-xtask` (`release` and `package` lanes) under strict `MIT`.
* **Migration path to pure-Rust MIT Sharbh:** Encode deterministic archives, symlink guards, checksum uniqueness, and escaped manifests as typed Rust code instead of YAML shell hooks.
* **Auditability & governance counter-messaging:** Eliminate `EULA.md` Pro feature splits and protect signing keys by removing arbitrary shell hooks from release pipelines (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes GoReleaser Effective Today

* Sets the OSS multi-platform release automation bar (`16,224` stars, `MIT`, `v2.20.7`) with strong security documentation (`THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`) and rapid defensive fixes.

### How Sharbh Outperforms or Uses It

* **Zero external release runtime:** Packages `musl`, `.deb`, `.rpm`, `AppImage`, and `macOS` artifacts natively in pure-Rust `srx-xtask` (`srxd` / `srx` CLI).
* **No shell-hook surface:** Replaces YAML hook scripts with typed Rust release checks and SSH-signed tag validation.
* **Hardened artifact writers:** Applies deterministic ordering, symlink write rejection, and checksum collision errors by default.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Go toolchain to package a pure-Rust ADE workspace.
* Splitting core release capabilities behind a proprietary `EULA.md` Pro tier.
* Executing arbitrary shell hooks inside release jobs that hold signing credentials.

---

## Primary Sources

* [goreleaser/goreleaser Repository (MIT)](https://github.com/goreleaser/goreleaser)
* [GoReleaser Official Website](https://goreleaser.com)
* [GoReleaser `v2.20.7` Release Notes](https://github.com/goreleaser/goreleaser/releases/tag/v2.20.7)
* [GoReleaser `THREAT_MODEL.md`](https://github.com/goreleaser/goreleaser/blob/main/THREAT_MODEL.md)

---

## Cross-References

* [Hyperfine Dossier](../hyperfine/README.md)
* [Watchexec Dossier](../watchexec/README.md)
* [act Dossier](../act/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
