# WASM / WASI Component Model (0.2 & 0.3)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [WebAssembly/WASI](https://github.com/WebAssembly/WASI)
* **Access & License:** `wasmtime` **Apache-2.0 WITH LLVM-exception**
* **Language / Stack:** `wasmtime 48.0.x` LTS + `srx-wit`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **WASM / WASI Component Model (0.2 & 0.3)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `WebAssembly/WASI` | SPDX `NOASSERTION` | release `v0.3.3` | stars `5,863` | pushed `2026-12-08` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Bytecode Alliance WebAssembly Component Model and WASI define a capability-based, polyglot plugin ABI using WebAssembly Interface Types (WIT):

* **WASI 0.2:** Established typed cross-language component boundaries (`wasi-cli`, `wasi-http`, explicit preopened filesystem handles, zero ambient host access).
* **WASI 0.3 (released June 11, 2026):** Adds native asynchronous primitives (`async func`, `stream<T>`, `future<T>`) directly to the Canonical ABI, removing WASI 0.2's awkward async composition bottlenecks for streaming I/O and agent tool pipelines.
* **Reference runtime (`wasmtime`):** Runs on a monthly major-version train (`45.x–51.x`; WASI 0.3 enabled by default in `46+`). Sharbh pins **`wasmtime 48.0.x` LTS** inside `srx-wasm` to obtain predictable security backports without chasing monthly breaking API churn.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Embedded inside the lazy, fast-exit **`srx-wasm`** binary (`Stateless/Fast` worker class) — never linked into `srxd` (`<50 MB` idle RSS).
* **Licensing & supply-chain posture:** `wasmtime` is **`Apache-2.0 WITH LLVM-exception`** (allowlisted by `cargo-deny`).
* **Cranelift JIT CVEs & monthly churn:** Monthly major releases (`47–51`) plus late-2026 Cranelift compiler CVEs demand disciplined LTS patch SLAs and explicit process isolation. Zero-day JIT bugs remain a residual risk between patch releases.
* **Compile time & guest ergonomics:** `wasmtime` adds notable compile time and binary footprint; guest toolchains for WASI 0.3 async are younger than VS Code's JS/TS extension host.
* **Verdict rationale:** Default local plugin runtime inside `srx-wasm` with `fuel` and linear-memory caps.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enforces true capability-based sandboxing by construction: plugins receive zero filesystem, network, env, or socket capabilities unless explicitly granted via `srx-wit` host imports.
* Allows third-party extensions written in Rust, Go, Python, or JS/TS to execute cross-platform on macOS and Linux without shipping Node or Python daemons.

### How Sharbh Outperforms or Uses It
* **Pinned `wasmtime 48.0.x` LTS inside `srx-wasm`:** Protects `srxd` and live PTYs from JIT crashes, compiler memory overhead, and monthly breaking churn (`47–51`). Supports WASI 0.2 baseline with WASI 0.3 async opt-in behind versioned `srx-wit` interfaces.
* **Bounded execution (`fuel` + linear-memory caps):** Every plugin invocation executes under deterministic `fuel` instruction budgets and hard linear-memory limits so runaway or malicious extensions terminate cleanly without starving host RAM.
* **Signed CAS FD execution:** Verifies plugin `.wasm` components against `sigstore` offline bundles pinning `(OIDC issuer, subject, repo)` and executes from immutable content-addressed storage file descriptors (eliminating mutable-path TOCTOU races).
* **Optional cluster burst alignment:** `async-distributable` `srx-wit` components can later burst onto external `wasmCloud` clusters (gated on the patched `wasmtime` CVE floor) without rewriting plugin business logic.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unprivileged-core plugin weakening:** Sharbh's Immutable Trusted Kernel (sandbox enforcement, `Cedar` policy, holdout airlock, VCS invariants, egress proxy, 5 SQLite circuit breakers) can never be monkey-patched by plugins (unlike JS editor extension hosts).
* **No ambient Node/host privileges for extensions:** Eliminates the classic IDE extension model where any syntax theme or helper can read `~/.ssh` or phone home silently.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 16B, Section 17.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
