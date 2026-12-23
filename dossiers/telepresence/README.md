# Telepresence

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [telepresenceio/telepresence](https://github.com/telepresenceio/telepresence) *(`www.telepresence.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) local-to-remote Kubernetes network bridge and intercept daemon (`charts/`, `cmd/`, `examples/`, `k8s/`, `packaging/`, `pkg/`, `rpc/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Telepresence** (`telepresenceio/telepresence`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `telepresenceio/telepresence` | SPDX `Apache-2.0` | release `v2.35.0` | stars `7,341` | pushed `2026-12-18` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `telepresence` Go CLI (`cmd/`) for `connect`, `intercept`, `replace`, `ingest`, `list`, and `status`. |
| **TUI** | None | Streaming stdout output only. |
| **Desktop GUI** | None | Headless CLI + background root/user daemons. |
| **IDE** | None | No bundled IDE; integrates externally via CLI. |
| **Web** | None | No built-in web UI in OSS core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **System-service root daemon (`v2.35.0`):** `.deb`, `.rpm`, and `.pkg` installers (`amd64` and `arm64`) support running the root daemon as a system service to avoid repeated `sudo` prompts.
* **Agent config directories in repo:** Upstream tracks `.claude/` and `.codex/` directories alongside Go code.
* **Argo Rollouts dependency (`go.mod`):** Integrates `github.com/datawire/argo-rollouts-go-client` and `compose-spec/compose-go/v2` (`v2.17.0`).
* **No root daemon in Sharbh:** Sharbh keeps Telepresence strictly external `Apache-2.0` `Interop` (`srx-sandbox`, `srx-policy`, `srxd`, `ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Dual-daemon architecture (`cmd/`, `pkg/`):** Splits local execution into a user daemon and a privileged root daemon handling TUN/DNS routing into remote clusters.
* **In-cluster Traffic Manager (`charts/`, `k8s/`):** Coordinates gRPC tunnel sessions (`rpc/`) and injects Traffic Agents alongside target services.
* **Traffic intercept and routing:** Redirects selected Kubernetes or OpenShift service requests over the encrypted tunnel to a process running on the developer laptop.
* **Local Compose integration (`go.mod`):** Imports `github.com/compose-spec/compose-go/v2` (`v2.17.0`) for bridging Compose-defined local services against remote clusters.
* **Cross-platform system installers (`v2.35.0`):** Packages Linux `.deb`/`.rpm` and macOS `.pkg` installers for both `amd64` and `arm64`.
* **Traffic Manager auth flaw (`CVE-2026-102340`):** High-severity `GHSA-j8j4-rw65-56r6` (`2026-07-22`) reports Traffic Manager gRPC had no authentication — any pod could claim an arbitrary namespace, intercept services, and receive victim environment secrets.
* **Tunnel session hijack flaw (`CVE-2026-102339`):** High-severity `GHSA-6j3h-rp73-6rvf` (`2026-07-22`) reports the tunnel endpoint accepted a caller-supplied session ID with zero ownership proof, letting attackers hijack active client sessions.
* **CI `pull_request_target` RCE (`GHSA-gc3r-m7gq-495f`):** Critical `2025-12-21` advisory documents unsafe `pull_request_target` CI execution via Makefile granting arbitrary code execution and write access.
* **Rapid `2.34–2.35` cadence:** Shipped `v2.34.0` (`2026-11-25`), `v2.34.1` (`2026-12-02`), and `v2.35.0` (`2026-12-17`).
* **Why Sharbh uses it as Interop:** Sharbh keeps local development isolated inside `srx-sandbox` and treats external `Telepresence` (`Apache-2.0`, `v2.35.0+`) strictly as opt-in dev-cluster `Interop` requiring human approval before root-daemon or intercept operations (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Local Process (srx-sandbox)"] -.->|"Opt-In Human Gate (v2.35.0+)"| TP["Telepresence CLI + Root Daemon (Apache-2.0)"]
    TP --> TM["Traffic Manager (gRPC Tunnel)"]
    TM --> Pod["Dev K8s / OpenShift Service"]
```

---

## Release Notes and Feature Evolution

* **`v2.35.0` (`2026-12-17`, pushed `2026-12-18`, `7,341` stars, `590` forks, `Apache-2.0`):** Published official Linux (`.deb`, `.rpm`) and macOS (`.pkg`) installers for `amd64` and `arm64` featuring system-service root daemon support.
* **`v2.34.1` (`2026-12-02`) and `v2.34.0` (`2026-11-25`):** Preceding patch and minor releases in late `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/telepresenceio/telepresence/v2`, `go 1.27.3`, `env/v11`, `compose-go/v2 v2.17.0`, `argo-rollouts-go-client`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.claude/`, `.codex/`, `build-aux/`, `charts/`, `cmd/`, `docs/`, `examples/`, `k8s/`, `packaging/`, `perf/`, `pkg/`, `regression_test/`, `rpc/`, `test-infra/`, `tools/`.
* **Configuration surface:** `config.yml` controlling cluster DNS rules, mapped namespaces, daemon socket paths, Helm Traffic Manager values, and intercept behavior.
* **Keybindings:** None (CLI-only workflow).

---

## Developer Workflow Analysis

1. **Require `v2.35.0+` and patched Traffic Manager:** Refuse clusters running unauthenticated Traffic Manager gRPC (`CVE-2026-102340`) or unverified tunnel session IDs (`CVE-2026-102339`).
2. **Restrict to disposable dev clusters:** Never run `telepresence intercept` against production clusters or from unattended agent loops.
3. **Redact intercepted env secrets:** Strip remote service environment variables before exposing runtime output to LLM prompts.
4. **Gate root-daemon operations:** Require explicit human confirmation before starting privileged TUN/DNS routing services.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,341` stars and `590` forks on `telepresenceio/telepresence` (`Apache-2.0`), release `v2.35.0`.
* **Tunnel latency, DNS resolution time, and root-daemon RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-j8j4-rw65-56r6` / `CVE-2026-102340` (High, `2026-07-22`):** Traffic Manager gRPC lacked auth — any pod could claim an arbitrary namespace, intercept services, and receive victim environment secrets.
* **`GHSA-6j3h-rp73-6rvf` / `CVE-2026-102339` (High, `2026-07-22`):** Tunnel endpoint accepted caller-supplied session ID with zero ownership proof, allowing active client session hijacking.
* **`GHSA-gc3r-m7gq-495f` (Critical, `2025-12-21`):** Unsafe `pull_request_target` CI workflow allowed arbitrary code execution and write access via Makefile.
* **Privileged root daemon surface:** Installing a persistent root system service for TUN/DNS interception enlarges local host attack surface.
* **User pain points:** Corporate VPN DNS conflicts with Telepresence TUN routing; Traffic Manager version skew vs. local CLI; serious July `2026` gRPC auth/hijack advisories.

---

## Architectural Trade-offs and Limitations

* **Full network/DNS transparency vs. root daemon complexity:** Virtualizing cluster DNS and routing at the OS TUN layer works across any language without `LD_PRELOAD`, yet requires a privileged root daemon and central Traffic Manager.
* **Central Traffic Manager blast radius:** Unauthenticated gRPC inside one shared cluster manager turned any compromised pod into a cross-namespace secret/traffic interceptor (`CVE-2026-102340`).
* **External scope:** Sharbh refuses to run privileged TUN/DNS daemons inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Established CNCF-aligned local-to-cluster network bridge (`7,341` stars, `590` forks, `Apache-2.0`) needing zero `LD_PRELOAD` hooks. | Serious July `2026` gRPC auth and session-hijack advisories (`CVE-2026-102340`, `CVE-2026-102339`) plus critical CI RCE (`GHSA-gc3r-m7gq-495f`). |
| Signed `.deb`/`.rpm`/`.pkg` installers (`amd64`/`arm64`) and `compose-go/v2` integration. | Persistent root daemon surface and corporate VPN/DNS conflicts. |

| Opportunities | Threats |
| :--- | :--- |
| Optional `Apache-2.0` `Interop` lane for dev teams bridging local services onto OpenShift/Kubernetes dev clusters. | Pure-Rust [mirrord](../mirrord/README.md) (`MIT`) avoids persistent root TUN daemons. |
| Session-ownership and gRPC auth lessons directly harden `srx-relay` and `srxd` RPC endpoints. | Ephemeral [vCluster](../vcluster/README.md) clusters reduce the need for shared Traffic Manager intercepts. |

* **Strategic takeaway:** Keep Telepresence strictly optional dev-cluster `Apache-2.0` `Interop` at `v2.35.0+`, requiring human gates and zero unattended production intercepts.

---

## Competitive Positioning and TCO

| Dimension | Telepresence (`v2.35.0`) | mirrord (`MIT`) | Sharbh Local Sandbox (`srx-sandbox`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` core | Clean-room `Apache-2.0` core |
| Implementation | Go (`1.27.3`) + root TUN daemon | Rust + `LD_PRELOAD` inject | Pure Rust (`Edition 2024`) |
| Pricing / cost | `$0` OSS | `$0` OSS (+ Teams) | `$0` core |
| Privilege model | Root system-service daemon | Syscall inject + agent pod | Unprivileged local confinement |
| Offline / air-gap | Needs reachable K8s cluster | Needs reachable K8s cluster | Fail-closed local-first default |
| Intercept auth | Hardened post-July `2026` CVEs | `jaq 3` child-sandbox filters | Capability-scoped IPC in `srxd` |

* **Operational TCO:** Useful for multi-service dev clusters requiring OS-level DNS bridging, with clear security overhead around root daemons and Traffic Manager auth.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cloud-native developer:** Wants local processes to call remote Kubernetes DNS names and receive intercepted dev requests cleanly.
* **Security engineer:** Wants proof that Traffic Manager enforces gRPC auth (`CVE-2026-102340`), validates session ownership (`CVE-2026-102339`), and isolates root daemons.
* **Platform engineer:** Wants clean `.deb`/`.rpm`/`.pkg` installs (`v2.35.0`) that coexist safely with corporate VPNs.
* **Switching costs:** Low when replacing with `mirrord` or `kubectl port-forward`; moderate for teams with Helm-managed Traffic Manager deployments across OpenShift clusters.

---

## STRIDE Threat Model

| Category | Risk in Telepresence (`v2.35.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Caller-supplied session ID hijack (`CVE-2026-102339`) | Cryptographic session tokens in `srx-relay` |
| **Tampering** | Unsafe `pull_request_target` CI RCE (`GHSA-gc3r-m7gq-495f`) | Strict CI trigger isolation |
| **Repudiation** | Ad-hoc intercepts modify shared dev routing | Log approvals in `srxd` audit receipts |
| **Information Disclosure** | Intercepted pod env secrets (`CVE-2026-102340`) | Redact env secrets before agent exposure |
| **Denial of Service** | Root TUN daemon breaks host VPN DNS | Never auto-enable TUN routing in `srx-sandbox` |
| **Elevation of Privilege** | Unauthenticated gRPC claims any namespace | Require `v2.35.0+` + human gate on intercept |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauth Traffic Manager gRPC (`CVE-2026-102340`) | Critical | Medium | Cross-NS secret & traffic hijack | Version + RBAC audit | Upgrade past patch; restrict manager |
| Session ID hijack (`CVE-2026-102339`) | High | Medium | Active client session takeover | Version probe | Upgrade to `v2.35.0+` |
| VPN/DNS conflict after `connect` | Medium | High | Lost laptop connectivity | `srx doctor` check | Disconnect daemon; restore DNS |
| Unattended agent intercepts prod service | Critical | Low | Live traffic disruption | `srx-policy` gate | Block `intercept` without approval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes and OpenShift platform teams debugging distributed microservices locally against shared remote dev clusters. |
| **Positioning & Messaging** | Markets fast local development against remote Kubernetes or OpenShift clusters (`www.telepresence.io`, `v2.35.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `telepresenceio/telepresence` (`7,341` stars), `.deb`/`.rpm`/`.pkg` installers, Homebrew, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); historical commercial SaaS/intercept revenues are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer productivity pull solving slow remote rebuild cycles inside microservice Kubernetes orgs. |
| **Ecosystem, Partnerships & Moats** | Longstanding CNCF-ecosystem brand (`7,341` stars), OpenShift support, and language-agnostic OS TUN/DNS routing. |
| **Retention, Expansion & Risks** | Entrenched in Helm-installed dev clusters; competes strongly with lighter Rust `mirrord` and ephemeral `vCluster` environments. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose Telepresence strictly as optional dev-cluster `Apache-2.0` `Interop` with zero root daemon bundled inside Sharbh.
* **Zero-lock-in land-and-expand path:** Default local development to unprivileged `srx-sandbox`, gating `connect`/`intercept` behind human approval.
* **Boundary messaging:** Enforce `v2.35.0+` (mitigating `CVE-2026-102340` and `CVE-2026-102339`), redact intercepted pod env vars, and enforce cryptographic session proof inside `srx-relay` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Telepresence Effective Today

* Provides language-agnostic OS-level DNS and network bridging (`7,341` stars, `Apache-2.0`, `v2.35.0`) between local processes and remote Kubernetes/OpenShift clusters.

### 2. How Sharbh Outperforms or Uses It

* **Zero root-daemon baseline:** Keeps local sandboxes unprivileged inside `srx-sandbox` (`Landlock`/`seccomp`/microVM) with zero TUN/DNS host tampering.
* **Auth-by-default RPC design:** Mirrors the lessons of `CVE-2026-102340` and `CVE-2026-102339` by requiring cryptographic caller identity and ownership proofs inside `srx-relay` and `srxd` (`ADR-0008`).
* **Human-gated `Interop`:** Permits dev-cluster `Telepresence` (`v2.35.0+`) only under `srx-policy` confirmation with secret redaction.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping unauthenticated gRPC control-plane endpoints (`CVE-2026-102340`).
* Accepting caller-supplied session IDs without cryptographic ownership proof (`CVE-2026-102339`).
* Installing persistent root system services for routine local developer tasks.

---

## Primary Sources

* [telepresenceio/telepresence Repository (Apache-2.0)](https://github.com/telepresenceio/telepresence)
* [Telepresence Official Website](https://www.telepresence.io)
* [Telepresence `v2.35.0` Release Notes](https://github.com/telepresenceio/telepresence/releases/tag/v2.35.0)
* [GHSA-j8j4-rw65-56r6 / CVE-2026-102340 (Traffic Manager Unauth gRPC)](https://github.com/telepresenceio/telepresence/security/advisories/GHSA-j8j4-rw65-56r6)
* [GHSA-6j3h-rp73-6rvf / CVE-2026-102339 (Tunnel Session Hijack)](https://github.com/telepresenceio/telepresence/security/advisories/GHSA-6j3h-rp73-6rvf)
* [GHSA-gc3r-m7gq-495f (`pull_request_target` CI RCE)](https://github.com/telepresenceio/telepresence/security/advisories/GHSA-gc3r-m7gq-495f)

---

## Cross-References

* [mirrord Dossier](../mirrord/README.md)
* [vCluster Dossier](../vcluster/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
