# Daytona

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [daytonaio/daytona](https://github.com/daytonaio/daytona)
* **Access & License:** **Major June 2026 pivot:** legacy `daytonaio/daytona` **archived & frozen** (`Apache-2.0`); **Daytona 2.0 server/runtime Proprietary**; client SDKs (Python/TS/Go) **Apache-2.0**
* **Language / Stack:** Closed microVM server (Firecracker, gVisor, etc.) behind proprietary control plane + `Apache-2.0` SDKs *(internal v2 control-plane language unverified)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Daytona**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `daytonaio/daytona` | release `v0.190.0` | stars `71,096` | pushed `2026-07-24` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Daytona pivoted in June 2026 from an open-source self-hosted workspace platform into a closed-source managed sandbox service citing AI-assisted vulnerability scanning of open-source isolation code.

* **Managed Hardened MicroVMs:** Daytona 2.0 exposes Firecracker/gVisor-backed sandboxes tailored to AI agent workloads through CLI tooling and `Apache-2.0` Python/TypeScript/Go client SDKs.

---

## Architectural Trade-offs & Limitations

* **Closed-source server & frozen legacy repo:** Archived `daytonaio/daytona` receives no security patches, and local-first macOS/Linux self-hosting parity is no longer supported upstream.
* **Sudden license/governance pivot:** Illustrates supply-chain risk when a core local runtime depends on a VC-backed vendor server that can close source overnight.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides permissive `Apache-2.0` client SDKs targeting fast managed remote microVMs for users with existing Daytona accounts.

### How Sharbh Outperforms or Uses It
* **Optional remote SDK `Interop` only:** Sharbh supports Daytona solely as an opt-in remote `SandboxProvider` target for users bringing Daytona accounts—never embedding or relying on the archived legacy server.
* **Local-first OSS guarantees:** Sharbh keeps local isolation on maintained `MIT OR Apache-2.0` / open primitives (`landlock`, `seccompiler`, `Firecracker`, `apple/containerization`), immune to closed-source SaaS pivots.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unpatched archived server code (`daytonaio/daytona`).
* Relying on a closed-source proprietary SaaS server for baseline local sandboxing.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
