# free-code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [freecodexyz/free-code](https://github.com/freecodexyz/free-code) *(renamed from `paoloanzn/free-code`)*
* **Access & License:** All-rights-reserved, **No License (`NONE`)** *(derived/modified Claude Code build with no root `LICENSE` file — excluded strictly from Sharbh code, prompt, template, and schema reuse)*
* **Language / Stack:** **TypeScript / Bun** CLI (`bun.lock`, `install.sh`, `/login`, `5` API providers)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **free-code** (`freecodexyz/free-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `freecodexyz/free-code` | stars `8,858` | pushed `2026-07-29` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs `free-code` on `$PATH` via `install.sh` (installs Bun and builds from source). |
| **TUI** | Full | Interactive terminal coding agent derived from Claude Code UX. |
| **Desktop GUI** | None | Terminal-only distribution. |
| **IDE** | None | No IDE extension or native code editor documented. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Installer script behavior:** `curl -fsSL https://raw.githubusercontent.com/paoloanzn/free-code/main/install.sh | bash` auto-installs Bun, clones the repo, unlocks experimental flags, and symlinks `free-code` on `$PATH`.
* **Five-provider login:** Uses `/login` or provider environment variables (Anthropic Direct API default, OpenAI Codex subscription, plus `3` additional API providers).
* **Repo rename note:** Moved from `paoloanzn/free-code` to `freecodexyz/free-code` while README install snippet still points at the old slug.

---

## Core Concepts and Technical Mechanisms

* **Telemetry stripping:** Advertises complete removal of outbound telemetry from the derived CLI build.
* **Security-prompt guardrail removal:** Removes built-in security-prompt guardrails, a safety regression that Sharbh refuses to copy.
* **Experimental feature unlocking:** Compiles with all internal experimental feature flags turned on by default.
* **Five-provider routing:** Switches among five providers via environment variables or `/login` with zero code edits.
* **Shell bootstrap script:** Uses `install.sh` (`curl | bash`) to clone the repo, run Bun, and link the binary into `$PATH`.
* **TypeScript and Bun layout:** Organizes source under `src/` with `package.json`, `bun.lock`, and `env.d.ts`.
* **Change and feature logs:** Documents feature deltas and changes in `FEATURES.md` and `changes.md` alongside `AGENTS.md` and `CLAUDE.md`.
* **Repository rename trail:** Points from `paoloanzn/free-code` to `freecodexyz/free-code` with `VERSION` tracking on `main`.
* **Missing license boundary:** Declares `LICENSE` as `NONE`, which forces a `Disqualified` verdict under Sharbh clean-room policy (`P-01`, `P-03`).
* **Sharbh safety posture:** Records all agent actions in `srx-audit.db` under `Cedar`, `Landlock`, and `Seatbelt` controls inside `srx`.

```mermaid
flowchart LR
    Inst["install.sh (Bun + Clone + Symlink)"] --> Bin["free-code CLI (No License / NONE)"]
    Bin --> Mods["Telemetry Removed + Guardrails Stripped + Flags Unlocked"]
    Mods --> Prov["5 API Providers (Anthropic / Codex / Env Vars)"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-07-29`, no GitHub release tag, `8,858` stars, `2,014` forks, `NONE`):** Renamed from `paoloanzn/free-code` to `freecodexyz/free-code`. Tracks `FEATURES.md` and `changes.md` on `main` without tagged SemVer releases or a root `LICENSE` file.

---

## Application Settings, Keybindings, and Configuration Schema

* **Provider configuration:** Switches providers using environment variables and `/login`.
* **Build artifacts:** Ships `package.json`, `bun.lock`, `tsconfig.json`, `env.d.ts`, `AGENTS.md`, `CLAUDE.md`, and `src/`.
* **Missing legal file:** Contains zero root `LICENSE` file, placing the codebase under default all-rights-reserved copyright.

---

## Developer Workflow Analysis

1. **Do not adopt in Sharbh:** Sharbh strictly disqualifies this repository due to missing license (`NONE`) and intentional removal of security guardrails.
2. **Upstream user flow (documented for analysis only):** Users execute `install.sh`, run `free-code`, authenticate via `/login` or env vars, and invoke unlocked experimental features.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Bun runtime; excluded from benchmarking reuse).
* **GitHub traction:** `8,858` stars and `2,014` forks on `freecodexyz/free-code` (`NONE`), zero tagged releases.

---

## Security Posture, CVEs, and User Pain Points

* **No License (`NONE`):** Default all-rights-reserved copyright plus derived proprietary origins strictly forbid any code, prompt, template, or schema reuse in Sharbh (`AGENTS.md`).
* **Intentional guardrail stripping:** Explicitly advertises **"Security-prompt guardrails removed"**, elevating blast radius against prompt injection and destructive tool calls.
* **`curl | bash` stale-slug risk:** Installer script still references old `paoloanzn/free-code` path, risking repo-hijack or confusion attacks.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Zero tagged releases, missing license, Bun requirement, and `2,014` forks multiplying unverified builds.

---

## Architectural Trade-offs and Limitations

* **Complete legal and safety disqualification:** Fails both Sharbh's clean-room `MIT` license policy and its fail-closed security posture (`P-01`–`P-03`).
* **No genuine architectural innovation:** Repackages an existing CLI with removed guardrails and flipped flags rather than introducing novel sandboxing or worktree scheduling.
* **Zero multi-surface or `Refinery` capability:** CLI/TUI only with no CoW worktrees, blind oracle, or mobile control.

---

## SWOT Analysis

* **Strengths:** Proves strong user demand (`8,858` stars) for zero-telemetry defaults and simple multi-provider switching across CLI coding agents.
* **Weaknesses:** **No license (`NONE`, all-rights-reserved)**, **stripped security guardrails**, zero SemVer release tags, stale `curl | bash` repo slug, and Bun dependency.
* **Opportunities:** Reinforces Sharbh shipping **zero telemetry by default** natively under `MIT` without stripping security defenses (`ADR-0006`, `ADR-0007`).
* **Threats:** Stripped safety prompts combined with `curl | bash` install flows expose engineers to prompt injection and supply-chain compromise.

---

## Competitive Positioning and TCO

| Dimension | free-code (`main`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **All-rights-reserved / `NONE` (`Disqualified`)** | Clean-room `MIT` core |
| Telemetry default | Removed | Zero telemetry by default |
| Security guardrails | **Removed intentionally** | Fail-closed `Cedar` + `Landlock`/`Seatbelt` |
| Install security | `curl \| bash` (stale slug) | Signed official static Rust binaries |
| Release pinning | Zero tagged releases | SSH-signed SemVer tags (`VERSION`) |
| Code reuse status | Strictly excluded | Zero code, prompt, or schema reuse |

* **Operational TCO:** Clean `MIT` licensing and zero-telemetry-with-security defaults avoid both legal liability and post-compromise remediation cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Privacy-focused engineer:** Wants zero outbound telemetry without compromising safety boundaries or legal clarity.
* **Multi-provider operator:** Wants fast env/keyring switching across Anthropic, OpenAI, and local models in one binary.
* **Enterprise security team:** Strictly blocks unlicensed (`NONE`) and guardrail-stripped `curl | bash` binaries.
* **Switching costs:** Low; engineers move to Sharbh cleanly to keep zero telemetry alongside strong kernel sandboxing.

---

## STRIDE Threat Model

| Category | Risk in free-code (`main`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale `paoloanzn/free-code` `curl \| bash` URL | Signed official binaries from canonical org |
| **Tampering** | Accidental reuse of unlicensed derived code | Strict `Disqualified` boundary + license CI gate |
| **Repudiation** | Un-tagged rolling `main` lacks release trail | SSH-signed SemVer tags + `srx-audit.db` |
| **Information Disclosure** | Env-var API keys + stripped guardrails leak data | `ByoProxyInjected` + fail-closed `Cedar` |
| **Denial of Service** | Experimental unlocked flags crash sessions | Gated opt-in feature flags + budget limits |
| **Elevation of Privilege** | Guardrails removed on host shell execution | Mandatory `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unlicensed code copied into Sharbh | Copyright / legal exposure | High | License audit & PR review | Mark `Disqualified`; zero reuse |
| Prompt injection hits stripped build | Destructive host command run | High | Security policy violation | Never strip safety/sandbox boundaries |
| Old GitHub slug squatted | Malware delivered via `curl \| bash` | High | Checksum/signature failure | Publish signed checksummed releases |
| Experimental flag breaks config | Session outage | Medium | Runtime error | Keep unstable flags opt-in |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-sensitive terminal users who want zero-telemetry Claude Code UX and simple five-provider routing without enterprise procurement checks. |
| **Positioning & Messaging** | Markets `free-code` (`freecodexyz/free-code`, `8,858` stars, `2,014` forks) as a stripped-telemetry, unlocked-flags build of a terminal coding agent with `/login` routing. |
| **Distribution & Acquisition Channels** | Spreads virally on GitHub (`8,858` stars, pushed `2026-07-29`, zero tagged releases) via a `curl | bash` `install.sh` script that points at the stale `paoloanzn/free-code` slug. |
| **Pricing, Packaging & Monetization** | Distributed free on GitHub without a root `LICENSE` (`NONE`, all-rights-reserved); users bring Anthropic Direct, OpenAI Codex, or `3` other API accounts; monetization `N/A`. |
| **Sales Motion & Adoption Loop** | Zero-friction viral pull: run `install.sh` to auto-install Bun and build from `main`, authenticate via `/login` or env vars, and use unlocked experimental flags. |
| **Ecosystem, Partnerships & Moats** | Has zero formal ecosystem, zero SemVer releases, and `2,014` unverified forks; legal ambiguity (`NONE`) and Bun runtime requirements prevent institutional adoption. |
| **Retention, Expansion & Risks** | Intentionally stripped security-prompt guardrails, stale `curl | bash` slug-hijack risk, absent license (`NONE`), and zero sandboxing trigger immediate security blocks. |

### Sharbh Counter-GTM Playbook

* **Legal and safety quarantine wedge:** Disqualify `freecodexyz/free-code` cleanly on its absent `LICENSE` (`NONE` all-rights-reserved risk). Block its stripped security guardrails and stale `paoloanzn/free-code` `curl | bash` installer.
* **Zero-telemetry `MIT` migration path:** Move privacy-focused engineers onto SSH-signed SemVer pure-Rust `MIT` `srx` binaries that ship zero outbound telemetry by default. Keep `Landlock`/`Seatbelt`/`Cedar` and `ByoProxyInjected` key custody active (`ADR-0006`, `ADR-0007`).
* **Auditability counter-messaging:** Prove that zero telemetry never requires removal of safety rails by recording every session in `srx-audit.db` under fail-closed policy enforcement.

---

## How Sharbh Surpasses or Uses This

### What Makes free-code Effective Today

* Demonstrates clear developer demand (`8,858` stars) for zero telemetry and straightforward multi-provider switching inside a terminal coding agent.

### How Sharbh Outperforms or Uses It

* **Zero telemetry WITH fail-closed security:** Delivers zero outbound telemetry natively under clean-room `MIT` while keeping kernel `Landlock`/`Seatbelt`/`Cedar` defenses strictly on (`ADR-0007`).
* **Unambiguous licensing and signed releases:** Replaces `NONE` unlicensed code and stale `curl | bash` installers with pure-Rust SSH-signed SemVer binaries.
* **No clean-room contamination:** Quarantines `freecodexyz/free-code` strictly as `Disqualified` with zero code, prompt, template, or schema reuse.

### Structural Weaknesses Sharbh Refuses to Inherit

* **All-rights-reserved / missing `LICENSE` (`NONE`)** derived builds.
* **Intentionally removing security-prompt guardrails** as a feature.
* Stale `curl | bash` installation scripts pointing at old repository slugs.

---

## Primary Sources

* [freecodexyz/free-code Repository (No License / NONE)](https://github.com/freecodexyz/free-code)

---

## Cross-References

* [Claurst Dossier](../claurst/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [Copyleft ADEs Cluster](../copyleft-ades/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
