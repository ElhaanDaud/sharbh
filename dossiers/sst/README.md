# SST

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/sst](https://github.com/anomalyco/sst)
* **Access & License:** Open-source, **MIT** (optional managed SST Console SaaS commercial)
* **Language / Stack:** TypeScript (`~56%` SDK/components, `sst.config.ts`, `import { Resource } from "sst"`) plus Go CLI/engine (`~25%`) built atop **Pulumi Automation API** and Terraform-bridged providers (`SST v4`, evolving from *Ion*/v3)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SST** (`anomalyco/sst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/sst` | SPDX `MIT` | release `v4.17.2` | stars `26,504` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SST (`v4.17.2`, evolved from *Ion*/v3) is Anomaly's `MIT`-licensed infrastructure-as-code (`IaC`) and live-development framework unifying full-stack TypeScript components over Pulumi and Terraform providers.

* **Pulumi + Terraform engine (no CloudFormation):** Replaces legacy SST v2 CDK/CloudFormation limits with a Go CLI driving Pulumi's Automation API and Terraform-bridged providers (including Pulumi AWS Provider v7+, Cloudflare, Vercel).
* **Type-safe resource linking (`link`):** Declares `link` bindings between resources (buckets, tables, queues, secrets) and compute (`sst.aws.Function`, `sst.aws.Nextjs`), injecting IAM permissions and `import { Resource } from "sst"` autocomplete automatically.
* **Custom `sst.Linkable` bindings:** Wraps raw Pulumi/Terraform outputs or custom constants into typed app-level bindings cleanly.
* **Unified `sst dev` multiplexer:** Runs local infra watch loops, frontends, and **Live Lambda** tunneling so cloud events invoke local handlers with sub-second iteration.
* **Modular `infra/` split:** Starts with a single `sst.config.ts` and splits larger architectures cleanly across `infra/` modules without multi-stack boilerplate.
* **Parallel no-op diffing:** Executes resource diffs and deployments concurrently across providers, far faster than CloudFormation change sets.
* **Flexible state backends:** Persists Pulumi-compatible state in S3/self-hosted object storage or optional managed SST Console SaaS.
* **Secret encryption commands:** Stores stage-scoped encrypted secrets via `sst secret` rather than committing plaintext `.env` files.
* **No-daemon deploy execution:** Runs directly from the Go CLI against cloud provider APIs without requiring a persistent control-plane cluster.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `sst dev`, `sst deploy`, `sst diff`, `sst remove`, `sst secret`, and `sst unlock`. |
| TUI | Partial | `sst dev` runs a multiplexed terminal UI displaying watch logs, functions, and frontend tabs. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | TypeScript autocomplete via generated `Resource` types in `sst-env.d.ts`. |
| Web | Partial | Optional commercial SST Console web dashboard for deployments, logs, and alerts. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Stage targeting:** `--stage <name>` isolates personal dev stacks from `staging` and `production` cloud environments.
* **Provider credentials:** Reads standard `AWS_*`, Cloudflare, and Pulumi backend variables — must stay in host egress proxies rather than child agent env vars.
* **Config entrypoint:** `sst.config.ts` declares `app`, `run`, `providers`, and optional custom `infra/` imports.
* **No first-party Rust MCP daemon:** Unlike newer `anomalyco` Rust tools (`darkline`, `baku`), SST operates primarily through its Go/TS CLI.
* **Custom `sst.Linkable` pattern:** Extends typed `Resource` bindings to arbitrary Terraform outputs and external service URLs without hand-maintaining `.env` files.
* **Generated type safety:** Writes `sst-env.d.ts` automatically during `sst dev` and `sst deploy` so TypeScript checks missing linked resource properties at compile time.
* **Pulumi provider bridge:** Reuses Terraform AWS Provider v7+ through Pulumi's Automation API, avoiding CloudFormation drift and 500-resource stack ceilings.
* **Lock recovery command:** `sst unlock` clears orphaned Pulumi state locks left behind when interrupted CI runs terminate mid-deploy.
* **Secret store subcommands:** `sst secret set` and `sst secret list` encrypt per-stage secrets in the configured backend rather than plaintext `.env` files.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar (Block Prod Deploy)"]
  Gate --> Diff["sst diff (Captured into VerificationEnvelope)"]
  Gate --> CLI["External sst CLI (Go + Pulumi + Terraform)"]
  CLI --> Proxy["Host Egress Proxy (AWS / Cloudflare Creds)"]
  Proxy --> Cloud["Staging / Dev Cloud Resources + Self-Hosted State"]
```

* Keeping Go, Pulumi, Terraform providers, and cloud credentials outside agent workers prevents accidental live-account destruction and `srxd` bloat.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `26,504` GitHub stars, release `v4.17.2`, pushed `2026-11-14`, SPDX license `MIT` (`anomalyco/sst`).
* **Language split:** Roughly 56% TypeScript SDK/components and 25% Go CLI/engine core over dynamically fetched Terraform/Pulumi providers.
* **Benchmark note:** Sharbh contains no measured `sst deploy` vs `terraform apply` timing comparison across equivalent stacks.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Go + TS + provider footprint:** Pulls Go CLI, Node/TS config execution, and large Terraform/Pulumi provider binaries — unsuitable for `<50 MB` pure-Rust daemons.
* **Live-cloud mutating blast radius:** `sst deploy` and `sst remove` modify real cloud accounts; unconfined autonomous execution risks costly outages or data deletion.
* **Ambient cloud credentials:** Passing `AWS_*` tokens inside agent shell sandboxes exposes full account access on prompt injection.
* **Console SaaS inclination:** Optional team dashboards and alerting center on commercial SST Console despite `MIT` core tooling.
* **Not MCP-native:** Requires out-of-process CLI invocation and diff capture rather than typed MCP tools.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature `MIT` IaC framework delivering typed full-stack resource linking, IAM auto-scoping, and fast `sst dev` live tunneling across AWS and Cloudflare.
* Avoids CloudFormation 500-resource limits via Pulumi + Terraform-bridged providers.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Runs `sst` strictly inside sandboxed deployment lanes for repos declaring `sst.config.ts` — zero Go, Pulumi, or Terraform binaries in `srxd`.
* **Proxy-brokered cloud credentials:** Keeps `AWS_*` and Cloudflare tokens out of child environments; injects auth strictly at Sharbh's host egress proxy and gates `sst deploy`/`sst remove` behind `Cedar` approval rules.
* **Diff-before-apply envelope:** Captures `sst diff` summaries into `VerificationEnvelope` alongside tests before authorizing mutations.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Go, Pulumi gRPC engine, or Terraform provider binaries embedded inside `<50 MB` `srxd`.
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
