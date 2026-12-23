# GitHub MCP Server

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [github/github-mcp-server](https://github.com/github/github-mcp-server)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** binary & library (`github.com/github/github-mcp-server/v2`, `cmd/`, `pkg/`, `internal/`, `Dockerfile`, `server.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub MCP Server** (`github/github-mcp-server`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/github-mcp-server` | SPDX `MIT` | release `v2.4.1` | stars `35,448` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a local stdio/Docker `MCP` server binary invoked by agent hosts. |
| **TUI** | None | Headless protocol server only. |
| **Desktop GUI** | None | Integrates into VS Code, Claude Desktop, Cursor, Windsurf, and similar hosts. |
| **IDE** | Partial | Ships one-click VS Code / Visual Studio install links and `agent-plugin/` metadata. |
| **Web** | Partial | Hosted remote HTTP `MCP` endpoint at `https://api.githubcopilot.com/mcp/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Go v2 module path:** Imports must use `github.com/github/github-mcp-server/v2` (tag `v2.0.0` predates this module-path fix).
* **Remote HTTP endpoint:** Hosted server listens at `https://api.githubcopilot.com/mcp/` with policy governance docs at `docs/policies-and-governance.md`.
* **Ecosystem extensions:** Ships `server.json`, `agent-plugin/`, `gemini-extension.json`, `.gemini-plugin/`, and `.goreleaser.yaml`.
* **License audit files:** Bundles `third-party-licenses.darwin.md`, `third-party-licenses.linux.md`, and `third-party-licenses.windows.md`.

---

## Core Concepts and Technical Mechanisms

* **Official GitHub `MCP` bridge:** Exposes repositories, commits, issues, pull requests, `Actions` workflows, `Dependabot` alerts, and discussions over `MCP`.
* **Go v2 module layout:** Organizes Go source packages under `cmd/`, `pkg/`, `internal/`, and `e2e/` with module path `github.com/github/github-mcp-server/v2`.
* **Hosted HTTP `MCP` endpoint:** Serves remote clients at `api.githubcopilot.com/mcp/` under rules documented in `docs/policies-and-governance.md`.
* **Local stdio and Docker modes:** Runs locally as a compiled Go binary or container built from the root `Dockerfile` and `.dockerignore`.
* **`MCP` registry and IDE metadata:** Publishes `server.json` alongside `agent-plugin/`, `gemini-extension.json`, and `.gemini-plugin/` for host discovery and installation.
* **Cross-platform release pipeline:** Builds binaries with `.goreleaser.yaml`, `go.mod`, `go.sum`, and `.golangci.yml` checks across desktop platforms.
* **Per-OS license attribution:** Ships `third-party-licenses.darwin.md`, `third-party-licenses.linux.md`, and `third-party-licenses.windows.md` for dependency compliance.
* **CI/CD and security triage:** Lets connected agents inspect failed `Actions` runs, release metadata, and `Dependabot` security findings.
* **Untrusted issue and PR boundary:** Processes external issue text and PR comments that require host-side taint framing against indirect prompt injection.
* **Scoped token custody:** Requires least-privilege `OAuth` or `PAT` credentials instead of broad plaintext repository tokens.
* **Optional external `Interop` target:** Connects to `srxd` via `MCP` with per-session `Cedar` grants (`CMD_MCP_CALL`), `ByoProxyInjected` auth, and `srx-audit.db` logs (`ADR-0007`).

```mermaid
flowchart LR
    Host["Sharbh srx (MCP Client + Cedar Grants)"] --> Mode{"Transport"}
    Mode --> Remote["Hosted HTTP: api.githubcopilot.com/mcp"]
    Mode --> Local["Local Go Binary / Docker (v2.4.1)"]
    Remote --> Gh["GitHub APIs: Repos / PRs / Actions / Dependabot"]
    Local --> Gh
```

---

## Release Notes and Feature Evolution

* **`v2.4.1` (`2026-12-17`, pushed `2026-12-21`, `35,448` stars, `5,596` forks, `MIT`):** Mature official Go v2 `MCP` server adding hosted remote HTTP access, `server.json` registry metadata, agent/Gemini extension manifests, end-to-end tests (`e2e/`), and per-OS third-party license manifests.

---

## Application Settings, Keybindings, and Configuration Schema

* **Server manifest:** Publishes `server.json` for `MCP` registry discovery.
* **Go build layout:** Uses `go.mod`, `go.sum`, `.golangci.yml`, `.goreleaser.yaml`, `cmd/`, `pkg/`, `internal/`, and `e2e/`.
* **Container image:** Includes a root `Dockerfile` and `.dockerignore`.

---

## Developer Workflow Analysis

1. **Choose hosted or local mode:** Operator selects either `https://api.githubcopilot.com/mcp/` or a local Go/Docker binary (`github/github-mcp-server`).
2. **Authenticate securely:** Engineer supplies scoped GitHub credentials inside the OS keyring (not plaintext config files).
3. **Gate write tools with `Cedar`:** Team grants read-only tools broadly and requires explicit per-session `CMD_MCP_CALL` approval for PR/issue/merge mutations.
4. **Automate triage:** Agent inspects CI runs, Dependabot alerts, commits, and PR diffs through standard `MCP` calls.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (external Go binary or remote HTTP `MCP` server).
* **GitHub traction:** `35,448` stars, `5,596` forks, and `541` open issues on `github/github-mcp-server` (`MIT`), release `v2.4.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Prompt injection via untrusted issues/PRs:** External GitHub issue text, PR comments, and code files are untrusted inputs that can steer write tools if unframed.
* **Broad token blast radius:** Over-privileged GitHub PATs let compromised agent loops push commits, leak private repos, or close issues.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `541` open issues; `v2.0.0` Go module path mismatch (fixed in newer tags); remote endpoint requires host policies and network connectivity.

---

## Architectural Trade-offs and Limitations

* **GitHub-specific external target:** Built strictly for GitHub's forge APIs, not local Git/VCS operations or other forges.
* **Go runtime outside Rust core:** Shipping a Go binary inside Sharbh would violate pure-Rust core posture; keeping it as external `MCP` `Interop` is clean.
* **Host-enforced policy need:** Tool-level safety depends on the calling `MCP` host (`srxd` `Cedar` grants and taint tracking).

---

## SWOT Analysis

* **Strengths:** Official first-party GitHub maintenance (`35,448` stars, `MIT`), complete Actions/PR/Dependabot coverage, dual hosted HTTP and local Go/Docker modes, and `server.json` compliance.
* **Weaknesses:** `541` open issues, GitHub-only scope, high prompt-injection risk from public issues/PRs, and external Go runtime dependency.
* **Opportunities:** Integrates smoothly with Sharbh's per-session `Cedar`-gated `CMD_MCP_CALL` architecture as a reference `Interop` forge bridge.
* **Threats:** Un-gated agent access to public GitHub issues/PRs creates a prime indirect prompt-injection vector without strict host taint checks.

---

## Competitive Positioning and TCO

| Dimension | GitHub MCP Server (`v2.4.1`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime language | Go binary / hosted HTTP | Pure-Rust `srx` `MCP` client |
| Forge scope | GitHub repos, PRs, Actions, security | Local Git + optional forge `Interop` |
| Auth custody | Host-supplied OAuth / PAT | OS keyring + `ByoProxyInjected` |
| Write-tool gating | Policy docs + host controls | Per-session `Cedar` grants (`CMD_MCP_CALL`) |
| Taint defense | Caller responsibility | Untrusted-data framing in `srxd` |

* **Operational TCO:** Consuming `github-mcp-server` as an optional external `MCP` target avoids reimplementing GitHub's full REST/GraphQL API surface while enforcing Sharbh's `Cedar` security policy.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Release engineer:** Wants agents to diagnose failing GitHub Actions runs, review Dependabot alerts, and prepare release notes via `MCP`.
* **Security operator:** Wants read-only defaults and explicit per-tool `Cedar` approval before any agent mutates PRs, issues, or branches.
* **Engineering team:** Wants optional remote HTTP or local Go `MCP` integration with zero lock-in to closed IDE plugins.
* **Switching costs:** Low; standard `MCP` config lets teams swap between hosted HTTP, local Docker, or other forge servers cleanly.

---

## STRIDE Threat Model

| Category | Risk in GitHub MCP Server (`v2.4.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Public issue author impersonates maintainer instructions | Frame external issue/PR text as untrusted data |
| **Tampering** | Indirect prompt injection opens or merges bad PRs | Gate mutating `MCP` tools with `Cedar` grants |
| **Repudiation** | Remote HTTP calls bypass local repo history | Log every `CMD_MCP_CALL` inside `srx-audit.db` |
| **Information Disclosure** | Over-scoped PAT reads private repos unintentionally | Store least-privilege token in OS keyring |
| **Denial of Service** | Unbounded repo/issue listing floods context tokens | Lazy tool loading and payload caps in `srxd` |
| **Elevation of Privilege** | Agent triggers CI workflow dispatch with secrets | Deny workflow-dispatch writes by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Prompt injection inside public GitHub issue | Unauthorized PR or comment action | Critical | Taint tracking + `Cedar` check | Require human approval on mutating tools |
| Broad GitHub PAT stored in plaintext config | Org-wide repo compromise | Critical | Secret scanner | Keep tokens in OS keyring + `ByoProxyInjected` |
| Remote `api.githubcopilot.com/mcp/` unreachable | Forge queries stall | Low | `MCP` health check | Fall back cleanly to local Go server or offline Git |
| Go `v2.0.0` module path break | Build error for library users | Low | Tag pinning | Pin `v2.4.1+` or release binaries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Release engineers, security operators, and agent builders connecting AI hosts to GitHub repositories, PRs, Actions workflows, and Dependabot alerts. |
| **Positioning & Messaging** | Official `MIT`-licensed Go v2 `MCP` bridge (`v2.4.1`, `35,448` stars) offering both local Go/Docker execution and hosted `api.githubcopilot.com/mcp/`. |
| **Distribution & Acquisition Channels** | Open-source distribution on `github/github-mcp-server` (`5,596` forks) with `server.json`, `.goreleaser.yaml`, `Dockerfile`, and one-click VS Code install links. |
| **Pricing, Packaging & Monetization** | Free `MIT` software (`$0` license) for Go binary and Docker modes; hosted HTTP endpoint pairs with Copilot accounts (`Undisclosed` standalone SLA). |
| **Sales Motion & Adoption Loop** | Developer registers `server.json` or `api.githubcopilot.com/mcp/` inside an `MCP` host to triage CI failures, Dependabot alerts, and PR diffs. |
| **Ecosystem, Partnerships & Moats** | First-party GitHub REST/GraphQL API coverage, `agent-plugin/` and `.gemini-plugin/` manifests, and per-OS third-party license audit files. |
| **Retention, Expansion & Risks** | GitHub-only forge lock-in, `541` open issues, broad PAT blast radius, and indirect prompt injection from untrusted public issues and PR comments. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Connect Sharbh's pure-Rust `srx` `MCP` client to `github-mcp-server` out of process without embedding Go dependencies.
* **Zero-lock-in local expansion:** Wrap every `CMD_MCP_CALL` in per-session `Cedar` grants, OS-keyring `ByoProxyInjected` auth, untrusted-data framing, and `srx-audit.db` logs (`ADR-0007`).
* **Boundary messaging:** Keep `github-mcp-server` strictly an optional GitHub forge bridge while core local VCS, `jj`, and `Forgejo` or `GitLab` workflows stay forge-neutral.

---

## How Sharbh Surpasses or Uses This

### What Makes GitHub MCP Server Effective Today

* Delivers official, `MIT`-licensed GitHub forge coverage (`35,448` stars, `v2.4.1`) across repositories, PRs, Actions CI/CD, Dependabot alerts, and discussions in both hosted HTTP and local Go/Docker modes.

### How Sharbh Outperforms or Uses It

* **First-class `Interop` client:** Connects to `github-mcp-server` over standard `MCP` without embedding Go into Sharbh's pure-Rust workspace.
* **Zero-trust forge gating:** Wraps every `CMD_MCP_CALL` with per-session `Cedar` grants, OS-keyring tokens, and untrusted-data framing for public issues and PRs (`ADR-0007`).
* **Unified local-first audit:** Records every forge read and write next to local CoW worktree receipts inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Over-broad GitHub PAT usage in plaintext client configuration files.
* Direct execution of mutating PR/issue/CI tools without explicit per-tool policy grants.
* Mandatory dependency on hosted remote HTTP endpoints for core repository work.

---

## Primary Sources

* [github/github-mcp-server Repository (MIT)](https://github.com/github/github-mcp-server)
* [github/github-mcp-server Releases](https://github.com/github/github-mcp-server/releases)

---

## Cross-References

* [MCP Protocol Dossier](../mcp/README.md)
* [MCP Inspector Dossier](../mcp-inspector/README.md)
* [FastMCP Dossier](../fastmcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
