# Pulumi

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [pulumi/pulumi](https://github.com/pulumi/pulumi) *(`www.pulumi.com`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** (`go 1.26.6`) multi-language IaC engine and SDKs (`LICENSE`, `pkg/`, `sdk/go`, `sdk/nodejs`, `sdk/python`, `sdk/pcl`, `sdk/policy_proxy.go`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Pulumi** (`pulumi/pulumi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pulumi/pulumi` | SPDX `Apache-2.0` | release `v3.282.0` | stars `26,051` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `pulumi` Go binary with JSON automation output (`#25661`), `pulumi import --strip-secrets`, and experimental `pulumi agent`. |
| **TUI** | None | Rich CLI diff/preview logs; no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI and SDK runtime. |
| **IDE** | Partial | First-party editor tooling and multi-language SDK autocomplete (`TypeScript`, `Python`, `Go`, `.NET`). |
| **Web** | Partial | Pulumi Cloud SaaS console for stacks, policy packs, and agent management. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Experimental `pulumi agent` CLI (`v3.281.0`):** Adds experimental `pulumi agent` commands managing agents, tasks, and automations inside Pulumi Cloud (`#25958`).
* **JSON-by-default Automation API (`v3.282.0`):** Returns JSON by default from most generated Automation API commands (`#25661`) and adds `logout` across Node.js, Python, and Go (`#25037`).
* **Secret stripping on import (`v3.280.0`):** Adds `--strip-secrets` to `pulumi import` (`#25984`) and publishes policy-pack policy IDs to Pulumi Cloud (`#25936`).
* **Policy proxy architecture:** `sdk/policy_proxy.go` and `policyx` (`ID` arg added in `v3.281.0`, `#26014`) enforce policy-as-code checks before resource mutations.

---

## Core Concepts and Technical Mechanisms

* **General-purpose language IaC:** Defines cloud infrastructure using `sdk/nodejs`, `sdk/python`, `sdk/go`, and `.NET` SDKs instead of a custom HCL DSL.
* **Go engine + gRPC language hosts:** Separates state, diffing, and deployment execution (`pkg/go.mod`, `go 1.26.6`) from multi-language SDK processes (`sdk/proto`).
* **Automation API for programmatic control:** Exposes generated Automation APIs (`Node.js`, `Python`, `Go`) returning structured JSON (`v3.282.0`, `#25661`).
* **Policy-as-code proxy (`policy_proxy.go`):** Evaluates compliance rules (`policyx`) against resource graphs before cloud mutations execute (`#25936`, `#26014`).
* **HCL/PCL interoperability:** Ships `sdk/pcl` and depends on `github.com/hashicorp/hcl/v2` (`v2.24.0`) to bridge declarative configs into Pulumi programs.
* **Why Sharbh uses it as Interop:** Sharbh keeps core cloud orchestration zero-bloat and invokes `pulumi` (`Apache-2.0`) strictly out-of-process inside `srx-sandbox` (`preview` by default, human gate before `up`/`destroy`).

```mermaid
flowchart LR
    Code["Target Repo (TS / Py / Go Stack)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop (JSON API)"| Pul["pulumi v3.282.0 (Apache-2.0 Go)"]
    Pul --> Pol["sdk/policy_proxy.go (policyx)"]
    Pol --> Gate["Human Approval Gate (before up)"]
```

---

## Release Notes and Feature Evolution

* **`v3.282.0` (`2026-12-20`, pushed `2026-12-22`, `26,050` stars, `Apache-2.0`):** Adds `logout` to generated Automation APIs for Node.js, Python, and Go (`#25037`) and returns JSON by default from most Automation API commands (`#25661`).
* **`v3.281.0` (`2026-12-16`):** Adds `ID` to `policyx` policy args (`#26014`) and introduces experimental `pulumi agent` commands for Pulumi Cloud (`#25958`).
* **`v3.280.0` (`2026-12-09`):** Publishes declared policy IDs to Pulumi Cloud (`#25936`) and adds `--strip-secrets` to `pulumi import` (`#25984`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Core Go module (`pkg/go.mod`):** Targets `go 1.26.6`, replaces `github.com/pulumi/pulumi/sdk/v3 => ../sdk`, depends on `cloud.google.com/go/storage`, `hashicorp/hcl/v2`, `gorilla/mux`, `opentracing-go`, and `santhosh-tekuri/jsonschema`.
* **SDK layout (`sdk/`):** `go`, `nodejs`, `python`, `pcl`, `proto`, `policy_proxy.go`, `policy_proxy_test.go`, and `version.go`.
* **License:** Uniform `Apache-2.0` across the core open-source engine and SDKs (`LICENSE`).

---

## Developer Workflow Analysis

1. **Select existing stack:** Engineer points Sharbh at an external Pulumi repo (`TypeScript`, `Python`, or `Go`).
2. **Preview with JSON output:** Sharbh runs read-only `preview` / Automation API commands inside `srx-sandbox` (`#25661` JSON output).
3. **Evaluate policies:** `sdk/policy_proxy.go` checks resource graphs against org `policyx` rules before proposing changes.
4. **Gate state mutations:** Operator explicitly approves `up`, `import` (using `--strip-secrets` when suitable), or `destroy` outside unattended agent loops.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,050` stars on `pulumi/pulumi` (`Apache-2.0`), release `v3.282.0`.
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary language execution:** Unlike purely declarative DSLs, running a Pulumi `preview` executes arbitrary `Node.js`, `Python`, or `Go` code — requiring strict `srx-sandbox` isolation.
* **Cloud SaaS coupling for `pulumi agent`:** Experimental `pulumi agent` commands (`v3.281.0`) target Pulumi Cloud, introducing vendor lock-in and external telemetry/control plane egress.
* **Secret import hygiene:** Importing existing cloud state can pull sensitive attributes unless `--strip-secrets` (`v3.280.0`, `#25984`) is applied.
* **User pain points:** Steep Go + multi-SDK dependency footprint (`go 1.26.6`); state backend setup choices; vendor SaaS pull (`Pulumi Cloud`) vs self-managed backends.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`26,050` stars), multi-language SDKs (`TS`/`Py`/`Go`/`.NET`), JSON-default Automation API (`v3.282.0`), `policy_proxy.go`, and `--strip-secrets` import hygiene.
* **Weaknesses:** Running `preview` executes arbitrary user code; `pulumi agent` ties to Pulumi Cloud; large Go + polyglot runtime footprint.
* **Opportunities:** Gives Sharbh a clean `Apache-2.0` IaC `Interop` target with structured JSON output and built-in policy hooks.
* **Threats:** Competes with `opentofu` (`MPL-2.0`) for teams favoring purely declarative HCL state graphs.

---

## Competitive Positioning and TCO

| Dimension | Pulumi (`v3.282.0`) | Sharbh IaC Policy Layer (`srx`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Language model | `TS` / `Python` / `Go` / `.NET` SDKs | Pure-Rust host + `srx-sandbox` |
| Automation output | JSON by default (`v3.282.0`) | Structured receipts (`srx-audit.db`) |
| Policy checks | `sdk/policy_proxy.go` (`policyx`) | Unified `Cedar` policy gates |
| Agent control plane | Exp. `pulumi agent` (Pulumi Cloud) | Local-first Sharbh orchestrator |
| Role in Sharbh | Optional external IaC `Interop` | Sandbox, policy, and approval broker |

* **Operational TCO:** Reusing `pulumi` externally lets software teams keep existing TS/Py/Go infrastructure code while avoiding Pulumi Cloud lock-in for agent orchestration.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cloud engineer:** Wants to define AWS/GCP/Azure/K8s stacks in TypeScript, Python, or Go with `Apache-2.0` licensing.
* **Security team:** Wants `policy_proxy.go` guardrails, `--strip-secrets` on `pulumi import`, and sandboxed `preview` execution.
* **Automation operator:** Wants JSON-by-default Automation API responses (`v3.282.0`) and clean `logout` commands across SDKs.
* **Switching costs:** High once stacks depend on custom TS/Py/Go SDK constructs; zero for Sharbh core because Pulumi stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Pulumi (`v3.282.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stale Pulumi Cloud login token persists | Invoke `logout` (`#25037`) and scope tokens |
| **Tampering** | Agent runs `up`/`destroy` without approval | Block mutating commands behind human gate |
| **Repudiation** | Unrecorded Automation API stack run | Persist JSON output digest in `srx-audit.db` |
| **Information Disclosure** | `pulumi import` embeds raw cloud secrets | Pass `--strip-secrets` (`#25984`) and scrub logs |
| **Denial of Service** | Arbitrary user program loops during `preview` | Enforce strict timeouts inside `srx-sandbox` |
| **Elevation of Privilege** | SDK code escapes preview with host creds | Scope cloud env vars strictly per approved stack |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `pulumi preview` executes malicious script | Host/cred compromise | Critical | Sandbox policy | Always run `preview` inside `srx-sandbox` |
| Raw secret pulled during `pulumi import` | Secret stored in repo | High | Secret scanner | Default to `--strip-secrets` (`v3.280.0+`) |
| Agent invokes cloud-tied `pulumi agent` | Unintended SaaS egress | Medium | Flag allowlist | Keep agent orchestration local in Sharbh |
| Legacy Automation API expects text output | Parser break on `v3.282.0` | Low | CLI exit/parse check | Pin `pulumi` version per target repo |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud engineers and software teams preferring TypeScript, Python, Go, or .NET infrastructure-as-code with programmatic Automation APIs and policy-as-code guardrails. |
| **Positioning & Messaging** | Markets IaC in any programming language (`www.pulumi.com`, `v3.282.0`) featuring JSON-default Automation APIs (`#25661`), `policy_proxy.go`, and experimental `pulumi agent` workflows under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `pulumi/pulumi` (`26,050` stars, `v3.282.0`), npm (`@pulumi/pulumi`), PyPI (`pulumi`), NuGet, Go modules, and Pulumi Cloud SaaS. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` engine and SDKs (`$0`) paired with managed Pulumi Cloud and enterprise agent/policy offerings. Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up SDK adoption inside existing app repositories, expanding into team stacks, policy packs (`policyx`), and Pulumi Cloud state/agent management. |
| **Ecosystem, Partnerships & Moats** | Polyglot SDK gravity (`TS`/`Py`/`Go`/`.NET`), `sdk/pcl` + `hcl/v2` import bridges, Automation API JSON output, and `--strip-secrets` import hygiene. |
| **Retention, Expansion & Risks** | Arbitrary code execution during `preview`, Pulumi Cloud coupling in experimental `pulumi agent` (`#25958`), and heavy polyglot tooling create security and lock-in trade-offs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Consume Pulumi's JSON Automation API previews optionally inside `srx-sandbox` without pulling Go/TS/Python SDK hosts into Sharbh core.
* **Zero-lock-in land-and-expand path:** Let cloud teams keep existing Pulumi stacks while keeping coding-agent orchestration local inside Sharbh with human approval before `up`/`destroy` and receipts in `srx-audit.db`.
* **Boundary messaging:** Default `pulumi import` to `--strip-secrets` (`v3.280.0+`), isolate arbitrary `preview` code execution, and avoid SaaS lock-in from cloud-coupled `pulumi agent` commands (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Pulumi Effective Today

* Provides an `Apache-2.0` multi-language IaC engine (`26,050` stars, `v3.282.0`) with JSON-default Automation APIs, `policy_proxy.go` compliance checks, `--strip-secrets` imports, and active weekly velocity.

### How Sharbh Outperforms or Uses It

* **Optional IaC `Interop`:** Consumes JSON Automation API previews inside `srx-sandbox` while gating `up`/`destroy` behind human approval.
* **Local-first agent plane:** Keeps multi-agent orchestration inside Sharbh instead of adopting cloud-coupled `pulumi agent` commands (`#25958`).
* **Arbitrary-code caution:** Isolates every `preview` run because user SDK code executes during evaluation.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling local coding-agent orchestration to a vendor SaaS (`Pulumi Cloud`).
* Executing untrusted TypeScript, Python, or Go preview scripts with ambient host cloud credentials.
* Importing raw cloud secrets into version-controlled state or source files.

---

## Primary Sources

* [pulumi/pulumi Repository (Apache-2.0)](https://github.com/pulumi/pulumi)
* [Pulumi Official Website](https://www.pulumi.com)
* [Pulumi `v3.282.0` Release Notes](https://github.com/pulumi/pulumi/releases/tag/v3.282.0)
* [Pulumi `v3.281.0` Release Notes](https://github.com/pulumi/pulumi/releases/tag/v3.281.0)

---

## Cross-References

* [OpenTofu Dossier](../opentofu/README.md)
* [OPA Dossier](../opa/README.md)
* [Prefect Dossier](../prefect/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
