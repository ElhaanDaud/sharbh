# Mycelium (`EtharaLabs/mycelium`)

* **Category:** Track 6 — Security, Vulnerability & Code-Review Agentic Harnesses
* **Source Repository:** Local checkout `/Users/sarvex/Knowledge/sharbh/mycelium/` (`org-302118749@github.com:EtharaLabs/mycelium.git`, `main`, commit `f2194a4`, tag `v3.0.0`)
* **Access & License:** **No root `LICENSE` file exists — license conflict / all rights reserved.** `Cargo.toml:8` and `CITATION.cff:7` declare `Apache-2.0`, `packages/*/pyproject.toml` omit `license`, and `README.md:242` asserts `Copyright (c) 2026 Green Rider Technology LLP (Ethara AI). All rights reserved.` **Legal boundary for Sharbh: clean-room conceptual inspiration only — zero verbatim code, prompt, template, or schema copying.**
* **Language / Stack:** Dual-toolchain Rust Edition `2024` (`crates/mycelium-core` + `crates/mycelium-cli`, 0 external crates, `unsafe_code = "forbid"`, 28,544 LOC) + Python `>=3.11` (`tools/` 151 files, 47,678 LOC, 0 runtime deps; 10 workspace packages under `packages/`); vendored offline schemas (`cyclonedx-1.6`, `openvex-0.2.0`, `oscal-assessment-results-1.1.2`, `oscal-poam-1.1.2`, `sarif-2.1.0`).
* **Sharbh Verdict:** **Supersede** (clean-room assurance, custody, and memory-lattice design reimplemented natively in pure Rust with audited crates; zero code copying due to license conflict)

---

## Core Concepts & Technical Mechanisms

### Epistemic Subordination (`Bucket D` vs `Bucket N`) & Evidence Tiers
* `doctrine/bucket-subordination.md` separates **Bucket D** (deterministic byte, AST, crypto, ledger, and replay-oracle checks) from **Bucket N** (probabilistic LLM reasoning run under CaMeL isolation — capability-separated control/data execution preventing untrusted data from steering control flow — with zero filesystem, shell, or network access).
* Bucket N may raise candidate `HOLD` findings or propose replay checks, but cannot clear Bucket D failures, discharge obligations, or emit `SHIP`.
* `tools/kernel/findings.py` orders verification evidence into a typed lattice:
  * `STAGE3_VERIFIED_EXPLOIT` (rank 0, blocking-eligible)
  * `DETERMINISTIC_PROOF` (rank 1, blocking-eligible)
  * `UNVERIFIED_CANDIDATE` (rank 2, capped at `HOLD`)
  * `COVERAGE_GAP` (rank 3, capped at `HOLD`)
  * `SCOPED_EXECUTED_CLEAN` (rank 4)
  * `EXPERIMENTAL_PROTOTYPE` (rank 5, quarantined inside `AssayResult.experimental_telemetry`, barred from mutating verdicts, ledgers, or compliance outputs).
* Disposition lattice: `BLOCK (0) < HOLD (1) < SHIP_ELIGIBLE (2) < SHIP (3)`.

### Fail-Closed Coverage Ledger & Two-Halves Liveness
* `doctrine/fail-closed.md` and `adr/0002-coverage-closed-obligation-ledger-c1-c8.md` require inventory-derived obligation records (`C1`–`C8`: code exec, auth/logic, secrets/PII, memory safety, supply chain, IaC/net, crypto/PQC CBOM, AI/agentic `OWASP ASI01–ASI10`). Unsupported languages, unreadable files, missing sensors, or stale advisory snapshots record explicit `gap` or `blocking` findings rather than silent clean passes.
* `doctrine/two-halves-liveness.md` requires every deterministic sensor to pass a runtime self-test before judging a target: (1) a clean control must exit clean, and (2) a planted positive must emit its exact finding code. Inert detectors emit `STANDALONE_INSTRUMENT_INERT` (`BLOCK`).
* `doctrine/airgap-sovereign.md` passes explicit UTC evaluation instants (`eval_utc`) into verifiers rather than reading ambient wall-clock state.

### Memory Authority Non-Amplification Lattice
* `crates/mycelium-core/src/memory_firewall.rs` pairs a monotonic `TrustRank` lattice (`Unknown=0`, `External=1`, `TrustedTool=2`, `UserHistory=3`, `UserConfirmed=4`, `System=5`) with `ActionRisk` (`Read`, `Nav`, `Effect`, `Purchase`, `Credential`).
* Effective rank equals `min(source_ranks)` across inputs, preventing untrusted data from acquiring elevated privileges inside agent memory or RAG flows.
* Raising rank requires a domain-separated HMAC-SHA384 `DeclassificationReceipt` (`mycelium.memory-declass/v1\x00`) with length-prefixed fields binding `(principal, target_tool, content_sha384, action_risk, scope)`.

### Custody, Anti-Rollback Trust Root & Byzantine Safety Veto
* **Descriptor-pinned custody (`tools/kernel/hashing.py`):** `open_regular_nofollow()` uses `os.O_RDONLY | os.O_NOFOLLOW` plus `fstat(fd)` `S_ISREG` verification and records `(rel_path, dev, ino, size, mtime_ns, sha384_hex)` with 64 KiB streaming reads (`mycelium.tree/v2`).
* **Anti-rollback `TrustRoot` (`tools/attest/trustroot.py`):** Enforces monotonic trust-root versions, revocation lists, explicit `eval_utc` validity checks, Unicode-normalized Separation of Duties (`TRUSTROOT_SOD_VIOLATION`), and M-of-N quorums.
* **Execution receipts (`tools/attest/receipt_v3.py`):** DSSE/PQ-hybrid envelopes (`mycelium.receipt/v3`) bind `(receipt_kind, engine_id, target_tree_sha384, toolchain_lock_sha384, covered_surfaces, covered_files, isolation_tier, eval_utc, exit_status)`. Only `microvm`, `firecracker_microvm`, `rootless-oci`, and `oci_rootless` qualify as sandboxed tiers.
* **Byzantine review council (`tools/mesh/byzantine_swarm.py`):** Requires `>= 3f + 1` unique authenticated validators, `>= 2f + 1` approvals, proposal-digest/round binding, and zero unilateral `CRITICAL_SAFETY_VETO` votes.

### Graph Contraction, Plugin Isolation & Framed Worker IPC
* **B-Hypergraph min-cut (`crates/mycelium-core/src/hypergraph.rs`, `tools/dataflow/hypergraph_bridge.py`):** Pure-Rust Dinic max-flow / s-t min-cut over directed conjunctive B-hyperedges across 8 layers (`L1_ENTRYPOINT`..`L8_CROWN_JEWEL`), capping `L2_AST_DATAFLOW` nodes at `2_000` and contracting linear hops.
* **Structural antibodies (`tools/immune/antibody.py`):** Alpha-renames Python AST identifiers to `V0..Vn`, retaining only allowlisted sink tokens so shareable patterns leak no proprietary source.
* **Opt-in Plugin SPI & Import Firewall (`packages/mycelium-types/src/mycelium_types/plugin.py`, `tools/checks/import_firewall.py`):** Separates read-only `scan_root` from writable `scratch_dir`, sanitizes output filenames, and blocks core imports of `research.prototypes` or plugin namespaces via AST checks.
* **Framed worker (`crates/mycelium-cli/src/main.rs`, `tools/kernel/native_bridge.py`):** Long-lived NDJSON worker (`mycelium.worker/v1`) eliminating per-call spawn overhead (stdin capped at `1 MiB` in Rust vs `16 MiB` Python response cap).

---

## Architectural Trade-offs & Limitations

1. **Unresolved license conflict:** Missing root `LICENSE` combined with `Apache-2.0` (`Cargo.toml`/`CITATION.cff`) vs `All rights reserved.` (`README.md:242`) blocks any code reuse or vendoring.
2. **Incomplete `v3.0.0` deduplication & dual-language drift:** `docs/designs/v30-architecture-and-frontier-reset.md` calls for dropping duplicated Rust Python-AST/SAST/invariant modules, yet `python_ast.rs` (2,563 LOC), `python_ir.rs` (2,835), `dataflow.rs` (3,884), `code_sast.rs` (1,090), and `invariants.rs` (2,204) still compile (~12.6k LOC of duplicate parser/prover maintenance).
3. **Zero-dependency policy trade-off:** Reimplementing SHA-256/SHA-384/HMAC (`crypto.rs`, 922 LOC), JSON (`json.rs`, 614 LOC), and language ASTs from scratch removes supply-chain deps at the cost of lacking audited, independently reviewed standard libraries.
4. **Documentation drift:** `SECURITY.md` still references `1.1.x` and `mycelium.tree/v1`; `ARCHITECTURE.md:7` cites Python `3.15` while `pyproject.toml` targets `>=3.11`; `ADR-0007` references deleted `mycelial_plane.py` and `mesh.rs`; `DESIGN.md` reflects pre-`v2`/`v3` defects.
5. **External/deferred runtime gaps (`DEFERRED.md`, `research/EVIDENCE.md`):** Host-level KVM Firecracker daemon execution, polyglot SAST/Kani/CBMC/Lean 4/KMS/TEE integrations, oversized Git pack-delta reconstruction (`MAX_DELTA_RECONSTRUCTIONS = 5,000`), and native `endpoint`/`mobile`/`5g` parsers are external or deferred (fail-closed `HOLD`). Of 162 cataloged papers, the repo reports `Implemented: 6`, `Partial: 92`, `Gap: 64`. Ten frontier prototypes were moved to `research/prototypes/`.
6. **Coarse heuristic guards & asymmetric IPC limits:** `tools/rogue_ai/redlines.py` uses lowercase substring matching (bypassable by obfuscation); `tools/workbench/layout.py` uses regex egress checks rather than OS network isolation; worker IPC caps are asymmetric (`1 MiB` stdin vs `16 MiB` stdout).

---

## How Sharbh Surpasses or Uses This

### What Makes Mycelium Effective Today
* Enforces strict epistemic separation between deterministic proof (`Bucket D`) and probabilistic LLM analysis (`Bucket N`) via an ordered `EvidenceTier` lattice where unverified or prototype results cannot emit `SHIP`.
* Formulates `TrustRank × ActionRisk` memory authority non-amplification (`min(source_ranks)` with signed scoped declassification receipts), `O_RDONLY | O_NOFOLLOW` descriptor-pinned custody, anti-rollback `TrustRoot` with explicit `eval_utc` and SoD quorum, `3f+1` Byzantine review quorum with unilateral safety veto, and `two-halves` liveness self-tests.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Single-owner pure-Rust stack using audited crates:** Sharbh implements `EvidenceTier`, `TrustRank × ActionRisk`, descriptor-pinned custody, `TrustRoot`, and `two-halves` liveness natively inside `ade-sf-worker`, `ade-index-worker`, and `ade-daemon` using audited Rust crates (`sha2`, `hmac`, `serde_json`, `tree-sitter`, `cedar-policy`, `sigstore`) — zero dual-language drift and zero unverified hand-rolled crypto.
* **OS-enforced isolation instead of regex/substring checks:** Replaces Python substring red-line matching and regex egress guards with Linux Landlock/seccomp/netns, microVMs, Z3-verified `Cedar` policies, and a host credential-injecting egress proxy.
* **Permissive, unambiguous `MIT OR Apache-2.0` licensing:** Clean-room reimplementation avoids Mycelium's missing root `LICENSE` and conflicting `All rights reserved.` notice.
* **Integrated developer workflow:** Embeds verification lanes directly into the live coding/edit/merge loop (`Tier 0 <200 ms`, `Tier 1 sec`, `Tier 2 min+`) instead of a standalone offline VAPT batch CLI.

### Structural Weaknesses Sharbh Refuses to Inherit
* Missing root `LICENSE` and conflicting `Apache-2.0` vs `All rights reserved.` copyright notices.
* Dual-language Python/Rust duplication (~12.6k LOC of duplicated AST/SAST/prover modules remaining on disk in `v3.0.0`).
* Zero-dependency policy forcing custom unreviewed SHA/HMAC/JSON/parser implementations.
* Domain-specific VAPT/ICS/5G/banking compliance frameworks (`KALI-01..14`, `OSCAL`/`POA&M`, project-specific lore identifiers) and substring/regex security guards.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 6, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
