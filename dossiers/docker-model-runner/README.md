# Docker Model Runner

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [docker/model-runner](https://github.com/docker/model-runner) *(`docs.docker.com/ai/model-runner`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** Docker CLI plugin (`docker model`) + **OCI** artifact engine + default **`llama.cpp`** backend
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Docker Model Runner** (`docker/model-runner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `docker/model-runner` | SPDX `Apache-2.0` | release `v1.2.10` | stars `669` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `docker model` CLI plugin (`install-runner`, pull, run, list) integrated with Docker Engine. |
| **TUI** | None | Logs output to stdout only; no full-screen terminal UI. |
| **Desktop GUI** | Full | Integrated into Docker Desktop settings (`docker desktop enable model-runner`). |
| **IDE** | Indirect | Editors and agents connect over OpenAI-compatible HTTP routes (`/engines/llama.cpp/v1/*`). |
| **Web** | Partial | Local HTTP API on port `12434` (TLS `12444`); no standalone browser IDE client. |
| **Mobile** | None | Targets desktop and server Docker hosts. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-standard engine prefix:** Exposes `/engines/llama.cpp/v1/models`, `/engines/llama.cpp/v1/chat/completions`, and `/engines/v1/models` instead of bare `/v1/*`.
* **Cloud-mode port shift:** `docker model install-runner` uses port `12434` (TLS `12444`) locally and `12435` (TLS `12445`) in cloud mode.
* **Host TCP toggle:** Docker Desktop uses `--tcp` and `--no-tcp` to expose or hide host-side `localhost:12434` access.
* **Bind override:** `--host` defaults to `127.0.0.1` so loopback remains the standard listener boundary.

---

## Core Concepts and Technical Mechanisms

* **OCI model packaging:** Stores LLM weights as versioned OCI artifacts distributed through Docker Hub and private enterprise registries.
* **Default `llama.cpp` engine:** Executes local GGUF inference via `llama.cpp` behind Docker-managed lifecycle orchestration.
* **Engine-scoped HTTP paths:** Routes requests through `/engines/llama.cpp/v1/chat/completions` and `/engines/v1/models` so multiple backends stay namespaced.
* **Dedicated TCP and TLS ports:** Listens on `12434` (plaintext loopback) and `12444` (TLS) for standard Docker Engine installations.
* **Cloud runner mode:** Shifts listener ports to `12435` (HTTP) and `12445` (TLS) when deployed in cloud mode.
* **Docker Desktop integration:** Ships native toggle controls (`--tcp`, `--no-tcp`, `docker desktop enable model-runner`) for macOS and Windows workstations.
* **Docker Engine standalone install:** `docker model install-runner --port 13434 --host 127.0.0.1` installs the runner daemon on Linux hosts.
* **Host-side GPU access:** Uses Docker Desktop Metal/CUDA integration or Docker Engine container GPU hooks instead of forcing manual C++ builds.
* **Loopback-first defaults:** Binds `--host 127.0.0.1` by default so external LAN callers cannot reach local models implicitly.
* **Why Sharbh uses it as Interop:** Teams standardized on Docker Desktop or Docker Hub model registries connect directly via `probe.rs` while Sharbh keeps core local inference pure Rust.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (probe.rs / http.rs)"] -.->|"127.0.0.1:12434 Interop"| Api["/engines/llama.cpp/v1/*"]
    Cli["docker model CLI / Desktop"] --> Runner["Docker Model Runner (v1.2.10)"]
    Oci["OCI Model Registry (Docker Hub)"] --> Runner
    Runner --> Api
    Runner --> Llama["llama.cpp Backend"]
```

---

## Release Notes and Feature Evolution

* **`v1.2.10` (pushed `2026-12-21`, verified `2026-12-23`, `669` stars, `Apache-2.0`):** Active `1.x` release supporting `docker model install-runner`, namespaced `/engines/llama.cpp/v1/*` routes, default port `12434` (TLS `12444`), and cloud mode ports `12435`/`12445`.
* **Docker ecosystem alignment:** Mirrors Docker's shift toward shipping local AI models as standard OCI artifacts alongside containers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--port` | `install-runner` | `12434` local (`12435` cloud) | Probed by `crates/srx-llm/src/probe.rs` |
| `--tls-port` | `install-runner` | `12444` local (`12445` cloud) | TLS endpoint option |
| `--host` | `install-runner` | `127.0.0.1` | Loopback boundary check |
| `--tcp` / `--no-tcp` | Docker Desktop | Enables or disables host TCP access | Required for `probe.rs` discovery |
| `/engines/llama.cpp/v1/chat/completions` | HTTP route | Engine-scoped completion path | `EngineKind::DockerModelRunner` |
| `/engines/v1/models` | HTTP route | Lists available OCI models | Fingerprinted by `probe.rs` |

---

## Developer Workflow Analysis

1. **Enable runner:** Developer activates Model Runner in Docker Desktop or executes `docker model install-runner --host 127.0.0.1`.
2. **Expose host TCP:** On Docker Desktop, engineer verifies `--tcp` is active so local tools reach `http://127.0.0.1:12434`.
3. **Pull OCI model:** Developer pulls a packaged model from Docker Hub or an internal registry.
4. **Auto-discover in Sharbh:** `crates/srx-llm/src/probe.rs` probes `127.0.0.1:12434` (`/engines/llama.cpp/v1/models` and `/engines/v1/models`) and routes via `EngineKind::DockerModelRunner`.
5. **Fallback without Docker:** Workstations without Docker run pure-Rust `srx-llm-local` directly (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness (includes Docker Desktop or daemon overhead plus `llama.cpp`).
* **GitHub traction:** `669` stars on `docker/model-runner` (`Apache-2.0`), release `v1.2.10`, pushed `2026-12-21`.
* **Decode parity vs `srx-llm-local`:** `Unmeasured` inside Sharbh's streaming harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); track upstream `docker/model-runner`, Docker Desktop, and bundled `llama.cpp` advisories.
* **Namespaced API trap:** Clients expecting bare `/v1/chat/completions` fail silently against `/engines/llama.cpp/v1/chat/completions` unless explicitly routed.
* **Daemon dependency risk:** Requires Docker Engine or commercial Docker Desktop on developer laptops.
* **User pain points:** Docker Desktop licensing boundaries for larger companies, heavy background RAM footprint, and extra OCI layer downloads.

---

## Architectural Trade-offs and Limitations

* **Heavy host prerequisite:** Bundles full Docker Engine/Desktop infrastructure just to serve a local LLM.
* **Custom endpoint prefix:** Breaks naive OpenAI client base URLs that omit `/engines/llama.cpp`.
* **Wrapped `llama.cpp` core:** Inherits C++ backend memory patterns and lacks `srxd` active-build lease coordination.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` runner (`v1.2.10`), native Docker CLI/Desktop UX, OCI registry distribution, loopback `127.0.0.1` default, and TLS port support. | Small standalone GitHub star count (`669`), Docker Desktop licensing friction for enterprises, heavy daemon overhead, and non-standard `/engines/` routes. |
| **Opportunities** | **Threats** |
| Capture enterprise Docker Hub customers already managing container images, RBAC, and vulnerability scans in one registry. | `RamaLama` (`MIT`), `Ollama`, and native pure-Rust binaries (`srx-llm-local`) serve models without Docker Desktop. |

* **Strategic takeaway:** `Docker Model Runner` lowers setup cost for existing Docker shops; Sharbh supports its `/engines/llama.cpp/v1/*` protocol via `http.rs` without inheriting Docker Desktop.

---

## Competitive Positioning and TCO

| Dimension | Docker Model Runner (`v1.2.10`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` (Desktop terms separate) | Clean-room `MIT` core |
| Runtime stack | Go CLI + Docker + `llama.cpp` | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| HTTP route prefix | `/engines/llama.cpp/v1/*` | Native IPC + standard `/v1/*` |
| Default listen port | `12434` (TLS `12444`) | Internal IPC or configured loopback |
| Packaging unit | OCI model artifacts + Docker Desktop | Compact Rust binary + raw GGUF weights |
| Memory coordination | External daemon | Integrated `srxd` Resource Lease Broker |

* **Operational TCO:** Optional `Interop` serves Docker-standardized teams while saving non-Docker developers from commercial Docker Desktop seat fees and daemon RAM overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Docker-native enterprise engineer:** Wants OCI-packaged local LLMs governed inside existing Docker Hub repositories and Desktop policies.
* **DevOps platform team:** Shares identical Compose-compatible model endpoints across laptops and CI runners.
* **Independent Rust developer:** Avoids Docker Desktop entirely and runs pure-Rust `srx-llm-local`.
* **Switching costs:** Low when clients handle `/engines/llama.cpp/v1/*`; Sharbh abstracts path differences inside `crates/srx-llm/src/http.rs`.

---

## STRIDE Threat Model

| Category | Risk in Docker Model Runner (`v1.2.10`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Local process hijacks TCP port `12434` | Fingerprint `/engines/llama.cpp/v1/models` in `probe.rs` |
| **Tampering** | Compromised OCI model artifact pulled from hub | Verify digests externally; pin allowed model names |
| **Repudiation** | Missing link between IDE action and model digest | Log endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Host-exposed plaintext HTTP on non-loopback `--host` | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Unbounded parallel requests stall Docker VM RAM | Apply `srxd` concurrency and token caps |
| **Elevation of Privilege** | Over-privileged Docker socket access from plugins | Never mount Docker sockets inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| `--no-tcp` disables port `12434` | `probe.rs` misses runner | Low | Connection refused | Fall back cleanly to `srx-llm-local` |
| Client hits `/v1/chat/completions` | HTTP `404` failure | Medium | Route mismatch | Route via `EngineKind::DockerModelRunner` |
| Docker Desktop stopped or unlicensed | Local model unavailable | Low | Health timeout | Use pure-Rust `srx-llm-local` default |
| VM memory ceiling causes OOM kill | Request drops mid-stream | High | Stream abort | Enforce client context and lease budgets |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams and developers already paying for Docker Desktop and Docker Hub registries. |
| **Positioning & Messaging** | Delivers local AI inference inside the existing `docker` CLI workflow with OCI artifact governance. |
| **Distribution & Acquisition Channels** | Distributed via Docker Desktop updates, `docker/model-runner` (`669` stars, `v1.2.10`, `Apache-2.0`), and Docker Docs. |
| **Pricing, Packaging & Monetization** | Runner source is `Apache-2.0` (`$0`); Docker Desktop commercial tiers apply at enterprise scale (exact model-runner revenue `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Top-down and bundled distribution through Docker Desktop's installed base rather than standalone OSS virality. |
| **Ecosystem, Partnerships & Moats** | Deep Docker Hub and Compose integration; constrained by Docker Desktop adoption and `RamaLama` rivalry. |
| **Retention, Expansion & Risks** | Heavy daemon footprint and non-standard `/engines/` paths cause friction with lightweight local agent tools. |

### Sharbh Counter-GTM Playbook

* **Built-in protocol adapter:** Auto-discover `127.0.0.1:12434` in `crates/srx-llm/src/probe.rs` and route `/engines/llama.cpp/v1/chat/completions` via `EngineKind::DockerModelRunner` (`ADR-0011`).
* **Zero-Docker default:** Keep Sharbh `Apache-2.0` core (`ADR-0006`) runnable with zero Docker Desktop seat fees or VM overhead.
* **No Docker socket exposure:** Refuse to mount or invoke host Docker sockets from `srx-sandbox`.

---

## How Sharbh Surpasses or Uses This

### What Makes Docker Model Runner Effective Today

* Packages local `llama.cpp` inference as OCI artifacts inside `docker model` and Docker Desktop (`v1.2.10`, `Apache-2.0`), with loopback `127.0.0.1:12434` and TLS `12444` defaults.

### How Sharbh Outperforms or Uses It

* **Dedicated route adapter:** `crates/srx-llm/src/probe.rs` fingerprints `/engines/llama.cpp/v1/models` and `/engines/v1/models` on port `12434`, and `http.rs` routes via `EngineKind::DockerModelRunner`.
* **Lighter native default:** Runs pure-Rust `srx-llm-local` (`gqa.rs`, `kv.rs`) without Docker VM overhead or commercial Desktop dependencies (`ADR-0011`).
* **Strict boundary control:** Protects `MIT` core licensing (`ADR-0006`) and blocks non-loopback plaintext HTTP traffic.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory Docker Desktop or daemon installation for everyday laptop inference.
* Non-standard `/engines/llama.cpp/v1/*` routes leaking into upper agent layers.
* Host Docker socket exposure inside developer sandboxes.

---

## Primary Sources

* [docker/model-runner Repository (Apache-2.0)](https://github.com/docker/model-runner)
* [Docker Model Runner Documentation](https://docs.docker.com/ai/model-runner/)

---

## Cross-References

* [RamaLama Dossier](../ramalama/README.md)
* [llama.cpp Dossier](../llama-cpp/README.md)
* [Ollama Dossier](../ollama/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
