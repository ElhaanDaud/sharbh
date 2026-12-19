# Feature Spec: Local LLM Inference and Cluster Burst

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-llm-worker`, `ade-cluster-bridge`, `ade-telemetry`
* **ADRs:** [ADR-0006](../design/adr/transport.md)
* **References:** [Feature Matrix](./matrix.md) | [Auth Rotation](./auth.md) | [ADR-0006](../design/adr/transport.md)

Sharbh runs local-first on a 16 GB laptop with zero Kubernetes tax, yet bursts heavy verification and DAG workloads onto CNCF clusters on demand.

---

## 1. Local LLM Inference and Constrained Decoding (`ade-llm-worker`)

* **Unified transport:** Wrap `opencode-ai` (`MIT`, MSRV `1.88.0`, 38 providers, `rustls`, `tear-pbt`) behind `LlmTransport` with `.no_auth()` pointing at the host credential proxy (per [ADR-0006](../design/adr/transport.md)).
* **Local engines:** Support `mistral.rs` natively and optional external `llama-server`, `mlx-lm`, or `Exo` pools for airgapped and privacy-sensitive tasks.
* **Constrained decoding:** Apply `llguidance` grammars so local smaller models emit valid tool JSON, patch edits, and structured review envelopes reliably.
* **VRAM lease lifecycle:** Track GPU VRAM and Apple unified memory inside the Resource Lease Broker. Issue a 5 s soft unload ack before force-killing idle model workers.
* **Offline cost catalog:** Cache `models.dev` (`MIT`) locally to supply accurate context windows and pricing for the 5 SQLite breakers.
* **Local telemetry:** Write rotating local JSONL queried by embedded `duckdb`. Export opt-in `OTLP` GenAI spans (`gen_ai.*`) only when configured.
* **Distillation hooks:** Support local trace export (redacted via egress scrubber) for optional on-device router and LoRA tuning jobs.

---

## 2. Zero-K8s-Tax Cluster Burst (`ade-cluster-bridge`)

* **Offline footprint:** Do not spawn `ade-cluster-bridge` (`<50 MB` idle budget) in local-only mode.
* **Compile-time isolation wall:** CI checks `cargo tree --no-default-features` and `--all-features` on `ade-daemon`, `ade-kernel`, `ade-proto`, and `ade-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` crates may appear.
* **Nine local-default traits (opaque IDs, zero `PathBuf` or K8s types):**
  1. `Principal` (local peer creds and tokens; `SPIFFE` SVID in cluster).
  2. `SandboxProvider` (fail closed on platform mismatch; never burst Xcode/Metal builds to Linux pods).
  3. `LocalIpcTransport` (ordered FD-passing UDS).
  4. `ClusterEventBus` (`async-nats` JetStream with `idempotency_key` and lease fencing).
  5. `WorkflowRunner` (SQLite WAL DAG locally; `Argo` or `Tekton` remotely).
  6. `PolicyEngine` (in-process `cedar-policy` locally; optional `OPA` overlay).
  7. `ArtifactSigner` (offline Ed25519 and `sigstore` bundles; opt-in keyless Fulcio/Rekor/TUF).
  8. `DbBranchProvider` (SQLite snapshot, `Dolt`, or `Neon`).
  9. `TelemetrySink` (local JSONL + `duckdb`; opt-in `OTLP`).
* **One-way GitOps export:** Compile `.ade/` plus Git one-way into read-only `kagent` CRDs.
* **Offline state machine:** Operate cleanly in `Local-Full`, `Degraded-Queued`, or `Blocked-Requires-Network`.

---

## 3. Trade-offs and Mitigations

* **Platform burst mismatches:** Descriptor checks in `SandboxProvider` refuse cross-OS bursts (for example macOS Metal suites targeting Linux nodes).
* **Telemetry schema drift:** Map typed internal `AdeSpanEvent` values onto explicit `KeyValue` strings pinned to `semconv-genai-dev`.

---

## 4. Verification Targets

* Enforce the `cargo tree` K8s-crate wall on every pull request in CI.
* Verify `ade-llm-worker` honors the 5 s soft unload ack before reclamation under memory pressure.
