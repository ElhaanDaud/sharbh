# Llamafile

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mozilla-ai/llamafile](https://github.com/mozilla-ai/llamafile) *(renamed from `Mozilla-Ocho/llamafile`)*
* **Access & License:** Open-source, **Apache-2.0** (GitHub API reports `NOASSERTION` due to mixed repo notices; `llama.cpp`/`whisper.cpp` deltas **MIT**; bundled model weights carry separate creator licenses)
* **Language / Stack:** C/C++, `Cosmopolitan Libc` (`APE` single-file format), `llama.cpp`, `whisper.cpp` (`whisperfile`), `GGUF` weights, built-in HTTP server/chat UI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Llamafile** (`Mozilla-Ocho/llamafile`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla-ai/llamafile` | SPDX `NOASSERTION` | release `0.10.7` | stars `26,943` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Llamafile (`0.10.7`), created by Justine Tunney and maintained under Mozilla.ai, collapses `llama.cpp` (or `whisper.cpp` via `whisperfile`) together with quantized `GGUF` weights into a single zip-backed Actually Portable Executable (`APE`) built with `Cosmopolitan Libc`.

* **Single-file cross-OS distribution:** Runs the same binary natively across Linux, macOS, Windows, FreeBSD, OpenBSD, and NetBSD on `x86_64` and `aarch64` with zero Python or CUDA toolkit installation.
* **`Cosmopolitan Libc` `APE` format:** Combines multi-platform executable headers with a `zipalign`-aligned embedded filesystem carrying runtime assets and optional `GGUF` weights.
* **Aligned `v0.10.x` `llama.cpp` tracking:** Restructured `v0.10.x` builds to follow upstream `llama.cpp` closely, reducing lag behind new model architectures and quantization schemes.
* **Built-in Web UI and OpenAI API:** Starts a local HTTP server (commonly `http://localhost:8080`) serving both a browser chat UI and OpenAI-compatible `/v1/chat/completions` endpoints.
* **Automatic hardware detection:** Attempts GPU acceleration across `Metal`, `CUDA`, `ROCm`, and `Vulkan` and falls back to CPU SIMD execution when GPUs are absent.
* **Sibling `whisperfile` packager:** Applies the same `APE` packaging pattern to `whisper.cpp` for standalone local speech-to-text distribution.
* **Weight-license separation:** Software wrapper is `Apache-2.0` (`MIT` deltas on `llama.cpp`), while embedded model checkpoints retain separate upstream weight licenses (`Meta Llama`, `Apache-2.0`, `MIT`, or research-only terms).
* **Air-gapped handoff artifact:** Works well for packaging one merged fine-tuned `GGUF` model into a portable offline demo or archival bundle.
* **Zero runtime install prerequisites:** End users run `chmod +x` (or rename `.exe` on Windows) instead of debugging Python virtual environments.
* **Separate from primary runtime:** Bundling engine code inside every model file duplicates `llama.cpp` per checkpoint rather than sharing one updateable daemon.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Single executable supports `--server`, `--cli`, `--prompt`, `-m <model.gguf>`, and GPU flags. |
| TUI | Partial | Interactive terminal chat mode inside the CLI binary; no persistent multiplexer TUI. |
| Desktop GUI | None | No native desktop app; opens a local browser UI automatically on launch. |
| IDE | None | Integrates indirectly via OpenAI-compatible HTTP endpoint (`localhost:8080`). |
| Web | Full | Embedded browser chat UI served straight from the local `APE` executable. |
| Mobile | None | Targets desktop/server OSes (`macOS`, `Linux`, `Windows`, `BSD`). |
| Tablet | None | No tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **macOS `Metal` DSO compilation:** First run compiles a local Metal dynamic library via Xcode Command Line Tools (`xcode-select --install`), cached under `$TMPDIR/.llamafile` or `$HOME/.llamafile`.
* **macOS Gatekeeper and `zsh` quirks:** Unsigned `APE` files trigger Gatekeeper prompts; older `zsh` builds require wrapping execution in `sh -c './model.llamafile'`.
* **Windows 4 GB PE cap:** Windows executable limits cap single-file bundled `.exe` Llamafiles around 4 GB; larger models load via external `-m weights.gguf`.
* **SPDX `NOASSERTION` check:** GitHub API reports `NOASSERTION` because the repo mixes `Apache-2.0` wrapper code and `MIT` upstream deltas; verify bundled model weight licenses independently.

---

## Architecture

```mermaid
flowchart LR
  File["Single APE File (model.llamafile)"] --> Cosmo["Cosmopolitan Libc Loader"]
  Cosmo --> Engine["Embedded llama.cpp / whisper.cpp Engine"]
  File --> GGUF["Embedded zipalign GGUF Weights"]
  GGUF --> Engine
  Engine --> HW["Metal (DSO) / CUDA / ROCm / Vulkan / CPU"]
  Engine --> Server["HTTP OpenAI API + Local Browser UI (:8080)"]
```

* Bundling engine plus weights maximizes portability for single demos, but duplicates runtime maintenance and forfeits centralized GPU lease arbitration inside an ADE.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`0.10.7`, pushed `2026-12-17`):** Upstream maintains `26,939` GitHub stars under `Apache-2.0` wrapper (`MIT` deltas; API reports `NOASSERTION`).
* **Aligned `v0.10.x` engine tracking:** Restructured builds to follow upstream `llama.cpp` closely so new model architectures and quantizations land faster.
* **Single-file `APE` portability:** Uses `Cosmopolitan Libc` and `zipalign`-aligned embedded assets to run one executable across Linux, macOS, Windows, and BSDs.
* **Sibling `whisperfile` packager:** Extended the identical `APE` bundling format to `whisper.cpp` for offline speech-to-text distribution.
* **Embedded serving UX:** Bundles local OpenAI-compatible `/v1/chat/completions` serving and a built-in browser chat UI (`localhost:8080`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `--server` / `--cli` / `--prompt` | CLI flags | Selects HTTP server, interactive terminal chat, or one-shot prompt mode. | Optional packaging/export target only; never default `srx-llm` engine. |
| `-m <model.gguf>` | Model loading | Loads external `GGUF` weights (mandatory above Windows 4 GB PE cap). | Sharbh loads standalone `GGUF` files directly in shared `srx-llm`. |
| `$TMPDIR/.llamafile` / `$HOME/.llamafile` | macOS cache | Caches locally compiled `Metal` DSO built via Xcode Command Line Tools. | Avoided in `srx-llm` via shared prebuilt native inference workers. |
| `sh -c './model.llamafile'` | Shell quirk | Works around older `zsh` execution quirks on unsigned `APE` files. | Eliminated when running standard native `srx-llm` binaries. |
| Weight license manifest | Distribution | Separates wrapper (`Apache-2.0`/`MIT`) from bundled model terms. | Export manifests record base-model license, lineage, and `SHA-256`. |

---

## Developer Workflow Analysis

1. **Export fine-tuned `GGUF`:** After `Unsloth`, `Axolotl`, or `TRL` training, the engineer produces a quantized `GGUF` checkpoint file.
2. **Package portable bundle:** Optionally pack weights into a `llamafile` (`APE`) archive for air-gapped demos or archival sharing across desktop OSes.
3. **Launch local endpoint:** Recipients execute the single binary (`--server`) to serve OpenAI-compatible HTTP endpoints and browser chat on `localhost:8080`.
4. **Keep runtime lean in Sharbh:** For daily ADE coding, `srx-llm` loads standalone `GGUF` files into one lease-managed runtime with zero duplicate engines or Xcode DSO compilation.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `26,939` GitHub stars, release `0.10.7`, pushed `2026-12-17`, GitHub API SPDX `NOASSERTION` (`Apache-2.0` wrapper / `MIT` deltas).
* **Size limit:** Windows PE format enforces a 4 GB single-file executable limit, blocking bundled 7B+ Q4/Q8 models without external `-m` weights.
* **Benchmark note:** Sharbh contains no local token-per-second benchmark comparing Llamafile `0.10.7` against standalone `llama-server` or `mistral.rs`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Apple Silicon bootstrap friction:** Requiring Xcode Command Line Tools on first run to compile a Metal DSO breaks zero-install UX on clean macOS machines.
* **Per-model engine duplication:** Updating `llama.cpp` for a CVE or new architecture requires rebuilding or re-downloading every bundled Llamafile rather than upgrading one shared runtime.
* **No Resource Lease Broker control:** Standalone Llamafile servers manage GPU VRAM independently outside `srxd`'s unified memory arbitration.
* **Gatekeeper / shell friction:** Unsigned `APE` executables trigger OS security warnings and shell-exec quirks on macOS and enterprise endpoint monitors.
* **Bundled weight license risk:** Shipping a single file blurs software licensing (`Apache-2.0`/`MIT`) with embedded weight terms unless manifests record both explicitly.

---

## SWOT Analysis

* **Strengths:** Iconic single-file cross-OS `APE` portability (`26,939` stars at `0.10.7`), aligned `v0.10.x` `llama.cpp` tracking, zero Python setup, and clean `whisperfile` reuse.
* **Weaknesses:** Requires Xcode Command Line Tools for first-run macOS Metal DSO compilation, Windows 4 GB PE limit, duplicate engine binaries per model, and unsigned Gatekeeper prompts.
* **Opportunities:** Gives Sharbh an optional archival/demo export format for sharing fine-tuned `GGUF` weights cleanly across air-gapped teams.
* **Threats:** Unpatched `llama.cpp` CVEs linger inside old bundled Llamafiles, and conflated wrapper-versus-weight licenses confuse compliance audits.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unsigned `APE` executables bypass normal OS publisher checks if Gatekeeper is waived. | Record `SHA-256` digests and verify model provenance inside `srx-llm`. |
| Tampering | Mixed `zipalign` weights lack integrated signature verification in legacy bundles. | Pin external `GGUF` checkpoints by hash in Sharbh's local model store. |
| Repudiation | Standalone files omit centralized records of model lineage and training runs. | Emit dual license and lineage manifests alongside optional exports. |
| Information Disclosure | Default `localhost:8080` HTTP listener accepts unauthenticated local requests. | Use peer-authenticated `UDS` IPC inside `srxd` instead of open HTTP ports. |
| Denial of Service | Standalone servers allocate VRAM blindly outside host memory arbitration. | Load daily weights through `srx-kernel` Resource Lease Broker. |
| Elevation of Privilege | Unsandboxed downloaded `APE` binaries execute arbitrary code as host user. | Confine optional external inference processes inside `srx-sandbox`. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Llamafile (`0.10.7`) | Shared `llama-server` / `mistral.rs` | Sharbh (`srx-llm` + Export `Interop`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` / `MIT` (`NOASSERTION` API) | `MIT` / `Apache-2.0` | Core `MIT` + explicit weight manifests |
| Upgrade model | Rebuild every bundled file | Upgrade one shared engine | One shared `srx-llm` engine |
| Disk footprint | Duplicates engine per model | Shared binary + `GGUF` files | Shared binary + `GGUF` files |
| macOS Metal setup | First-run Xcode DSO compile | Native prebuilt Metal | Native prebuilt worker |
| Air-gap / offline mode | Excellent single-file handoff | Excellent with local `GGUF` | Offline daily + optional `APE` export |
| Operating cost / TCO | High update churn across files | Low maintenance overhead | Low ops + unified VRAM lease broker |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML demo / eval engineer:** Needs one portable offline file to hand off a fine-tuned model across Linux, macOS, and Windows machines.
* **Daily local-coding developer:** Needs fast GPU startup without compiling Metal DSOs or redownloading duplicate inference engines.
* **Compliance officer:** Needs wrapper code licenses (`Apache-2.0`/`MIT`) separated clearly from embedded model-weight restrictions.
* **Switching friction and migration:** External `-m model.gguf` checkpoints load straight into `srx-llm` with zero weight conversion cost.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Clean macOS startup failure | Xcode Command Line Tools missing on machine | Metal DSO compile fails at first run | High | Use prebuilt native workers inside `srx-llm` for daily inference. |
| Windows bundle truncation | Bundled `GGUF` exceeds 4 GB PE format cap | Executable fails to package or run | Medium | Keep `GGUF` files external and load with `-m` or `srx-llm`. |
| Stale embedded engine CVE | Old Llamafile retains vulnerable `llama.cpp` | Security exposure across archived files | High | Run daily workloads on one centrally updated `srx-llm` runtime. |
| Weight license mismatch | Single file hides non-permissive model terms | Compliance block on redistribution | High | Record software and weight licenses separately in export manifests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML demo engineers, air-gapped evaluation teams, and edge operators who distribute merged `GGUF` checkpoints across mixed desktop OSes without Python setup. |
| **Positioning & Messaging** | Mozilla.ai positions Llamafile (`0.10.7`) as a single-file `APE` executable via `Cosmopolitan Libc` that collapses `llama.cpp` or `whisper.cpp` with quantized weights. |
| **Distribution & Acquisition Channels** | Distributes organically through GitHub (`mozilla-ai/llamafile`, `26,943` stars), Mozilla.ai project channels, and pre-built `whisperfile` or `GGUF` demo bundles. |
| **Pricing, Packaging & Monetization** | Ships at `$0` open-source (`Apache-2.0` wrapper, `MIT` upstream deltas, `NOASSERTION` GitHub SPDX); commercial services or enterprise support pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer runs `chmod +x` or `--server`, launches the `localhost:8080` chat UI and OpenAI API, and shares the portable binary across teams. |
| **Ecosystem, Partnerships & Moats** | Aligns `v0.10.x` builds closely with `llama.cpp` (`Metal`, `CUDA`, `ROCm`, `Vulkan`) and pairs `llamafile` with `whisperfile` across six operating systems. |
| **Retention, Expansion & Risks** | Retention drops for daily coding because of duplicate per-model engines, Windows `4 GB` PE caps, Xcode `Metal` DSO compilation, and stale CVE drift; metrics `Undisclosed`. |

### Sharbh Counter-GTM Playbook

* Position `llamafile` strictly as an optional `Interop` export format for air-gapped demos after `Unsloth`, `Axolotl`, or `TRL` training produces `GGUF` artifacts.
* Migrate daily users onto `srx-llm` (`ADR-0011`), which loads standalone `-m model.gguf` checkpoints into one shared engine under `srx-kernel` VRAM leases.
* Keep external `APE` binaries optional and confined in `srx-sandbox` (`ADR-0007`), while Sharbh export manifests separate software licenses from model-weight terms and `SHA-256` hashes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Frictionless single-file `APE` packaging combining engine and `GGUF` weights across Linux, macOS, Windows, and BSDs (`x86_64`/`aarch64`).
* Clean archival/export format for sharing merged fine-tuned demos or air-gapped evaluation handoffs.
* Updated `v0.10.x` architecture reduces drift from upstream `llama.cpp`.

### How Sharbh Outperforms or Uses It
* **Optional export/packaging `Interop` only:** Offered strictly as an optional export format after `Unsloth`, `Axolotl`, or `TRL` distillation produces a `GGUF` artifact—never as Sharbh's daily inference engine.
* **Shared `llama.cpp` / `mistral.rs` runtime:** `srx-llm` loads standalone `GGUF` files directly into one lease-managed engine binary, avoiding duplicate runtimes, first-run Xcode DSO compilation, and Gatekeeper prompts.
* **Dual license provenance:** Export manifests record base-model weight license, training lineage, and `SHA-256` checksums separately from the software wrapper.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Xcode Command Line Tools requirement on first launch to enable Apple Silicon Metal acceleration.
* No inference engine binary duplicated inside every downloaded model file.
* No conflated software vs model-weight licensing metadata.

---

## Primary Sources

* [mozilla-ai/llamafile GitHub repository](https://github.com/mozilla-ai/llamafile)
* [Mozilla.ai Llamafile project page](https://www.mozilla.ai/)
* [mozilla-ai/llamafile releases (0.10.7)](https://github.com/mozilla-ai/llamafile/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
