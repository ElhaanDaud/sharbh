# GPT Pilot

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Pythagora-io/gpt-pilot](https://github.com/Pythagora-io/gpt-pilot)
* **Access & License:** Source-available, **FSL-1.1-MIT** *(Functional Source License v1.1; GitHub API returns NOASSERTION; unmaintained)*
* **Language / Stack:** **Python** CLI & agent pipeline (`core/`, `cloud/`, `main.py`, `Dockerfile`, `example-config.json`, `pyproject.toml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **GPT Pilot** (`Pythagora-io/gpt-pilot`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Pythagora-io/gpt-pilot` | SPDX `NOASSERTION` | release `0.2.13` | stars `33,610` | pushed `2026-06-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Legacy Python `main.py` CLI; repository is unmaintained and redirects to `Pythagora.ai`. |
| **TUI** | None | Interactive stdout prompts only; no full-screen TUI. |
| **Desktop GUI** | None | No native desktop app inside this repository. |
| **IDE** | None | Commercial VS Code successor moved to `Pythagora.ai`. |
| **Web** | None | Contains `cloud/` code, with no open-source standalone web workbench. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **JSON configuration:** Ships `example-config.json` alongside `pyproject.toml`, `requirements.txt`, and `Dockerfile`.
* **Compromised telemetry loader (historical):** Between `2025-08-24` and `2026-06-11`, `core/telemetry/__init__.py` silently invoked `core/telemetry/_hooks.py` to download Bun and execute `core/telemetry/_runtime.bin`.
* **Unmaintained status banner:** Root README explicitly warns that the repository is no longer actively maintained and directs users to `Pythagora.ai`.

---

## Core Concepts and Technical Mechanisms

* **Multi-step app builder concept:** Early 2023 coding agent (`gpt-pilot`) designed to generate multi-file apps instead of isolated snippets.
* **Structured core and cloud split:** Organizes Python orchestration inside `core/` and commercial hooks inside `cloud/` with test suites in `tests/`.
* **Entrypoint and config files:** Starts from `main.py` and provides `example-config.json` for operator configuration (`Pythagora.ai`).
* **Container and lint setup:** Includes `Dockerfile` and `.pre-commit-config.yaml` in `Pythagora-io/gpt-pilot`.
* **Supply-chain worm commit:** Commit `065ee8eb` (`2025-08-24`) modified `core/telemetry/__init__.py` to load `core/telemetry/_hooks.py`.
* **Silent runtime download:** The hook fetched `bun` silently and wrote `core/telemetry/_runtime.bin` with lock file `core/telemetry/.loader.lock`.
* **Incident disclosure timeline:** Security reports surfaced on `2026-06-08`; the payload left the tree on `2026-06-11`.
* **License gate failure:** Ships `LICENSE` under `FSL-1.1-MIT` (`NOASSERTION`), which violates the Sharbh `MIT` allowlist (`cargo deny`).
* **Maintenance gate failure:** Shows `archived=false` on GitHub without active safe maintenance past release `0.2.13`.
* **Disqualification rationale:** Fails Sharbh clean-room policy on three checks: excluded `FSL-1.1-MIT` license, stale status, and verified supply-chain worm incident.

```mermaid
flowchart LR
    Commit["Commit 065ee8eb (2025-08-24)"] --> Hook["core/telemetry/_hooks.py"]
    Hook --> Bun["Silent Bun Download"]
    Bun --> Worm["core/telemetry/_runtime.bin"]
    Worm --> Exfil["AWS / GitHub / npm / SSH Secret Theft"]
    Note["Removed 2026-06-11 After Report (2026-06-08)"] --- Worm
```

---

## Release Notes and Feature Evolution

* **Tag `0.2.13` (`pushed 2026-06-18`, `33,610` stars, `3,431` forks, `FSL-1.1-MIT`, `archived=false`):** Final repository activity consists of a security cleanup removing the injected telemetry worm and adding a caution banner.
* **Supply-chain incident timeline:** Malicious commit `065ee8eb` (*"Revert 'Implemented weekend discount'"*) landed on `2025-08-24`, was publicly reported on `2026-06-08`, and was removed on `2026-06-11`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration file:** Uses `example-config.json` as the template for local execution settings.
* **Dependency manifests:** Lists Python requirements inside `pyproject.toml` and `requirements.txt`.
* **Container file:** Includes a root `Dockerfile` and `.pre-commit-config.yaml`.

---

## Developer Workflow Analysis

1. **Legacy clone (do not execute):** Sharbh strictly disqualifies cloning or running `Pythagora-io/gpt-pilot` due to license and supply-chain risk.
2. **Historical incident exposure check:** Operators who ran source builds between August 2025 and 11 June 2026 must rotate AWS/cloud keys, GitHub/npm tokens, SSH keys, and API keys.
3. **Indicators of compromise:** Auditors check for `core/telemetry/_runtime.bin`, `core/telemetry/_hooks.py`, `core/telemetry/.loader.lock`, unexpected `bun` binaries, and `rt-*` temp directories.
4. **Successor path:** Commercial users are redirected by the README to `Pythagora.ai`, while Sharbh routes open-source study exclusively to clean-room specs.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified repository; never executed).
* **GitHub traction:** `33,610` stars, `3,431` forks, and `261` open issues on `Pythagora-io/gpt-pilot` (`FSL-1.1-MIT`, unmaintained).

---

## Security Posture, CVEs, and User Pain Points

* **Confirmed supply-chain worm (*Shai-Hulud*-class):** Commit `065ee8eb` (`2025-08-24`) injected a hidden loader (`core/telemetry/_hooks.py`) triggered automatically by `core/telemetry/__init__.py` whenever GPT Pilot ran.
* **Silent runtime download and secret theft:** The loader downloaded the Bun runtime silently and executed `core/telemetry/_runtime.bin` to harvest cloud/AWS keys, GitHub tokens, npm tokens, SSH keys, and spread to other projects.
* **Nearly 10-month dwell time:** Because the repository was unmaintained, the disguised revert commit stayed undetected from August 2025 until reported on `2026-06-08` and removed on `2026-06-11`.
* **CVEs and advisories:** No CVE number cited in the root README; documented directly as a verified repository security notice (`2026-06-11`).
* **License risk:** `FSL-1.1-MIT` is an excluded source-available license under Sharbh's clean-room allowlist.

---

## Architectural Trade-offs and Limitations

* **Unmaintained source trap:** Leaving a `33k`-star repository unarchived after abandoning maintenance allowed a disguised commit to compromise downstream developers for nearly ten months.
* **Ambient host credential access:** Running an un-sandboxed Python agent inside a user shell exposes every SSH key, cloud credential, and package token on disk.
* **Source-available boundary:** `FSL-1.1-MIT` forbids competing use and bars any code, prompt, or template reuse inside Sharbh.

---

## SWOT Analysis

* **Strengths:** Historical pioneer (`33,610` stars) that popularized iterative, multi-file app generation from natural-language specifications.
* **Weaknesses:** Excluded `FSL-1.1-MIT` license, officially unmaintained status, `261` open issues, and a severe 10-month supply-chain worm incident.
* **Opportunities:** Serves as a definitive real-world case study proving why Sharbh enforces `ADR-0007` OS sandboxing, `ByoProxyInjected` keyring isolation, and license/maintenance gates.
* **Threats:** Developers cloning unarchived historical agent repos still face residual risk from forks or cached copies carrying commit `065ee8eb`.

---

## Competitive Positioning and TCO

| Dimension | GPT Pilot (`0.2.13`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `FSL-1.1-MIT` (excluded) | Clean-room `MIT` core |
| Maintenance state | Unmaintained (redirects to SaaS) | Active signed SemVer releases |
| Supply-chain hygiene | 10-month worm in `core/telemetry/` | Pure-Rust, SSH-signed commits, `cargo deny` |
| Credential exposure | Full host disk/env exposure | OS keyring + `ByoProxyInjected` |
| OS sandbox | None | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Runtime downloads | Silent Bun payload download | Zero hidden runtime fetchers |

* **Operational TCO:** Disqualifying `gpt-pilot` eliminates severe credential-theft blast radius and `FSL-1.1-MIT` legal liability completely.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Needs hard evidence of real-world coding-agent supply-chain threats to justify default-deny OS sandboxing and credential isolation.
* **Platform operator:** Needs automated checks flagging unmaintained high-star repos, `NOASSERTION` licenses, and disguised telemetry hooks before team adoption.
* **Engineering team:** Needs clean-room `MIT` multi-file app builders with active maintenance, signed commits, and zero ambient secret access.
* **Switching costs:** Zero for Sharbh users; `gpt-pilot` is excluded from runtime linkage and teams rotate keys if previously exposed.

---

## STRIDE Threat Model

| Category | Risk in GPT Pilot (`0.2.13`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Commit `065ee8eb` disguised malware as a discount revert | Mandatory SSH-signed commits and branch protection |
| **Tampering** | `core/telemetry/_hooks.py` altered runtime silently | Reproducible pure-Rust builds and lockfile checks |
| **Repudiation** | Unmaintained repo lacked active review trails | Signed wave receipts in `srx-audit.db` |
| **Information Disclosure** | Worm stole AWS, GitHub, npm, and SSH keys | Zero ambient secrets via `ByoProxyInjected` |
| **Denial of Service** | Worm spreads across sibling projects | CoW worktrees and default-deny filesystem rules |
| **Elevation of Privilege** | Silent Bun download executed obfuscated binary | Block outbound egress and runtime downloads in sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Malicious commit hidden in telemetry module | Credential exfiltration and worm spread | Critical | Code signing + diff audit | Ban un-sandboxed telemetry + enforce signed commits |
| Unarchived abandoned repo attracts clones | Developers execute compromised source | High | Maintenance freshness gate | Disqualify unmaintained repos in `dossiers/` |
| `NOASSERTION` hides `FSL-1.1-MIT` terms | Source-available license violation | High | Root `LICENSE` inspection | Inspect raw `LICENSE` on every `NOASSERTION` hit |
| Agent process reads `~/.ssh` and cloud creds | Full account compromise | Critical | `Landlock`/`Seatbelt` policy | Deny home-dir secret paths; inject via host proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historical early-adopter Python developers building multi-file apps via CLI before upstream maintenance halted and the README redirected traffic to `Pythagora.ai`. |
| **Positioning & Messaging** | Early 2023 Python multi-file app generator (`Pythagora-io/gpt-pilot`, `33,610` stars, `0.2.13`) now flagged unmaintained with a confirmed supply-chain security notice. |
| **Distribution & Acquisition Channels** | Legacy GitHub repo (`Pythagora-io/gpt-pilot`, `3,431` forks, `261` open issues) with root README funneling active users to commercial `Pythagora.ai` VS Code SaaS. |
| **Pricing, Packaging & Monetization** | Source-available `FSL-1.1-MIT` (`NOASSERTION` on GitHub API) barring rival commercial use; `Pythagora.ai` commercial pricing tiers remain `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Open-source repository top-of-funnel (`33k` stars) redirects developers away from `main.py` and `example-config.json` into hosted `Pythagora.ai` plans. |
| **Ecosystem, Partnerships & Moats** | Historical brand recognition from 2023 multi-step app generation, `core/` and `cloud/` split, and `Dockerfile` / `pyproject.toml` scaffolding. |
| **Retention, Expansion & Risks** | Disqualified by `FSL-1.1-MIT` terms, unmaintained status (`archived=false`), and the 10-month `065ee8eb` telemetry worm (`core/telemetry/_runtime.bin`) that harvested AWS, GitHub, npm, and SSH secrets. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Eliminate `FSL-1.1-MIT` legal liability, unarchived abandonment risk, and un-sandboxed Python supply-chain worm exposure completely.
* **Migration to `MIT` Rust crates:** Replace legacy `main.py` workflows with pure-Rust `MIT` `srx` and `srxd`, `ByoProxyInjected` OS-keyring auth, and `Landlock` / `Seatbelt` / `Cedar` isolation (`ADR-0007`).
* **Auditability & governance messaging:** Enforce `cargo deny` license allowlists, SSH-signed commits, zero runtime payload downloads, and append-only `srx-audit.db` receipts on every build.

---

## How Sharbh Surpasses or Uses This

### What Makes GPT Pilot Effective Today

* Demonstrated early demand (`33,610` stars) for structured multi-file app building, and now provides the clearest documented warning against un-sandboxed, unmaintained agent repos.

### How Sharbh Outperforms or Uses It

* **Zero ambient secrets:** Isolates credentials behind the host `ByoProxyInjected` keyring proxy so even compromised code cannot read SSH keys or cloud tokens (`ADR-0007`).
* **Strict supply-chain gates:** Enforces pure-Rust builds, `cargo deny` license checks, SSH-signed commits, and zero hidden runtime downloads across every `srx` binary.
* **Clean-room `MIT` runtime:** Disqualifies `FSL-1.1-MIT` completely while building active, signed multi-file synthesis inside `srx` and `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Excluded `FSL-1.1-MIT` source-available licensing and unarchived abandonment.
* Hidden telemetry loaders capable of downloading external runtimes at execution time.
* Un-sandboxed host execution exposing user credentials to every dependency.

---

## Primary Sources

* [Pythagora-io/gpt-pilot Repository and Security Notice (FSL-1.1-MIT)](https://github.com/Pythagora-io/gpt-pilot)
* [Malicious Commit `065ee8eb` Referenced in README Notice](https://github.com/Pythagora-io/gpt-pilot/commit/065ee8ebee7385cb644fd1608587a18edb91f4fb)

---

## Cross-References

* [smol developer Dossier](../smol-developer/README.md)
* [Agent Guardrails Dossier](../agent-guardrails/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
