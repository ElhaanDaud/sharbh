# SST

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/sst](https://github.com/anomalyco/sst)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** (~56% SDK/components, `sst.config.ts`) + **Go** (~25% CLI/engine core) built atop **Pulumi** gRPC engine protocol and **Terraform-bridged providers** *(SST v3 / Ion)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SST** (`anomalyco/sst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/sst` | SPDX `MIT` | release `v4.17.2` | stars `26,504` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SST v3 (originally codenamed *Ion*) is an `MIT`-licensed full-stack cloud infrastructure-as-code (IaC) and live-development framework maintained by Anomaly (`anomalyco`).

* **Hybrid Go + TypeScript + Pulumi Architecture:** Replaces SST v2's AWS CDK/CloudFormation layer with a Go CLI/engine driving Pulumi's deployment engine via gRPC and Terraform-bridged providers (AWS, Cloudflare, Vercel, and more), avoiding CloudFormation's 500-resource stack limits while keeping typed TypeScript components (`sst.config.ts`, `sst.aws.Function`, `sst.aws.Bucket`, `sst.aws.Nextjs`).
* **Resource Linking (`link`):** Automatically injects typed bindings, environment variables, and least-privilege IAM policies when linking cloud resources (tables, buckets, queues) to functions.
* **Live Lambda Tunnel (`sst dev`):** Establishes a secure tunnel from a cloud bridge function to the developer's local machine so real cloud events execute local Node/Bun/Go handlers with fast feedback loops.
* **State Backend Flexibility:** Stores Pulumi-compatible deployment state in S3/self-hosted object storage or the optional managed SST Console SaaS.

---

## Architectural Trade-offs & Limitations

* **Go + Node/TS + Provider Binary Footprint:** Invoking SST pulls in the Go CLI, TypeScript execution for `sst.config.ts`, and dynamically downloaded Terraform/Pulumi provider binaries — heavy for a pure-Rust ADE core.
* **Cloud Egress & Mutating IAM Blast Radius:** `sst deploy` and `sst remove` mutate live production/staging cloud accounts and require broad cloud credentials, making unrestricted agent invocation dangerous without strict policy gating.
* **Optional Console SaaS Coupling:** While core SST is `MIT` and supports S3/self-hosted state, hosted dashboard/team coordination workflows lean on SST Console.
* **Not MCP-Native by Default:** Unlike newer `anomalyco` Rust tools (`darkline`, `isocast`, `baku`, `strobe`), SST primarily exposes a Go/TS CLI workflow rather than a built-in local Rust MCP daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature `MIT`-licensed IaC framework unifying typed full-stack cloud definitions, automatic IAM/resource linking, and fast `sst dev` live tunneling across AWS, Cloudflare, and major providers.
* Decouples deployment execution from CloudFormation bottlenecks via Go + Pulumi + Terraform-bridged providers.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` IaC target:** Sharbh invokes `sst` strictly as an external CLI tool inside sandboxed deployment lanes when a repository uses SST — keeping Go, TypeScript, Pulumi, and Terraform provider binaries completely outside `srxd`.
* **Least-privilege cloud credential brokering:** Cloud credentials (`AWS_*`, Cloudflare tokens) never sit inside agent worker sandboxes; instead, outbound cloud API calls traverse Sharbh's host credential-injecting egress proxy, and destructive verbs (`sst deploy`, `sst remove`, production stages) require explicit `Cedar` policy approval via `AgentPolicyGate`.
* **Diff-before-apply verification:** Sharbh captures `sst diff` outputs and state-change summaries into `VerificationEnvelope` alongside application tests before authorizing stage mutations.
* **Offline solo safety:** Purely local projects and air-gapped workflows incur zero SST dependency or startup cost.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Go, Pulumi gRPC engines, or heavy Terraform provider plugins inside Sharbh's `<50 MB` idle Rust core.
* Granting autonomous agents ambient cloud-admin credentials inside shell workers.
* Coupling local state/orchestration to an external SaaS Console dashboard.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
