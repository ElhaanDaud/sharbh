# SST

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/sst](https://github.com/anomalyco/sst)
* **Access & License:** Open-source, **MIT** (optional managed SST Console SaaS commercial)
* **Language / Stack:** TypeScript (`~56%` SDK/components, `sst.config.ts`, `import { Resource } from "sst"`) plus Go CLI/engine (`~25%`) built atop **Pulumi Automation API** and Terraform-bridged providers (`SST v4`, evolving from *Ion*/v3)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SST** (`anomalyco/sst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/sst` | SPDX `MIT` | release `v4.17.2` | stars `26,503` | pushed `2026-11-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sst dev`, `sst deploy`, `sst diff`, `sst remove`, `sst secret`, and `sst unlock`. |
| **TUI** | Partial | `sst dev` runs a multiplexed terminal UI displaying watch logs, functions, and frontend tabs. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | TypeScript autocomplete via generated `Resource` types in `sst-env.d.ts`. |
| **Web** | Partial | Optional commercial SST Console web dashboard for deployments, logs, and alerts. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Stage targeting:** `--stage <name>` isolates personal dev stacks from `staging` and `production` cloud environments.
* **Provider credentials:** Reads standard `AWS_*`, Cloudflare, and Pulumi backend variables—keep them in host egress proxies rather than child agent env vars.
* **Config entrypoint:** `sst.config.ts` declares `app`, `run`, `providers`, and optional custom `infra/` imports.
* **No first-party Rust MCP daemon:** Unlike newer `anomalyco` Rust tools (`darkline`, `baku`), SST operates primarily through its Go/TS CLI.
* **Lock recovery command:** `sst unlock` clears orphaned Pulumi state locks left behind when interrupted CI runs terminate mid-deploy.
* **Secret store subcommands:** `sst secret set` and `sst secret list` encrypt per-stage secrets in the configured backend rather than plaintext `.env` files.

---

## Core Concepts and Technical Mechanisms

`SST` (`v4.17.2`, `MIT`, `26,504` stars, evolved from *Ion*/v3) is Anomaly's infrastructure-as-code (`IaC`) and live-development framework unifying full-stack TypeScript components over `Pulumi` and `Terraform` providers.

* **`Pulumi` + `Terraform` engine (no CloudFormation):** Replaces legacy SST v2 CDK/CloudFormation limits with a Go CLI driving `Pulumi`'s Automation API and `Terraform`-bridged providers (including Pulumi AWS Provider v7+, Cloudflare, Vercel).
* **Type-safe resource linking (`link`):** Declares `link` bindings between resources (buckets, tables, queues, secrets) and compute (`sst.aws.Function`, `sst.aws.Nextjs`), injecting IAM permissions and `import { Resource } from "sst"` autocomplete automatically.
* **Custom `sst.Linkable` bindings:** Wraps raw `Pulumi`/`Terraform` outputs or custom constants into typed app-level bindings cleanly.
* **Unified `sst dev` multiplexer:** Runs local infra watch loops, frontends, and Live Lambda tunneling so cloud events invoke local handlers with fast iteration.
* **Modular `infra/` split:** Starts with a single `sst.config.ts` and splits larger architectures across `infra/` modules without multi-stack boilerplate.
* **Parallel no-op diffing:** Executes resource diffs and deployments concurrently across providers, faster than CloudFormation change sets.
* **Flexible state backends:** Persists `Pulumi`-compatible state in S3/self-hosted object storage or optional managed SST Console SaaS.
* **Secret encryption commands:** Stores stage-scoped encrypted secrets via `sst secret` rather than committing plaintext `.env` files.
* **No-daemon deploy execution:** Runs directly from the Go CLI against cloud provider APIs without a persistent control-plane cluster.
* **Generated type safety (`sst-env.d.ts`):** Emits TypeScript types during `sst dev` and `sst deploy` so missing linked resource properties fail at compile time.

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar (Block Prod Deploy)"]
  Gate --> Diff["sst diff (Captured into VerificationEnvelope)"]
  Gate --> CLI["External sst CLI (Go + Pulumi + Terraform)"]
  CLI --> Proxy["Host Egress Proxy (AWS / Cloudflare Creds)"]
  Proxy --> Cloud["Staging / Dev Cloud Resources + Self-Hosted State"]
```

---

## Release Notes and Feature Evolution

* **`v4.17.2` (`26,504` stars, pushed `2026-11-14`):** Mature `MIT` release evolved from *Ion*/v3 over `Pulumi` Automation API and `Terraform` AWS Provider v7+.
* **SST v2 -> v4 pivot:** Eliminated AWS CloudFormation 500-resource stack ceilings and drift issues.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** inside sandboxed deployment lanes only; zero Go/`Pulumi`/`Terraform` in `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `sst.config.ts` | Repo config | `app`, `run`, `providers`, `infra/` | Detected externally by `srx` |
| `--stage <name>` | CLI flag | Isolates dev/staging/prod stacks | Block `prod` via `Cedar` |
| `sst diff` | CLI cmd | Previews cloud resource changes | Captured in `VerificationEnvelope` |
| `sst unlock` | CLI cmd | Clears orphaned state locks | Recovery after aborted CI |
| `AWS_*` / CF tokens | Env vars | Cloud API authentication | Host egress proxy only |

---

## Developer Workflow Analysis

1. **Local dev loop:** Engineer runs `sst dev --stage <user>` for multiplexed logs, `sst-env.d.ts` codegen, and Live Lambda tunneling.
2. **Pre-deploy diff gate:** CI or Sharbh captures `sst diff` inside `VerificationEnvelope` alongside tests before any state mutation.
3. **Policy-gated deploy:** After explicit `Cedar` approval, external `sst deploy` runs with proxy-injected credentials against staging or target accounts.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `26,504` GitHub stars, release `v4.17.2`, pushed `2026-11-14`, SPDX license `MIT` (`anomalyco/sst`).
* **Language split:** Roughly `56%` TypeScript SDK/components and `25%` Go CLI/engine core over dynamically fetched `Terraform`/`Pulumi` providers.
* **Benchmark note:** Sharbh contains no measured `sst deploy` vs `terraform apply` timing comparison across equivalent stacks (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Heavy Go + TS + provider footprint:** Pulls Go CLI, `Node.js`/TS config execution, and large `Terraform`/`Pulumi` provider binaries—unsuitable for `<50 MB` pure-Rust daemons.
* **Live-cloud mutating blast radius:** `sst deploy` and `sst remove` modify real cloud accounts; unconfined autonomous execution risks costly outages or data deletion.
* **Ambient cloud credentials:** Passing `AWS_*` tokens inside agent shell sandboxes exposes full account access on prompt injection.
* **Console SaaS inclination:** Optional team dashboards and alerting center on commercial SST Console despite `MIT` core tooling.
* **Not MCP-native:** Requires out-of-process CLI invocation and diff capture rather than typed `MCP` tools.
* **CVE status:** `Undisclosed` in repo snapshot; audit provider binary downloads and lock `sst.config.ts` deps.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`26,504` stars, `MIT`); typed resource linking + IAM scoping; avoids CloudFormation limits via `Pulumi`/`Terraform`; fast `sst dev`.
* **Weaknesses:** Heavy Go + TS + provider binary graph; live-cloud destructive blast radius; CLI-only (not `MCP`-native); optional commercial Console SaaS.
* **Opportunities:** Run `sst diff` before `sst deploy` cleanly inside Sharbh's `Cedar`-gated deployment lane for repos with `sst.config.ts`.
* **Threats:** Ambient `AWS_*` keys inside sandboxes enable account takeover; unreviewed `sst remove` deletes production state.

### Strategic Takeaways

* Keep `sst`, `Pulumi`, `Terraform` providers, and cloud keys strictly outside `srxd` and agent worker environments.
* Enforce `sst diff` capture into `VerificationEnvelope` plus `Cedar` human approval for every mutating `deploy`/`remove`.

---

## Competitive Positioning and TCO

| Dimension | `SST v4` (`MIT` Go/TS) | Raw `Terraform` / `OpenTofu` | Pure-Rust `srxd` (no IaC) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` + cloud / Console SaaS) | `BSL` / `MPL-2.0` (`$0` + infra) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Runtime Footprint** | Go + TS + provider binaries (100s MB) | Go + provider binaries | `<50 MB` idle RSS | Zero IaC in `srxd` |
| **App/Infra Linking** | Native typed `Resource` links | Manual env/outputs | N/A | Consumed via `Interop` |
| **Agent Policy Safety** | CLI flag discipline only | CLI flag discipline only | `Cedar` + proxy auth | Fail-closed prod gate |
| **Sharbh Status** | Sandboxed deploy `Interop` | External CLI `Interop` | Control plane only | Diff-before-apply |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Full-Stack TS Dev** | Link buckets/queues with types. | Manual IAM & `.env` wiring. | Medium; `sst.config.ts` repo. | Clean CLI `Interop` lane. |
| **Cloud SecOps Lead** | Block autonomous prod deletes. | Agents hold ambient `AWS_*` keys. | Zero; proxy injects auth. | `Cedar` prod-deploy gate. |
| **Platform Engineer** | Review infra deltas pre-apply. | Diffs scroll past in raw logs. | Low; capture `sst diff`. | `VerificationEnvelope` log. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong `--stage` targets prod account. | Explicit `--stage` flag. | Deny `prod` deploys without approval. |
| **Tampering** | Prompt injection triggers `sst remove`. | Manual CLI review. | Block `deploy`/`remove` in `Cedar`. |
| **Repudiation** | Unrecorded infra state mutation. | Self-hosted state / Console. | Save `sst diff` hash in envelope. |
| **Information Disclosure** | `AWS_*` key leaks from child env. | Manual hygiene. | Inject keys only in host egress proxy. |
| **Denial of Service** | Aborted CI leaves locked state. | `sst unlock` command. | Gate `unlock` to avoid split deploys. |
| **Elevation of Privilege** | Broad IAM role linked to Lambda. | Auto-scoped `link` grants. | Audit generated IAM diffs pre-deploy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Autonomous `sst remove` on prod** | Critical | Low | Data loss / outage | `Cedar` policy denial | Hard-require human approval token. |
| **Ambient `AWS_*` key exposure** | Critical | Medium | Full cloud account breach | Env/proxy audit | Rotate keys; move to egress proxy. |
| **Orphaned state lock** | Low | Medium | Blocked CI deploys | `sst deploy` lock error | Verify no active run; run `sst unlock`. |
| **Provider binary download drift** | Medium | Medium | Non-reproducible deploy | Lockfile / hash check | Pin provider versions in CI. |
| **Heavy image slows CI startup** | Low | High | Longer deploy latency | CI timing metric | Cache provider plugins on runner. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack TypeScript teams, serverless/Cloudflare builders, and startups that manage multi-stage `AWS` and edge apps via `sst.config.ts`. |
| **Positioning & Messaging** | Promotes typed full-stack resource linking (`import { Resource } from "sst"`) and fast `sst dev` live tunneling without CloudFormation 500-resource limits. |
| **Distribution & Acquisition Channels** | `anomalyco/sst` (`v4.17.2`, `26,503` stars, `MIT`), `sst.dev/docs/`, `npm` SDK components, and Go CLI binaries (`sst dev`, `sst deploy`, `sst diff`). |
| **Pricing, Packaging & Monetization** | Core framework and CLI stay free `MIT`; optional managed *SST Console* web dashboard provides commercial monitoring, logs, and alerting (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Developer-led `sst dev --stage` local workflow leads teams to adopt self-hosted S3 state or upgrade into *SST Console* for team deployment visibility. |
| **Ecosystem, Partnerships & Moats** | Massive TypeScript community (`26,503` stars), `Pulumi` Automation API plus `Terraform`-bridged providers (`AWS`, `Cloudflare`, `Vercel`), and `sst-env.d.ts` type safety. |
| **Retention, Expansion & Risks** | Heavy Go + TS + provider footprint, live-cloud `sst remove` blast radius, ambient `AWS_*` credential risks, and lack of native `MCP` tools challenge autonomous agent safety. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support `sst.config.ts` repositories as an optional out-of-process `Interop` inside sandboxed deployment lanes (`FF-BLD-005`, `ADR-0001`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Run `sst diff` inside `VerificationEnvelope` alongside local tests before `Cedar` and `AgentPolicyGate` approve `sst deploy` or `sst remove`. Inject cloud credentials strictly at the host egress proxy (`ADR-0002`, `ADR-0003`, `ADR-0004`, `ADR-0005`, `ADR-0008`).
* **Boundary messaging:** Keep `sst`, `Pulumi`, `Terraform` providers, `AWS_*` secrets, and *SST Console* SaaS outside `<50 MB` `srxd` and agent worker environments.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature `MIT` IaC framework delivering typed full-stack resource linking, IAM auto-scoping, and fast `sst dev` live tunneling across AWS and Cloudflare.
* Avoids CloudFormation 500-resource limits via `Pulumi` + `Terraform`-bridged providers.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** Runs `sst` strictly inside sandboxed deployment lanes for repos declaring `sst.config.ts`—zero Go, `Pulumi`, or `Terraform` binaries in `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-005`).
* **Proxy-brokered cloud credentials:** Keeps `AWS_*` and Cloudflare tokens out of child environments; injects auth strictly at Sharbh's host egress proxy and gates `sst deploy`/`sst remove` behind `Cedar` approval rules (`ADR-0003`, `ADR-0004`, `ADR-0008`).
* **Diff-before-apply envelope:** Captures `sst diff` summaries into `VerificationEnvelope` alongside tests before authorizing mutations (`ADR-0002`, `ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Go, `Pulumi` gRPC engine, or `Terraform` provider binaries embedded inside `<50 MB` `srxd`.
* No ambient cloud-admin keys exposed inside agent shell sandboxes.
* No local orchestration dependency on commercial SST Console SaaS.

---

## Primary Sources

* [anomalyco/sst GitHub repository](https://github.com/anomalyco/sst)
* [SST official documentation](https://sst.dev/docs/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
