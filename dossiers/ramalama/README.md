# RamaLama

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [containers/ramalama](https://github.com/containers/ramalama)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** CLI orchestrator wrapping rootless **Podman / Docker** OCI containers (`llama.cpp`, `mlx-lm`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RamaLama** (`containers/ramalama`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containers/ramalama` | SPDX `MIT` | release `v0.26.0` | stars `3,142` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ramalama serve`, `ramalama run`, and OCI/Compose generation flags (`--generate=compose`). |
| **TUI** | None | Runs interactive terminal chat text only; no full-screen TUI. |
| **Desktop GUI** | None | Headless container CLI tool. |
| **IDE** | Indirect | Editors and agents connect to exposed OpenAI-compatible HTTP ports. |
| **Web** | Partial | Local HTTP inference server on port `8080` (or `8081`-`8090` scan); no full browser IDE. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auto-port scan:** Default `ramalama serve` port is `8080`; when busy, RamaLama probes free ports in `8081`-`8090`.
* **Compose export:** `--generate=compose` emits an OCI/Docker Compose YAML definition mapping `--port` into container `ports`.
* **Detached serving:** `-d` / `--detach` launches the containerized model server in the background.
* **Multi-registry URI syntax:** Accepts `ollama://` model identifiers alongside standard OCI registry model artifacts.

---

## Core Concepts and Technical Mechanisms

* **Container-first isolation:** Runs inference runtimes (`llama.cpp` or `mlx-lm`) inside rootless `Podman` or `Docker` containers rather than installing native libraries on the host.
* **OCI model distribution:** Treats models as versioned OCI artifacts that move through standard enterprise container registries.
* **Ollama URI compatibility:** Supports `ollama://` transport prefixes so users pull existing ecosystem model tags without running the Ollama daemon.
* **No background daemon:** Invokes container engines directly on demand rather than installing a persistent custom server daemon.
* **Auto-port conflict avoidance:** Defaults to `-p` / `--port 8080` and scans `8081`-`8090` automatically if port `8080` is occupied.
* **Explicit bind control:** `--host` lets operators lock serving to `127.0.0.1` or expose `0.0.0.0` explicitly.
* **Detached lifecycle:** `-d` / `--detach` keeps containerized OpenAI-compatible APIs alive for parallel IDE or CLI clients.
* **Compose generation:** `--generate=compose` exports repeatable deployment manifests directly from verified CLI flags.
* **GPU container passthrough:** Relies on `Podman` / `Docker` device plugins for accelerator access inside isolated containers.
* **Why Sharbh uses it as Interop:** Container-standardized enterprise shops can point `srx-llm` at RamaLama's loopback HTTP port while Sharbh defaults to native OS sandboxing via `srx-sandbox` and `srx-llm-local`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (probe.rs / http.rs)"] -.->|"Loopback HTTP Interop"| Port["HTTP API (:8080 or :8081-8090)"]
    Cli["ramalama serve (-p, --host, -d)"] --> Engine["Podman / Docker Rootless Container"]
    Engine --> Runtime["llama.cpp / mlx-lm Runtime"]
    Oci["OCI Registry / ollama:// Model"] --> Engine
    Port --> Runtime
```

---

## Release Notes and Feature Evolution

* **`v0.26.0` (pushed `2026-12-21`, verified `2026-12-23`, `3,142` stars, `MIT`):** Active `containers/` org release delivering rootless container model serving, `ollama://` and OCI transports, auto-port scanning (`8080`-`8090`), and `--generate=compose` export.
* **Ecosystem alignment:** Backed under the `containers` GitHub organization alongside `Podman`, `Buildah`, and `Skopeo`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `-p`, `--port` | CLI flag | `8080` (scans `8081`-`8090` if busy) | Fingerprinted by `probe.rs` |
| `--host` | CLI flag | Bind address (`127.0.0.1` or `0.0.0.0`) | Loopback enforced by `srx-llm` |
| `-d`, `--detach` | CLI flag | Background container execution | External supervised process |
| `--generate=compose` | CLI flag | Prints OCI/Docker Compose YAML | External deployment artifact |
| `ollama://` URI | Model arg | Pulls model using Ollama transport | External registry cache |

---

## Developer Workflow Analysis

1. **Choose model URI:** Developer selects an OCI artifact or `ollama://` tag such as `ollama://smollm:135m`.
2. **Launch container server:** Developer runs `ramalama serve --port 8081 ollama://smollm:135m` via rootless `Podman` or `Docker`.
3. **Export ops manifest:** Platform engineer runs `--generate=compose` to promote the same config into staging or CI.
4. **Auto-discover in Sharbh:** `crates/srx-llm/src/probe.rs` detects the loopback endpoint and `http.rs` routes via `parse_slug("ramalama")`.
5. **Fallback without containers:** Laptops without `Podman` or `Docker` run pure-Rust `srx-llm-local` directly (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness (includes container runtime overhead plus wrapped `llama.cpp` or `mlx-lm` engine).
* **GitHub traction:** `3,142` stars on `containers/ramalama` (`MIT`), release `v0.26.0`, pushed `2026-12-21`.
* **Container image size:** Varies by GPU backend image (`CUDA`, `ROCm`, `Vulkan`, CPU) and remains `Unmeasured` in Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); track upstream `containers/ramalama`, `Podman`, and wrapped `llama.cpp` advisories.
* **Strong isolation story:** Rootless `Podman` containers restrict host filesystem visibility compared to raw native model servers.
* **Broad `--host 0.0.0.0` risk:** Binding all interfaces without TLS or bearer auth exposes local inference endpoints on shared networks.
* **User pain points:** Multi-GB container image pulls, GPU passthrough setup friction on macOS/Windows, and slower cold start than a native binary.

---

## Architectural Trade-offs and Limitations

* **Container dependency:** Requires `Podman` or `Docker` installed and configured with GPU drivers before first inference.
* **Added startup layer:** Container image checks, namespace creation, and port scanning add latency over native `srx-llm-local` startup.
* **Wrapped engine ceiling:** Inherits memory footprint, KV behavior, and bugs from the underlying `llama.cpp` or `mlx-lm` image.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong `MIT` governance under `containers/`, rootless OCI isolation, `ollama://` support, no custom daemon, and `--generate=compose`. | Requires `Podman`/`Docker` runtime, large container image pulls, GPU passthrough complexity, and slower cold start than native binaries. |
| **Opportunities** | **Threats** |
| Standardize OCI-packaged enterprise model supply chains using existing registries and scanners. | `Docker Model Runner` competes directly on OCI artifacts while native Rust binaries bypass containers on laptops. |

* **Strategic takeaway:** `RamaLama` excels where corporate policy mandates OCI containers; Sharbh connects via HTTP `Interop` while keeping native `srx-sandbox` isolation on developer laptops.

---

## Competitive Positioning and TCO

| Dimension | RamaLama (`v0.26.0`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python CLI + Podman/Docker + `llama.cpp`/`mlx-lm` | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| Isolation model | Rootless OCI container namespaces | Native OS `srx-sandbox` |
| External daemon | Needs Podman/Docker engine | Zero container engine required |
| Distribution unit | Multi-GB OCI container images | Compact Rust binary + raw model weights |
| Port behavior | `8080` default (scans `8081`-`8090`) | Internal IPC or configured loopback |

* **Operational TCO:** Supporting `RamaLama` as optional `Interop` gives OCI-governed teams zero friction without forcing `Podman` or `Docker` onto every laptop user.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Red Hat / Podman platform engineer:** Wants rootless container governance and OCI registry signing for local developer AI models.
* **DevOps team:** Uses `--generate=compose` to share identical model-serving configs between laptops and CI runners.
* **Solo developer:** Prefers zero-container native startup and chooses `srx-llm-local`.
* **Switching costs:** Low; RamaLama exposes OpenAI-compatible HTTP, so switching between `RamaLama`, `Docker Model Runner`, and `srx-llm-local` requires only an endpoint change.

---

## STRIDE Threat Model

| Category | Risk in RamaLama (`v0.26.0`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Auto-scanned port `8081`-`8090` hits unrelated local service | Verify OpenAI JSON schema and `owned_by` in `probe.rs` |
| **Tampering** | Compromised OCI image or model layer | Verify registry digests before external startup |
| **Repudiation** | Detached container logs lack IDE request attribution | Record endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | `--host 0.0.0.0` exposes prompts on plaintext LAN | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Containerized model fills host RAM without lease checks | Bound client concurrency via `srxd` leases |
| **Elevation of Privilege** | Privileged container fallback or host volume mount | Never launch privileged containers from `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Podman/Docker daemon missing | Server fails to start | Medium | Health check | Fall back cleanly to `srx-llm-local` |
| Port `8080` shifts to `8081`-`8090` | Client misses endpoint | Low | `probe.rs` port scan | Support explicit endpoint URL override |
| GPU passthrough misconfigured | Falls back to slow CPU | Medium | Low `tok/s` telemetry | Check `CalibrationStore` v2 and container flags |
| Large OCI image pull fails offline | Air-gap startup blocked | High | Pull error | Keep pure-Rust offline runtime as default |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux-first developers, Fedora/RHEL shops, and enterprise platform teams standardized on `Podman`, rootless containers, and OCI registries. |
| **Positioning & Messaging** | Makes local AI models behave like standard OCI containers with zero custom daemon and `ollama://` familiarity. |
| **Distribution & Acquisition Channels** | Distributed via `containers/ramalama` (`3,142` stars, `v0.26.0`, `MIT`), PyPI, and Linux distro packages. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source project (`$0`); enterprise backing revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up container-engineer adoption turning into standardized enterprise OCI model registries. |
| **Ecosystem, Partnerships & Moats** | Strong `containers/` org pedigree (`Podman`, `Buildah`, `Skopeo`); faces direct rivalry from `Docker Model Runner`. |
| **Retention, Expansion & Risks** | Heavy container image size and slower desktop GPU UX create friction versus native Rust inference engines. |

### Sharbh Counter-GTM Playbook

* **Native sandbox parity without containers:** Deliver OS-level isolation via `srx-sandbox` and pure-Rust `srx-llm-local` with zero `Podman` or `Docker` prerequisite (`ADR-0011`, `ADR-0006`).
* **Optional OCI-team bridge:** Route existing `RamaLama` loopback servers via `crates/srx-llm/src/probe.rs` and `parse_slug("ramalama")` in `http.rs`.
* **Air-gap reliability:** Keep offline raw-weight execution inside the `MIT` core without multi-GB container image pulls.

---

## How Sharbh Surpasses or Uses This

### What Makes RamaLama Effective Today

* Reached `3,142` stars (`v0.26.0`, `MIT`) under the `containers` organization by applying rootless OCI container isolation, `ollama://` URI support, and `--generate=compose` to local AI serving.

### How Sharbh Outperforms or Uses It

* **Loopback `Interop` routing:** `crates/srx-llm/src/probe.rs` fingerprints active servers as `RuntimeClass::DiscoveredBestEffort`, and `crates/srx-llm/src/http.rs` accepts `parse_slug("ramalama")`.
* **Container-free native default:** Executes pure-Rust `srx-llm-local` (`gqa.rs`, `kv.rs`) directly inside `srx-sandbox` with lower cold-start and zero container image overhead (`ADR-0011`).
* **Zero hidden daemon:** Preserves `MIT` core control (`ADR-0006`) and refuses non-loopback plaintext HTTP traffic.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory `Podman` or `Docker` installation for basic laptop inference.
* Multi-gigabyte OCI container layers that duplicate runtimes and slow offline setup.
* Wrapped C++/Python memory footprints detached from `srxd` Resource Lease Broker accounting.

---

## Primary Sources

* [containers/ramalama Repository (MIT)](https://github.com/containers/ramalama)

---

## Cross-References

* [Docker Model Runner Dossier](../docker-model-runner/README.md)
* [llama.cpp Dossier](../llama-cpp/README.md)
* [Ollama Dossier](../ollama/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
