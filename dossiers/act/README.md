# act

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nektos/act](https://github.com/nektos/act) *(`nektosact.com`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.11`) + **JavaScript** (`168 KB`) local GitHub Actions runner backed by Docker (`cmd/`, `pkg/`, `docs/`, `.actrc`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **act** (`nektos/act`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nektos/act` | SPDX `MIT` | release `v0.2.99` | stars `72,996` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `act` Go binary running `.github/workflows/*.yml` locally via Docker/compatible daemon (`cmd/`). |
| **TUI** | Partial | Interactive workflow/runner picker (`survey/v2`) and streaming step logs. |
| **Desktop GUI** | None | Headless CLI only. |
| **IDE** | Partial | Root repo ships `.cursor/`, `.vscode/`, `AGENTS.md`, and `.gitleaks.toml`. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Secret masking fix (`v0.2.99`):** Commit `3471abde` masks secrets inside structured log fields in addition to raw output lines.
* **Go and compression bump (`v0.2.99`):** Upgraded to `Go 1.26.11` and `klauspost/compress v1.20.2` (`ac4c0999`).
* **Container retry & platform fixes (`v0.2.99`):** Returns Docker `errorDetail` messages (`9ae6f100`), retries image builds hitting missing content blobs (`67444964`), and inspects images for the requested platform (`e386dbae`).
* **Strong security artifacts:** Ships `SECURITY_AUDIT.md`, `SECURITY.md`, `VERIFICATION`, `.gitleaks.toml`, and `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **Local GitHub Actions emulation:** Reads `.github/workflows/*.yml`, resolves `uses:` actions via `go-git/v5` (`v5.19.2`), and executes jobs inside `Docker` containers (`docker/cli v29.3.0`).
* **Fast CI feedback loop:** Lets engineers test workflow YAML, matrix rules, and action scripts locally without pushing empty commits to `GitHub`.
* **Container image mapping (`.actrc`):** Maps `ubuntu-latest` labels to local micro, medium, or full `IMAGES.md` runner images.
* **Structured secret redaction (`v0.2.99`):** Scrubs configured `secret` values inside structured log fields as well as stdout streams (`3471abde`).
* **Docker socket and secret risk:** Mounting `/var/run/docker.sock` and passing real `GITHUB_TOKEN` or `--secret-file` files into unreviewed workflow actions carries host-escape risk.
* **Why Sharbh uses it as Interop:** Sharbh runs its own CI/check gates natively in pure-Rust `srx-verify` / `srx-xtask` (`MIT`) and invokes external `act` (`MIT`) strictly as optional `Interop` inside `srx-sandbox` for repos testing `.github/workflows/*.yml`.

```mermaid
flowchart LR
    WF["Repo .github/workflows/*.yml"] --> Gate["Review + No Prod Secrets"]
    Gate -.->|"Optional Interop (MIT)"| Act["act v0.2.99"]
    Act --> Ctr["Isolated Container Runner"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.99` (`2026-11-28`, pushed `2026-12-21`, `72,996` stars, `MIT`):** Returned Docker `errorDetail` messages, retried missing content blob builds, fixed platform-specific image inspection, masked secrets in structured log fields (`3471abde`), and bumped `Go 1.26.11` and `klauspost/compress v1.20.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/nektos/act`, `go 1.26.11`, `LICENSE` (`MIT`).
* **Config files:** `.actrc`, `.env`, `.secrets`, `IMAGES.md`, `SECURITY_AUDIT.md`, `VERIFICATION`.
* **Governance docs:** `AGENTS.md`, `SECURITY.md`, `.gitleaks.toml`, `.golangci.yml`, `.mega-linter.yml`.

---

## Developer Workflow Analysis

1. **Prefer native `srx-verify` lanes:** Run Rust builds, tests, lints, and `cargo xtask` checks directly without spinning up Docker-in-Docker action emulation.
2. **Use `act` only for workflow YAML checks:** Validate `.github/workflows/*.yml` changes locally using non-sensitive dummy secrets.
3. **Never pass production tokens:** Strip `GITHUB_TOKEN`, cloud keys, and SSH agents when running `act` against untrusted PRs.
4. **Pin `v0.2.99+`:** Pick up structured log secret masking (`3471abde`) and `Go 1.26.11` / `klauspost/compress` updates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `72,996` stars and `2,149` forks on `nektos/act` (`MIT`), release `v0.2.99`.
* **Startup and container execution latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Docker socket privilege boundary:** Giving `act` access to the host Docker socket enables root-equivalent container escapes if a workflow action is malicious.
* **Unpinned third-party `uses:` actions:** Fetching remote actions by mutable branch/tag mirrors GitHub Actions supply-chain risk locally.
* **Structured log secret leaks (`< v0.2.99`):** Prior versions risked exposing secrets inside structured log fields; `v0.2.99` masks them (`3471abde`).
* **User pain points:** Incomplete parity with hosted GitHub runner images and services; large multi-GB image pulls; macOS ARM64 emulation quirks.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`72,996` stars, `MIT`), rapid local workflow testing, `SECURITY_AUDIT.md`, `VERIFICATION`, and `v0.2.99` secret-masking fixes.
* **Weaknesses:** Docker socket privilege exposure; imperfect GitHub hosted-runner parity; large runner container downloads.
* **Opportunities:** Clean `MIT` `Interop` target letting Sharbh users smoke-test `.github/workflows/*.yml` locally without polluting Git history.
* **Threats:** Native task runners (`srx-verify`, `srx-xtask`, `dagger`) offer faster, reproducible parity without emulating GitHub's YAML VM.

---

## Competitive Positioning and TCO

| Dimension | act (`v0.2.99`) | Sharbh Verify (`srx-verify`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`1.26.11`) + Docker daemon | Pure Rust (`Edition 2024`) |
| Execution model | Emulates GitHub Actions YAML | Native typed verification lanes |
| Secret isolation | Dummy secrets recommended | Scrubbed `srx-sandbox` default |
| Image overhead | Multi-GB runner images | Zero container pull for local lane |
| Role in Sharbh | Optional workflow `Interop` | First-party verification engine |

* **Operational TCO:** Saves push-wait cycles on GitHub Actions YAML edits while keeping everyday Sharbh builds fast and container-free.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CI / DevOps engineer:** Wants to debug `.github/workflows/*.yml` syntax, matrix logic, and shell steps locally before pushing.
* **Open-source maintainer:** Wants quick local checks of contributor PR workflows without burning hosted CI minutes.
* **Security team:** Wants dummy secrets only, SHA-pinned `uses:` actions, and `v0.2.99+` structured log masking.
* **Switching costs:** Low; `act` reads standard `.github/workflows/*.yml` files directly without lock-in.

---

## STRIDE Threat Model

| Category | Risk in act (`v0.2.99`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Mutable `uses:` action tag hijacked | Check SHA pins before `act` run |
| **Tampering** | Untrusted workflow edits host mounts | Restrict bind mounts + review YAML |
| **Repudiation** | Ad-hoc local runs unrecorded | Log receipts in `srx-audit.db` |
| **Information Disclosure** | Real token leaked in logs `< v0.2.99` | Pin `v0.2.99+` + dummy secrets only |
| **Denial of Service** | Heavy image pulls fill laptop disk | Opt-in only; report disk budget |
| **Elevation of Privilege** | Host Docker socket mount escape | Never auto-run `act` on untrusted PR |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Prod `GITHUB_TOKEN` passed to `act` | Repo/secret takeover | Critical | Env scrub | Strip real tokens; allow dummy vars |
| Malicious workflow mounts host `/` | Host compromise | Critical | YAML review | Human gate before running `act` |
| Structured secret leak `< v0.2.99` | Token exposed in logs | High | Version probe | Require `v0.2.99+` patch floor |
| Runner image arch mismatch | Flaky CI emulation | Medium | Platform check | Explicit `--container-architecture` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitHub developers, DevOps engineers, and OSS teams tired of push-wait loops on `.github/workflows/*.yml`. |
| **Positioning & Messaging** | Markets running GitHub Actions locally (`nektosact.com`, `v0.2.99`) for instant feedback and fewer CI push cycles. |
| **Distribution & Acquisition Channels** | Distributed via `nektos/act` (`72,996` stars), Homebrew, Chocolatey, Scoop, Winget, GitHub releases, and `gh-act`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`); zero commercial SaaS tier. Sponsorship funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Massive bottom-up OSS virality: one CLI command immediately saves minutes per broken GitHub Actions edit. |
| **Ecosystem, Partnerships & Moats** | Category-defining `72,996`-star brand, `SECURITY_AUDIT.md`, `gh` CLI extension integration, and `IMAGES.md` ecosystem. |
| **Retention, Expansion & Risks** | High utility for workflow debugging; Docker dependency and runner parity gaps limit full CI replacement. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `act` strictly as optional `MIT` `Interop` for `.github/workflows/*.yml` tests without adding Go or Docker deps to Sharbh core.
* **Zero-lock-in land-and-expand path:** Run everyday local checks natively in fast pure-Rust `srx-verify` and invoke `act` only when debugging GitHub Actions YAML.
* **Boundary messaging:** Require `v0.2.99+` structured secret masking, pass zero production tokens, and human-gate untrusted workflows (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes act Effective Today

* Leads local GitHub Actions debugging (`72,996` stars, `MIT`, `v0.2.99`) with fast container loops, `SECURITY_AUDIT.md`, and structured log secret masking.

### How Sharbh Outperforms or Uses It

* **Container-free native checks:** Runs core build, lint, and test lanes in pure-Rust `srx-verify` / `srx-xtask` without pulling multi-GB images.
* **Secret-safe `Interop`:** Strips real tokens and requires `v0.2.99+` structured masking when testing workflow YAML locally.
* **Human-gated Docker boundary:** Blocks automatic `act` execution on untrusted PR workflows.

### Structural Weaknesses Sharbh Refuses to Inherit

* Exposing the host Docker socket to unreviewed repository workflow scripts.
* Requiring multi-GB emulated runner containers for routine developer checks.
* Relying on mutable third-party `uses:` tags inside local verification runs.

---

## Primary Sources

* [nektos/act Repository (MIT)](https://github.com/nektos/act)
* [act Official Website](https://nektosact.com)
* [act `v0.2.99` Release Notes](https://github.com/nektos/act/releases/tag/v0.2.99)
* [act `SECURITY_AUDIT.md`](https://github.com/nektos/act/blob/master/SECURITY_AUDIT.md)

---

## Cross-References

* [GoReleaser Dossier](../goreleaser/README.md)
* [Dagger Dossier](../dagger/README.md)
* [ci-agent-runners Dossier](../ci-agent-runners/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
