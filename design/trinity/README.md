# Trinity (`EtharaLabs/trinity`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source Repository:** Local checkout `/Users/sarvex/Knowledge/sharbh/trinity/` (`https://github.com/EtharaLabs/trinity`, commit `6566d50e7`, tag `v25.16.1`, `CITATION.cff` `25.16.0`)
* **Access & License:** **No root `LICENSE` file exists — all rights reserved.** `README.md:1154` states `Copyright (c) 2026 Green Rider Technology LLP (Ethara AI). All rights reserved.` **Legal boundary for Sharbh: clean-room conceptual and anti-pattern reference only — zero verbatim code, prompt, template, or schema copying.**
* **Language / Stack:** Python v1 (`tools/`, stdlib-only `>=3.15`, ~2,085 `.py` files, ~1.17M LOC per `OPTIMIZING.md`) + Python v2 packages (`packages/trinity-qc` zero-dep, `packages/trinity-v2` with `pydantic>=2.0`, `>=3.12`). Former Rust `crates/` workspace and 6 Wave 3/4 packages were deleted in `adr/0582-trinity-v1-v2-streamlining-and-shared-qc.md`.
* **Sharbh Verdict:** **Supersede** (clean-room verification, information-barrier, and circuit-breaker architecture reimplemented natively in deterministic Rust; zero code/prompt/schema copying due to all-rights-reserved status)

---

## Core Concepts & Technical Mechanisms

### Three-Instrument Split & Typed Information Barrier
* Separates three distinct roles (`ENGRAM.md`, `FORGE.md`, `CRUCIBLE.md`, `ARCHITECTURE.md`):
  * **ENGRAM** (`.memory/`): memory, direction, hardness contract, projection emitter.
  * **FORGE** (`.seed/`): author creating and proving task bundles.
  * **CRUCIBLE** (`.audit/`): independent auditor (also supports standalone staging mode via `STANDALONE.md` / `tools/standalone.py`).
* Shared contract paragraphs live once under `doctrine/` (391 files) and expand into instrument views via `tools/contract_source.py`.
* **Information barrier (`adr/0002-information-barrier.md`):** FORGE and CRUCIBLE share no direct channel. ENGRAM emits two reproducible projections: `FORGE_VIEW` (includes hardness contract/levers) and `CRUCIBLE_VIEW` (strips hardness contract and `.scrape/` research).
* In `trinity-v2` (`packages/trinity-v2/src/trinity_v2/contracts/views.py`), the barrier is enforced via frozen Pydantic models with `extra="forbid"` (`CrucibleView` physically omits `hardness_contract`) and OS sandboxes (`packages/trinity-v2/src/trinity_v2/adapters/sandbox.py`: Linux `bwrap` or macOS `sandbox-exec`, ephemeral `HOME`/`XDG`/`TMPDIR`, scrubbed env).

### Elephant-Goldfish Model (EGM) Cold-Review Loop
* `EGM.md` integrates Google's open-source `google/elephant-goldfish-model` across modes `brainstorm`, `draft`, `review`, `lite`, `bootstrap`, `drift`, and `setup`.
* Separates **Elephant** (primary session holding full context) from **Goldfish** (fresh context-free subagent receiving only the written artifact path and repo paths, zero conversation summary).
* Explicitly treats EGM as advisory: it catches spec holes and prose-code drift (`adr/0226`) before coding, never substituting for deterministic gates, signatures, or OS information barriers.

### Canonical Bundles, DSSE Signing & Zero-Trust Ingress
* **Closed-allowlist bundle hashing (`packages/trinity-v2/src/trinity_v2/contracts/bundle.py`):** Accepts only allowlisted paths, rejects symlinks and stray files, hashes canonical `relpath\0len\0lf_bytes\0` (SHA-256), and derives deterministic UUIDv5 IDs. v1 uses `trinity.jcs-lf.v1` (RFC 8785 JCS + LF).
* **Zero-trust ingress (`adr/0087-zero-trust-ingress.md`, `SECURITY.md`):** Env vars, CLI flags, files, and git identities are untrusted claims that may only tighten rules, never loosen them or grant roles. Strict JSON parsing rejects duplicate keys, `NaN`/non-finite numbers, oversized payloads, and escaping symlinks.
* **DSSE + SSHSIG (`tools/attest/dsse.py`, `tools/attest/backend_ssh.py`):** Retains exact decoded transmitted bytes (never re-serializing parsed JSON to prevent parser differentials), invokes pinned `/usr/bin/ssh-keygen -Y` with `shell=False` and scrubbed env, derives required role from the statement's own `predicateType`, and keeps the single-use replay store outside the target workspace.
* **Sealed feedback ledger (`adr/0495`, `tools/feedback_seal.py`):** Seals operator feedback in age v1 X25519 containers to keyring recipients without needing private keys at capture time.

### Routed Multi-Architecture Remote Compute
* Trinity routes heavy workload classes (`docker`, `harbor`, `smoldata`, `dev`) across `ssh`, `ec2`, `gce`, `azure`, `k8s`, and `harbor` targets (`ADR 0158`, `ADR 0519`, `ADR 0562`, `ADR 0617`).
* Shared `compute.yaml` loads only from committed Git `HEAD`. Personal `@targets` live in owner-only user config with tighten-only precedence.
* An isolated connection opener holds `SSH_AUTH_SOCK` before launch. Cloud VMs enforce dated prices, worst-case spend caps, and fixed TTL expiry, and logs stream directly to disk.

### Pre-Runtime Static Checks, Rule Promotion & Circuit Breakers
* **`trinity-qc` (`packages/trinity-qc/src/trinity_qc/static/runner.py`):** Runs 9 Docker-free static checks (`coupling`, `compat`, `rubric`, `canary`, `truth`, `factory`, `harbor_purity`, `inline_python`, `smuggling`) before bounded `--network=none` container runtime verification.
* **Planted-positive / clean-twin fixtures & defect-to-rule promotion (`SECURITY.md`, `packages/trinity-v2/src/trinity_v2/engine/rule_promoter.py`):** Every gate check pairs a planted defect (must fail) with its nearest honest twin (must pass). Recurring audit rejections (default 3) promote into new static check scaffolds with paired fixtures.
* **Five SQLite circuit breakers (`packages/trinity-v2/src/trinity_v2/engine/breakers.py`):** Persisted in `WAL` + `synchronous=FULL` + `flock`: (1) per-attempt cap, (2) per-task USD cap (`$12`), (3) campaign USD cap + rolling cost-per-clean-task (`<$15`), (4) 3 consecutive systemic faults (`AUTH_EXPIRED`, `PERMISSION_PROMPT`, `DOCKER_DOWN`, excluding `RATE_LIMITED`), (5) rolling clean rate `<0.65` over last 6 completed tasks.
* **Prose-code stricter-side rule (`adr/0226`) & `DEFERRED.md` honesty register:** Any doc-code divergence is a defect where the stricter rule governs; `DEFERRED.md` tracks every prose rule lacking live code enforcement and may only shrink when enforcement code lands.

### Closed Dispositions & Difficulty Anchoring
* Uses closed vocabulary `SHIP`, `HOLD`, `BLOCK` (with qualified substates such as `HOLD:PILOT_REQUIRED`).
* "Difficulty is measured, never claimed": calibration anchors calibrate evaluation bands, and local signals may only lower dispositions.

---

## Architectural Trade-offs & Limitations

1. **Large prose-to-enforcement gap (`DEFERRED.md:628-636`):** Of 785 `tests/bite/` refusal scenarios, 497 run in CI, 2 partially, and **286 remain unverified**. Many harvested refusal conditions still rely on coding agents following prose rather than executable checks.
2. **v1 structural loops & performance cost (`OPTIMIZING.md`, `adr/0527`, `adr/0582`):** `tools/` grew to ~1.17M LOC requiring Python `>=3.15` with **533 modules in one strongly connected cycle**. Default v1 `verify` takes 10–14 hours and `~$125`/task. Hot-path state stored across up to 13 git submodules caused contention and sync races.
3. **Premature abstractions & unvalidated v2 (`adr/0582`):** `adr/0527`'s v1 freeze saw 248 commits bypass it via exception ADRs. Six Wave 3/4 packages (`trinity-attestd`, `trinity-client`, `trinity-gateway`, `trinity-mcp`, `trinity-state`, `trinity-watch`), an unwired Rust `crates/` workspace, and 2,175 lines of Phase 2 code were deleted for decaying with zero callers. The 10-task Phase 0 empirical validation report remains pending.
4. **First-pass quality & pass-rate conflation (`OPTIMIZING.md`, `SALVAGE.md`):** Across 1,870 reviewed Weeks 1–3 tasks, 75.3% had high-severity reward-corrupting defects and 74.9% bypassed FORGE. `SALVAGE.md` notes pass-rate-only gating (`<=3/8` solves) conflates broken tasks with genuine difficulty because failure causes are not attributed.
5. **Hand-rolled stdlib crypto (`tools/feedback_seal.py:3-4`):** Zero-dependency policy forced pure-Python X25519/HKDF/ChaCha20-Poly1305 with explicit warning that Python integer math is not constant-time.
6. **External anchor & ceremony overhead:** No external runner has yet emitted signed `trinity.execution/v2` receipts; the 6-tier governance rank system (`aghori > avadhuta > tantric > akira > ronin > nanashi`) and manual SHA-256 copy-paste gates add heavy operator ceremony; tip-only freshness blocks offline work.
7. **All-rights-reserved license:** No code, prompt, template, or verbatim schema may be copied into Sharbh.

---

## How Sharbh Surpasses or Uses This

### What Makes Trinity Effective Today
* Enforces a structural author-vs-auditor information barrier (`ForgeView`/`CrucibleView` frozen schemas + OS sandboxes) rather than relying on prompt rules alone.
* Pairs Google's open-source EGM cold-review loop with closed-allowlist canonical bundle hashing, byte-exact DSSE verification, `DEFERRED.md` honesty register, shrink-only ratchets, defect-to-rule promotion with paired planted-positive/clean-twin fixtures, and 5 SQLite circuit breakers.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Compiled Rust control flow instead of prose-as-program:** Replaces 1.17M LOC of Python `>=3.15` orchestration (10–14 hours / `~$125` per task in v1) with deterministic Rust `srx-kernel` Wave DAGs and sub-200 ms Tier 0 checks.
* **Typed `#[serde(deny_unknown_fields)]` barrier + constant-time Rust crypto:** Enforces `AuthorView` vs `AuditorView` at compile time and inside `srx-oracle` mount namespaces, using audited `ed25519-dalek`, `age`, `sha2`, and `sigstore` crates rather than hand-rolled non-constant-time Python math.
* **SQLite WAL state instead of git-submodule databases:** Stores hot-path run state, leases, and the 5 append-only circuit breakers in `srx-kernel.db` / `srx-audit.db`, exporting only finished artifacts to Git.
* **Pure-Rust routed remote compute:** Clean-room reimplements routed multi-arch compute (`srx compute` / `srx-remote`, [compute.md](../../features/compute.md)) with zero Python, native OS-keyring auth, and zero `kube` crate tax unless K8s burst runs.
* **Failure-attributed eval scoring:** Attributes oracle, spec, and sandbox defects separately inside `VerificationEnvelope` rather than conflating broken checks with task difficulty.
* **No multi-tier rank hierarchy on developer hot paths:** Keeps Sharbh usable offline by a solo engineer without 6-tier rank hierarchies or tip-only freshness lockouts.

### Structural Weaknesses Sharbh Refuses to Inherit
* All-rights-reserved licensing blocking open reuse.
* 533-module Python dependency cycle, 286 unverified `tests/bite/` refusal scenarios, and multi-submodule hot-path contention.
* Premature unwired Wave 3/4 daemons built before single-host empirical validation (deleted in `adr/0582`).
* Zero-dependency policy producing non-constant-time hand-rolled crypto, and 6-tier rank hierarchies and manual SHA-256 copy-paste gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 7, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
