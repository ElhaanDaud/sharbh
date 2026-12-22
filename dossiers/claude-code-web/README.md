# Claude Code Web

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Claude Code Web](https://claude.ai/code) | [Claude Code Docs](https://docs.anthropic.com/en/docs/claude-code)
* **Access & License:** **Proprietary** Anthropic cloud service (`claude.ai/code`, CLI `--cloud` / `--teleport` / `/remote-env`); separate local `@anthropic-ai/sandbox-runtime` package tracked under `sandbox-runtime`
* **Language / Stack:** Managed Linux containers / VMs (Ubuntu LTS, `~8 GB` RAM / `10 GB` disk typical, pre-installed runtimes + Playwright/Chromium) or AWS/GCP environments; internal orchestrator unverified
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Web**
<!-- srx:research:start -->
* **Verified Snapshot:** source `claude.ai/code` (CLI `--cloud` / `--teleport`, scoped Git proxy) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local `claude` CLI hands off or resumes sessions via `--cloud`, `--teleport`, and `/remote-env`. |
| **TUI** | Indirect | Teleported sessions resume inside local `Claude Code` terminal UI. |
| **Desktop GUI** | Full | Integrated with `Claude Desktop` cloud Cowork/code session management. |
| **IDE** | Indirect | Bridges `PR` diffs back into editors via `GitHub`/`GitLab` sync. |
| **Web** | Full | Primary `claude.ai/code` dashboard running parallel cloud sessions with live steering. |
| **Mobile** | Full | Companion `Claude` mobile app monitors and steers cloud coding runs. |
| **Tablet** | Partial | Responsive web and mobile app access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Continuity flags (`--cloud`, `--teleport`, `/remote-env`):** Moves an active local session to an Anthropic cloud sandbox or back to local terminal.
* **Scoped Git credential proxy:** Keeps `SSH` keys, signing keys, and `GitHub PAT`s outside the sandbox VM; proxy checks refspecs and injects short-lived creds.
* **Pre-baked browser checks:** Typical `Ubuntu LTS` VMs (`~8 GB` RAM / `10 GB` disk) ship runtimes plus `Playwright`/`Chromium`.
* **Dual-boundary OS parity:** Pairs filesystem confinement with domain allowlists (mirrored locally via `Seatbelt` or `bubblewrap`).

---

## Core Concepts and Technical Mechanisms

`Claude Code Web` (`Proprietary` SaaS, `claude.ai/code`) runs parallel background coding sessions inside managed `Ubuntu LTS` VMs (`~8 GB` RAM / `10 GB` disk) fronted by a scoped `Git` credential proxy and domain allowlists.

* **Zero-key-in-sandbox `Git` proxy:** Keeps `SSH` agent sockets, signing keys, and `GitHub PAT`s outside untrusted sandbox shells.
* **Refspec-validated push gate:** Proxy checks target branch/refspecs and attaches short-lived tokens before forwarding `Git` traffic.
* **Local-to-cloud `--cloud` handoff:** Moves long-running tasks off a laptop onto Anthropic-managed cloud compute with preserved session state.
* **Cloud-to-local `--teleport` resume:** Pulls active cloud transcripts and state back into the local `CLI`/`TUI` session.
* **Pre-baked `Playwright`/`Chromium`:** Includes headless browser verification runtimes inside `~8 GB` RAM / `10 GB` disk VMs.
* **Allowlisted domain egress:** Restricts outbound network traffic to approved package and `API` domains.
* **Parallel session steering:** Runs multiple isolated tasks concurrently with live `Web` and `Mobile` progress controls.
* **Local dual-boundary mirror:** Mirrors cloud filesystem/egress bounds locally via `Seatbelt` (macOS) or `bubblewrap` (Linux).
* **Zero offline operation:** Requires internet access and active `Anthropic` plan (`0%` offline parity).
* **Closed single-vendor orchestrator:** Prevents self-hosting, auditing, or redirecting tasks to `Kubernetes`, `SSH`, or `E2B`.

```mermaid
flowchart LR
    Local["Local Terminal (--cloud / --teleport)"] --> Web["claude.ai/code Cloud Control Plane"]
    Web --> Vm["Managed Ubuntu VM (~8 GB RAM + Playwright)"]
    Vm --> Fs["Filesystem + Domain Egress Allowlist"]
    Vm --> GitProxy["Trusted Scoped Git Credential Proxy"]
    GitProxy --> GitHub["GitHub (Scoped Short-Lived Token)"]
```

---

## Release Notes and Feature Evolution

* **`--cloud` / `--teleport` / `/remote-env` continuity:** Added two-way session handoff between local `claude` CLI and `claude.ai/code` cloud VMs.
* **Scoped `Git` proxy + `Playwright` VMs:** Standardized zero-key-in-sandbox `Git` traffic and `~8 GB` RAM pre-baked browser check images.
* **Sharbh intake status (verified `2026-12-20`):** Optional BYO-subscription remote PR **`Interop`**; proxy pattern adopted cleanly inside `srx-sandbox`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--cloud` / `--teleport` | CLI flag | Two-way local/cloud handoff | Optional BYO bridge only |
| `/remote-env` | Slash cmd | Selects cloud environment config | External Anthropic SaaS |
| Domain allowlist | Cloud env | Filters outbound egress hosts | Mirrored in `AirgapLocal` |
| `GIT_CONFIG_NOSYSTEM=1` | Sharbh | Hookless local `Git` proxy rule | Native in `srx-sandbox` |
| `(scheme, host, path)` pin | Sharbh | Egress proxy secret injection | Strips secrets from responses |

---

## Developer Workflow Analysis

1. **Dispatch optional BYO task:** Subscribed user sends an async PR task to `claude.ai/code` via `--cloud`.
2. **Enforce zero-key proxy:** Scoped `Git` proxy keeps `SSH` keys and long-lived `PAT`s outside the VM.
3. **Pull diff locally:** Developer brings the resulting PR branch into a local `srx-vcs` worktree.
4. **Verify independently:** `srx-verify` and blind `srx-oracle` holdouts check edits locally.
5. **Run core tasks offline:** Daily work uses `srx-agent` + `srx-sandbox` with self-hosted `srx-cluster` burst.

---

## Empirical Metrics and Benchmarks

* **Sandbox allocation baseline:** Typical cloud environments provision `~8 GB` RAM and `10 GB` disk with pre-installed runtimes (`Unmeasured` independently for peak ceilings).
* **Session handoff latency:** Exact `--cloud` and `--teleport` sync latency varies by repo size and transcript length (`Unmeasured`).
* **Offline parity:** Needs internet access and active `Anthropic` plan (`0%` offline).

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary cloud coupling:** Orchestration, runners, and billing stay closed-source tied to `Claude` plans.
* **Local OS sandbox asymmetry:** Local mirrors face macOS `Seatbelt` deprecation vs. Linux `bwrap`/`userns` hurdles.
* **Remote source custody:** Repos and transcripts execute on `Anthropic`-managed or cloud VMs rather than air-gapped hosts.
* **No vendor-neutral burst:** Cannot point `--cloud` at self-hosted `Kubernetes`, `SSH`, or `E2B`.
* **CVEs and advisories:** Proprietary cloud SaaS; no public NVD CVE identifier applies directly as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-key-in-sandbox `Git` proxy; pre-baked `Playwright` VMs; smooth `--cloud`/`--teleport` continuity; strong `Mobile`/`Web` UX. |
| **Weaknesses** | Proprietary single-vendor SaaS; `0%` offline; remote source custody; no self-hosted burst target; no `Task DAG IR`. |
| **Opportunities** | Clean-room implement scoped hookless `Git` proxy inside `srx-sandbox` with `(scheme, host, path_prefix)` secret pinning (`FF-CLU-002`). |
| **Threats** | Vendor lock-in/quota outages and credential leaks if untrusted shells ever receive raw `SSH` agent sockets. |

### Strategic Takeaways

* **SO:** Allow BYO-subscription users optional remote PR handoff without making `claude.ai/code` Sharbh's runtime (`FF-CLU-002`).
* **WO:** Clean-room build hookless `Git` + egress proxy in `srx-sandbox` (`GIT_CONFIG_NOSYSTEM=1`, empty hooks, refspec caps) (`ADR-0004`, `ADR-0007`).
* **ST:** Keep self-hosted burst vendor-neutral via `srx-cluster` (`kagent`, `Argo`, `Tekton`, `SSH`) (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).
* **WT:** Never inject raw `SSH` sockets or long-lived `PAT`s into sandboxes or tie core workflows to one model vendor (`ADR-0001`, `ADR-0006`).

---

## Competitive Positioning and TCO

| Dimension | `Claude Code Web` (`Proprietary` `Interop`) | `Codex Cloud` (`Proprietary`) | `Sharbh srx-cluster` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Commercial `Claude` plan | Commercial `ChatGPT` plan | `MIT` core (`$0` + own infra) | Zero forced SaaS |
| **Idle Footprint** | Zero local RAM (`~8 GB` cloud VM) | Zero local RAM (cloud VM) | Lazy burst only | `<50 MB` idle RSS |
| **Offline / Air-Gap** | `0%` offline (cloud-only) | `0%` offline (cloud-only) | Full `AirgapLocal` default | Local-first |
| **Credential Boundary** | Scoped `Git` proxy | Vault-managed secrets | Host proxy + response scrub | Zero guest keys |
| **Sharbh Status** | Optional BYO PR `Interop` | Optional BYO PR `Interop` | Built-in local + burst | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **BYO-Plan Developer** | Offload long tasks off laptop. | Laptop sleep kills runs. | Zero; pull PRs into `srx-vcs`. | Local blind verify. |
| **Security Architect** | Stop `SSH` socket theft in VMs. | Raw keys leak to prompts. | Zero; native `srx-sandbox`. | Hookless `Git` proxy. |
| **Air-Gapped Team** | Run parallel background agents. | Cloud VMs fail offline. | Zero; self-hosted `srx-cluster`. | Vendor-neutral burst. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Returned PR claims false green test. | GitHub PR checks. | Re-run `srx-verify` locally. |
| **Tampering** | Compromised shell pushes to `main`. | Refspec-scoped `Git` proxy. | Enforce protected branch rules. |
| **Repudiation** | Missing sub-commit edit log. | Remote session transcript. | Log PR import in `ChangeId` store. |
| **Information Disclosure** | Repo/token leaves org boundary. | Zero-key proxy + allowlist. | Keep private repos `AirgapLocal`. |
| **Denial of Service** | `Claude` quota cap halts run. | Local `--teleport` fallback. | Keep offline `srx-agent` ready. |
| **Elevation of Privilege** | Raw `SSH` socket forwarded to VM. | Excluded by proxy design. | Never pass `SSH_AUTH_SOCK`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raw `SSH`/`PAT` exposed to shell** | Critical | Low | Full repo/org takeover | Sandbox env check | Proxy all `Git` traffic off-guest. |
| **Cloud outage / plan limit hit** | High | Medium | Async run stalls | CLI/web error | Teleport or continue in `srx-agent`. |
| **Sensitive repo pushed to SaaS** | Critical | Low | IP / compliance breach | `AirgapLocal` gate | Keep regulated repos local-only. |
| **Returned PR fails blind holdout** | Medium | High | Broken merge candidate | `srx-oracle` gate | Block merge in `Refinery`. |
| **Unbounded egress allowlist** | High | Medium | Exfiltration path | Allowlist audit | Pin strict minimal domains. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Claude-subscribed engineers and engineering managers who offload long background coding tasks from laptops to managed cloud VMs. |
| **Positioning & Messaging** | Parallel cloud sessions run inside `~8 GB` Ubuntu VMs with Playwright checks and a zero-key scoped Git credential proxy. |
| **Distribution & Acquisition Channels** | Direct `claude.ai/code` portal, Claude mobile app, Claude Desktop, and `claude` CLI `--cloud` and `--teleport` flags. |
| **Pricing, Packaging & Monetization** | Proprietary SaaS bundled inside commercial Claude plans (`Undisclosed` per-VM compute pricing and quota ceilings). |
| **Sales Motion & Adoption Loop** | Local `claude` CLI users hit laptop or concurrency limits, trigger `--cloud`, and steer runs from Web or Mobile. |
| **Ecosystem, Partnerships & Moats** | Smooth `--cloud` and `--teleport` continuity, pre-baked Playwright VMs, and AWS/GCP environments create single-vendor lock-in. |
| **Retention, Expansion & Risks** | Mobile and web steering sustain daily habits; `0%` offline parity, quota caps, and remote source custody restrict regulated teams. |

### Sharbh Counter-GTM Playbook

* Support `claude.ai/code` strictly as an optional BYO-subscription remote PR `Interop` bridge without Anthropic cloud control-plane dependency (`FF-CLU-002`).
* Pull returned PR branches into `srx-vcs` worktrees for `srx-verify` and `srx-oracle` checks while local tasks burst via `srx-cluster` (`kagent`, `Argo`, `Tekton`, `SSH`).
* Keep `Claude Code Web` optional while native `srx-sandbox` delivers hookless Git proxy safety and `AirgapLocal` execution (`ADR-0004`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Scoped `Git` credential-proxy isolation keeps long-lived `SSH` keys and `PAT`s outside untrusted sandbox shells.
* Pre-installed `Playwright`/`Chromium` and `--teleport` continuity ease long-running background PR work.

### How Sharbh Outperforms or Uses It

* **Optional remote PR bridge (`Interop`):** BYO-subscription users offload background tasks over an optional PR bridge without making `Anthropic`'s cloud Sharbh's runtime (`ADR-0001`, `ADR-0006`, `FF-CLU-002`).
* **Native Rust hookless `Git` and egress proxy (`srx-sandbox`):** Clean-room builds the scoped `Git` proxy with `GIT_CONFIG_NOSYSTEM=1`, empty hooks path, refspec allowlists, and host-side header injection pinned to `(scheme, host, path_prefix)`, scrubbing credential bytes from responses (`ADR-0004`, `ADR-0007`).
* **Self-hosted cluster burst (`srx-cluster`):** Pairs offline local execution with open burst targets (`kagent`, `Argo`, `Tekton`, `SSH`) (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never pass raw `SSH` agent sockets or long-lived `GitHub PAT`s inside untrusted sandbox envs.
* Never require proprietary cloud control planes or vendor plans for local work.
* Never lock remote session handoff to one model vendor.

---

## Primary Sources

* [Claude Code Web (`claude.ai/code`)](https://claude.ai/code)
* [Claude Code Documentation](https://docs.anthropic.com/en/docs/claude-code)
* [Claude Code Dossier](../claude-code/README.md)
* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)

---

## Cross-References

* [Claude Desktop / Cowork Dossier](../claude-desktop-cowork/README.md)
* [Codex Cloud Dossier](../codex-cloud/README.md)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [Sandbox Runtime Dossier](../sandbox-runtime/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
