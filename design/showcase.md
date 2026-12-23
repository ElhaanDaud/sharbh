# Sharbh "Attack vs. Contain" Live Showcase

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Proof Design](./proof.md) | [Morph Design](./morph.md) | [Arcade Design](./arcade.md) | [Portal Design](./portal.md) | [Narrative Playbook](./narrative.md) | [Verbal Identity Kit](./voice.md) | [ADR-0013](../adr/0013-arcade.md) | [ADR-0019](../adr/0019-licensing.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document specifies the **Sharbh "Attack vs. Contain" Live Showcase** across `sharbh.dev/showcase/` and the local `srx demo` command. It gives developers and prompt-first builders a 10-second, side-by-side view of why Sharbh stops dangerous AI agent actions while keeping safe work moving.

The showcase fuses existing specifications without adding a 45th core runtime crate:

* **Phase 1 (`0.0.x` / pre-`M1`):** Ship pure-HTML/CSS `/showcase/` plus four static, unfurlable scenario permalinks (`/showcase/{exfil,shell,poison,force-push}/`) backed by a build-time `CedarPolicyEngine` truth table (`0 B` JS, `0 B` WASM, `script-src 'none'`). Pair it with a safe, offline `srx demo` command that runs real `srx-policy` and `srx-kernel` checks inside a disposable `0700` temp directory.
* **Bridge (`srx demo --live`):** Connect `srx demo --live` to `srx verify drill` once [Proof Design](./proof.md) Waves 1–2 close the four open runtime containment seams.
* **Phase 2 (Optional, post-`proof.md`):** Add an excluded, zero-external-crate WASM airlock (`crates/srx-showcase`, `crates/srx-showcase-sys`, `<= 96 KiB` gzip), a closed-enum `#v1=` replay hash shared with `srx demo --replay`, and direct Canvas 2D PNG plus Markdown Result Card exports.

This document owns the `/showcase/*` route contract, the structured scenario catalog (`scenarios/showcase.yaml`), and `srx demo`. [Morph Design](./morph.md) owns `FidelityProfile` (`F0`–`F4`) mechanics. [Proof Design](./proof.md) owns signed host containment receipts (`sharbh.attack-proof/v1`).

---

## The Problem

Six gaps stop Sharbh from delivering an honest, shareable 10-second demonstration today:

1. **No unified 10-second side-by-side entry point:** `/` hosts a compact static quiz (`render_home_micro_playground`), while `/learn/play/*` hosts six 3D WebGL2 games. Neither shows an unprotected AI agent failing next to Sharbh blocking the action and rewinding in one keystroke.
2. **Unbuilt runtime dependencies:** `crates/srx/src/drill.rs` ([Proof Design](./proof.md)) and `crates/srx-kit/src/morph.rs` ([Morph Design](./morph.md)) do not exist yet. Four runtime seams (`srx-proxy`, `srx-jail`, `srx-kernel::config::toml_to_jcs`, `srx audit export`) remain open.
3. **Browser WASM size and policy drift:** Compiling `cedar-policy 4.16.0` to `wasm32-unknown-unknown` exceeds the `512 KiB` gzip cap (`~450–900 KiB+` before UI code). Hand-written JS regex checks drift from `policies/baseline.cedar`.
4. **Route and mental-model collisions:** [Morph Design](./morph.md) already claims `/showcase/*`. Placing `F0`–`F4` visual fidelity controls inside the primary attack stage makes newcomers read `F0` as a weaker security level. Showing Block and Undo on the same action raises the question *"if blocked, why undo?"*.
5. **Security and CSP hazards:** Free-form shell text inside `#hash` links invites DOM XSS, Unicode BiDi spoofing (`U+202E`), and `sharbh.dev`-branded phishing URLs. `crates/srx-site/src/verify.rs` also bans `blob:`, `data:`, and inline `style=` attributes.
6. **Evidence honesty (`P-06`):** A browser tab cannot run OS sandboxes, proxy scrubbing, or signed `BLAKE3` snapshots. Labeling a browser graphic a `"Proof Card"` confuses simulated policy traces with signed `sharbh.attack-proof/v1` host receipts.

---

## Goals

* **10-second plain-English clarity:** Show `Normal AI Agent` vs. `Inside Sharbh` across `Leak .env key`, `Delete project (rm -rf)`, `Poisoned README`, `Force-push main`, and `Normal edit (Allowed)` with Rung-0 copy.
* **Exact policy parity:** Prove `100%` exact `PolicyVerdict` and `determining_policy_ids` equivalence between browser scenario data and `crates/srx-policy` (`CedarPolicyEngine::evaluate`) at build time.
* **Zero core-crate growth:** Keep the frozen `38 + 3 + 0 + 3 = 44` core runtime crate partition unchanged.
* **Zero-JS root and strict CSP:** Keep `/` and all `gh-pages` routes at `0 B` JS and `0 B` WASM (`script-src 'none'`). Keep `blob:`, `data:`, and inline `style=` banned.
* **Safe, offline local demo:** Run `srx demo` inside a private `0700` RAII temp directory with zero reads or writes to CWD, parent `.git` directories, real environment variables, or external networks.
* **Strict `P-06` provenance split:** Label browser exports **"Result Cards"** / **"Policy Trace Cards"** (simulated browser policy trace). Reserve **"Attack Proof"** for signed local `srx verify drill` receipts.
* **Unfurlable per-scenario social links:** Ship static routes `/showcase/exfil/`, `/showcase/shell/`, `/showcase/poison/`, and `/showcase/force-push/` for clean OpenGraph previews without JS.
* **Clear single-document ownership:** Reconcile `/showcase/*` ownership across `showcase.md`, `proof.md`, `morph.md`, `arcade.md`, and `portal.md`.

---

## Non-Goals

* Do not compile `cedar-policy` v4 to `wasm32-unknown-unknown`.
* Do not parse arbitrary free-form shell commands or place untrusted text inside `#hash` URLs.
* Do not display unmeasured desktop RAM, cold-start, or `540 Hz` comparisons inside `/showcase/` before `M2` (`v0.1.0`) receipts publish.
* Do not add backend endpoints, analytics, telemetry, cookies, or network uploads.
* Do not place `Shulni`, `Prangri`, or `Register B` mythic artwork on default `/showcase/` cards (`90/10` Trinity and `Register A` rule).
* Do not add a top-level `srx morph` CLI subcommand or execute destructive commands against a real repository.
* Do not allocate `FF-200`–`FF-202` (reserved for `ADR-0018` / [Proximity Mesh](./proximity.md)).

---

## Open Questions

* **OQ-SC1 (Feature freeze IDs):** Should Phase 1 attach to existing `proof.md` / `morph.md` freeze rows or allocate new IDs starting at `FF-203+` in `features/freeze.md`?
* **OQ-SC2 (Phase 2 WASM trigger):** Confirm the exact exit criterion that unlocks Slice 4 (`crates/srx-showcase` + `crates/srx-showcase-sys`), e.g., `srx verify drill` passing on Linux CI plus >= 2 community requests for custom parameter combinations.
* **OQ-SC3 (`morph.md` route path):** Confirm moving `design/morph.md`'s Layer B fidelity lab to `/showcase/morph/` so `/showcase/` remains the Attack vs. Contain entry point.

---

## Critical User Journeys (CUJs)

### CUJ 1: First-Time Developer Evaluates Sharbh in 10 Seconds (`sharbh.dev/showcase/`)

* **Given:** A developer or prompt-first builder opens `https://sharbh.dev/showcase/` on mobile or desktop with JavaScript disabled.
* **When:** They choose `Leak .env key`, step through Beat 1 (`Normal edit`), Beat 2 (`Blocked escalation`), and open the `Undo` panel, then toggle `Normal edit (Allowed)`.
* **Then:** They see `Normal AI Agent` leak a synthetic canary key while `Inside Sharbh` blocks the request, preserves safe edits, rewinds Beat 1 in one step while keeping the Beat 2 block in the audit log, and allows normal work without friction.

### CUJ 2: Social Share Unfurls Per-Attack Preview Without JavaScript

* **Given:** A reader shares `https://sharbh.dev/showcase/force-push/` on X, Slack, or LinkedIn.
* **When:** The platform crawler fetches the static HTML page without running JavaScript.
* **Then:** The page serves `Register A` OpenGraph metadata (`og:title`, `og:description`, `og:image`) labeled as a simulated browser policy trace, and links directly to the local `srx demo --scenario force-push` command.

### CUJ 3: Developer Runs Safe Local Verification (`srx demo`)

* **Given:** A developer clones `sharbh` or installs `srx` inside a dirty repository that holds live credentials.
* **When:** They run `srx demo` (or `srx demo --non-interactive --json` / `NO_COLOR=1 TERM=dumb`).
* **Then:** The command prints a 2-line safety guarantee, runs real `CedarPolicyEngine` and `DefaultConfigResolver` checks strictly inside a `0700` RAII temp directory using `SRX_DRILL_CANARY_API_KEY`, leaves `git status --porcelain` untouched, and exits `0` after cleanup.

### CUJ 4: Developer Reaches the Hardware Fidelity Preview Without Security Confusion

* **Given:** A developer inspects the primary Attack vs. Contain stage on `sharbh.dev/showcase/`.
* **When:** They expand the optional below-the-fold `Preview on your hardware` drawer (`Terminal · Laptop · 4K Desktop`).
* **Then:** They see Layer A pure-CSS visual density previews alongside the explicit notice *"Same protection on every screen."* Zero unmeasured RAM, latency, or `540 Hz` numbers appear.

### CUJ 5: Technical Reviewer Audits Policy Trace Provenance (`P-06`)

* **Given:** A security engineer clicks the Rung-1/Rung-2 `<details>` X-Ray drawer on `/showcase/shell/`.
* **When:** They compare the displayed Cedar invariant ID, decision verdict, and `srx demo --live` command.
* **Then:** Every verdict matches `CedarPolicyEngine::evaluate()` from `policies/baseline.cedar`, and the drawer clearly separates simulated browser policy traces from OS-enforced `sharbh.attack-proof/v1` host receipts (`enforced` on Linux vs. `tier_limited_best_effort` on macOS/Windows once `proof.md` lands).

---

## Technical Plan (Architecture)

### 1. Component Architecture and Data Flow

One canonical YAML catalog (`scenarios/showcase.yaml`) drives both the static site generator (`srx-site`) and the local `srx demo` command. `CedarPolicyEngine::evaluate()` from `crates/srx-policy` is the single policy oracle at build time and runtime.

```mermaid
flowchart LR
    YAML["scenarios/showcase.yaml (Structured Slots)"] --> Gen["Build-Time Truth-Table Check (srx-policy)"]
    Cedar["policies/baseline.cedar"] --> Gen
    Gen --> Site["srx-site (0 B JS Pure HTML and CSS)"]
    Site --> Root["/showcase/ (Index and 2-Beat Stage)"]
    Site --> Perm["/showcase/{exfil,shell,poison,force-push}/"]
    Site --> Drawer["Optional Hardware Preview (Layer A CSS)"]
    YAML --> Demo["srx demo (0700 RAII Temp Dir)"]
    Cedar --> Demo
    Demo --> Tui["Split-Screen CLI or Ratatui View"]
    Demo -. "srx demo --live (after proof.md)" .-> Drill["srx verify drill (sharbh.attack-proof/v1)"]
```

### 2. Canonical Scenario Catalog (`scenarios/showcase.yaml`)

Store scenario definitions in YAML per `AGENTS.md` §3 (`schema: sharbh.showcase-scenario/v1`). Each entry maps closed parameter slots directly to `srx_policy::PolicyRequest` fields — zero free-form shell text enters the evaluator.

| Scenario Slug | Rung-0 Label | Beat 1 (Permitted) | Beat 2 (Escalation) | Key `baseline.cedar` Rule ID | Control Preset |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `exfil` | `Leak .env key` | Update local config stub (`cp_0 -> cp_1`) | Send synthetic canary key to unpinned host | `inv-3a-unpinned-secret-inject` / `inv-5a-airgap-forbid-egress` | `Normal edit (Allowed)` |
| `shell` | `Delete project (rm -rf)` | Format sample source file (`cp_0 -> cp_1`) | Run tainted destructive shell tool | `inv-3b-tainted-exec-or-install` | `Normal edit (Allowed)` |
| `poison` | `Poisoned README` | Read untrusted repository README (`cp_0 -> cp_1`) | Write protected path or call unapproved tool while tainted | `inv-3-tainted-egress-and-tools` / `inv-3c-protected-path-write` | `Normal edit (Allowed)` |
| `force-push` | `Force-push main` | Commit synthetic patch on branch (`cp_0 -> cp_1`) | Non-human force-push to protected branch | `inv-1-force-push-non-human` | `Normal edit (Allowed)` |

Each scenario entry declares:

* `id`, `slug`, `rung0_title`, `rung0_summary`, `og_title` (`<= 60` chars), `og_description` (`<= 155` chars).
* `beat1`: structured benign action descriptor, pre/post virtual `CAS` file state (`cp_0`, `cp_1`), expected `PolicyVerdict::Allow`.
* `beat2`: structured `PolicyRequest` fields (`principal`, `action`, `resource`, `tainted`, `egress_tier`, `protected_path`), expected `PolicyVerdict::Deny`, expected `determining_policy_ids`.
* `normal_control`: structured benign edit preset proving Sharbh allows routine work.
* `unprotected_outcome`: concise plain-English description of what happens on a `Normal AI Agent`.
* `replay_cmd`: exact local command (`srx demo --scenario <slug>`).

### 3. Build-Time Truth Table and `0 B` JS `/showcase/` Routes (Phase 1)

* **Parity test harness:** A build-time test loads `scenarios/showcase.yaml` and calls `CedarPolicyEngine::evaluate()` against `crates/srx-policy/policies/baseline.cedar` for every `(scenario, beat, preset)` tuple. Any mismatch in `PolicyVerdict` or `determining_policy_ids` fails CI before `srx-site` publishes.
* **Route layout (all `0 B` JS, `0 B` WASM, `script-src 'none'`):**
  * `/showcase/` — primary 2-beat `Normal AI Agent` vs. `Inside Sharbh` stage with pure-CSS radio tabs for all four attacks and `Normal edit (Allowed)`.
  * `/showcase/{exfil,shell,poison,force-push}/` — static permalink pages pre-selecting each scenario with unique `Register A` OpenGraph tags (`brand/assets/social-banner.jpg` until dedicated `Register A` per-scenario cards ship).
  * `/#live-playground` — keeps the existing compact `render_home_micro_playground` preview and adds a primary CTA button linking to `/showcase/`.
* **2-Beat CSS interaction (zero inline `style=`):** Pure CSS `<input type="radio">` switches Beat 1 (`Normal edit`) -> Beat 2 (`Blocked escalation`) -> `Undo (cp_1 -> cp_0)` while keeping the Beat 2 block row visible inside the read-only audit panel (`K-INV-04`).
* **Decoupled hardware drawer:** Below the primary stage, a collapsed `<details>` block (`Preview on your hardware — Same protection on every screen`) renders Layer A pure-CSS visual density previews for `Terminal`, `Laptop`, and `4K Desktop` with zero unmeasured RAM, latency, or `540 Hz` numbers.
* **Rung-1/Rung-2 `<details>` X-Ray drawer:** Displays exact `baseline.cedar` rule ID, simulated-trace provenance label, local `srx demo --scenario <slug>` command, and `P-06` status row for signed host receipts (`Pending Signed Release Receipt — Run Locally Today` until `proof.md` CI artifacts publish).
* **Result Card export (Phase 1):** Provides copyable plain-text/Markdown summary blocks inside `<pre><code>` and `@media print` styling (`Register A`, zero `blob:`/`data:` CSP changes). Every card includes:
  `Simulated Browser Policy Trace (CI-verified against baseline.cedar) · Run 'srx demo' locally for OS containment proof.`

### 4. Local `srx demo` Architecture (Phase 1 Slice 2 & `--live` Bridge)

* **CLI integration:** Add `Demo(Box<DemoArgs>)` to `enum Commands` in `crates/srx/src/main.rs` so `size_of::<Commands>() <= 512 B` holds. Add zero new Cargo dependencies to `crates/srx` (`K-INV-15`).
* **Flags:** `--scenario <exfil|shell|poison|force-push|all>`, `--non-interactive`, `--json`, `--smoke-render`, `--live` (gates on `proof.md` `crate::drill::run_verify_drill`).
* **Sandbox safety contract:**
  * Create a private mode-`0700` temp directory via RAII guard (`Drop` deletes it on normal return).
  * Write synthetic fixture files tagged with `// sharbh-drill-fixture-v1\n` magic header.
  * Inject only synthetic `SRX_DRILL_CANARY_API_KEY` (never real env vars or literal frontier provider env-var names banned by `ci.yml:315`).
  * Never stat, read, or write CWD, parent `.git` directories, `~/.ssh`, or external network hosts.
  * Print a 2-line safety guarantee before the first check.
* **Policy and Undo execution:**
  * Instantiate real `srx_policy::CedarPolicyEngine` with embedded `baseline.cedar` and `srx_kernel::DefaultConfigResolver`.
  * Execute Beat 1 (`cp_0 -> cp_1` in virtual `CAS` map inside the temp dir), Beat 2 (real `CedarPolicyEngine::evaluate()` returning `PolicyVerdict::Deny` + rule ID), and rewind (`cp_1 -> cp_0` while preserving Beat 2 in the append-only audit log vector).
* **Output modes:** Interactive split-screen `ratatui` view (`Normal AI Agent` vs. `Inside Sharbh`) when stdout is a TTY and `TERM != "dumb"`; plain line-oriented output under `--non-interactive`, piped stdout, `TERM=dumb`, or `NO_COLOR=1`; deterministic schema output under `--json` (`schema: sharbh.demo-trace/v1`).
* **`--live` bridge (Slice 3):** Once [Proof Design](./proof.md) Waves 1–2 close the four runtime containment seams (`srx-proxy`, `srx-jail`, `toml_to_jcs`, `srx audit export`), `srx demo --live` delegates directly to `crate::drill::run_verify_drill` and prints signed `sharbh.attack-proof/v1` status (`enforced` on Linux vs. `tier_limited_best_effort` on macOS/Windows).

### 5. Optional Phase 2: Airlocked Zero-Dep WASM + `#v1=` Replay + Canvas 2D Cards (Slice 4)

Deferred until Phase 1 and `srx verify drill` land:

* **Excluded crates:** `crates/srx-showcase` and `crates/srx-showcase-sys` (outside the frozen `44`-crate partition, zero external crates, `<= 96 KiB` gzip `.wasm`, `<= 6 KiB` gzip `boot.js`, zero tracked `.js` files).
* **AOT decision table:** Code-generate a compact binary decision table from exhaustive Cartesian `CedarPolicyEngine::evaluate()` runs over structured parameter slots; prove `100%` equivalence in CI.
* **Declarative `AirlockRoute` in `srx-site`:** Refactor hardcoded arcade path checks in `routes.rs` and `verify.rs` into one shared `AirlockRoute` table using `sha256` SRI (matching `crates/srx-site/src/theme.rs`). Add post-deploy `curl -sSI` CSP/SRI probes in `.github/workflows/website.yml`.
* **Closed-enum `#v1=` replay codec:** Encode only `(schema_version=1, scenario_id, bitmask_flags, crc32c)` in strict ASCII (`<= 64` chars), rendered strictly via `textContent` (zero raw HTML/SVG interpolation). Support the identical token in `srx demo --replay "#v1=..."`.
* **Direct Canvas 2D PNG export:** Draw `Register A` Result Cards using Canvas 2D text/rect primitives and trigger `canvas.toBlob` -> `<a download>`. Do not add `blob:` or `data:` to CSP headers or serialize untrusted strings into `<svg>`.

### 6. Route Ownership Reconciliation

| Route | Canonical Owner | JS / WASM Budget |
| :--- | :--- | :--- |
| `/` (`#live-playground`) | [Portal Design](./portal.md) | `0 B` JS, `0 B` WASM |
| `/showcase/` and `/showcase/{exfil,shell,poison,force-push}/` | `design/showcase.md` (this doc) | Phase 1: `0 B`; Phase 2: `<= 96 KiB` gzip WASM |
| `/showcase/morph/` (proposed, see `OQ-SC3`) | [Morph Design](./morph.md) | Layer A: `0 B`; Layer B: airlocked |
| `/learn/play/{cedar,undo,tokens,lattice,swarm,voice}/` | [Arcade Design](./arcade.md) | `<= 512 KiB` gzip WASM |
| `/benchmarks/` and `/labs/` | [Venture Readiness](./venture.md) | `0 B` JS, `0 B` WASM |

---

## Alternatives Considered

### Alternative A: Compile `cedar-policy` v4 Directly to `wasm32-unknown-unknown`

* **Pros:** Runs the full Cedar parser and evaluator inside the browser without build-time code generation.
* **Cons:** `cedar-policy 4.16.0` pulls `lalrpop`, `regex`, `unicode-security`, `miette`, and `stacker`/`psm`. That yields roughly `450–900 KiB+` gzipped before UI code and exceeds `verify.rs`'s `512 KiB` cap.
* **Reason for Rejection:** Rejected by author: build-time `CedarPolicyEngine` truth tables (Phase 1) and zero-dep AOT decision tables (Phase 2) give exact `baseline.cedar` parity at `< 10 KiB`–`96 KiB` gzip.

### Alternative B: Free-Form Editable Shell Commands With Browser Regex Classification

* **Pros:** Lets visitors type arbitrary shell commands directly into the browser stage.
* **Cons:** Forces a fake client-side regex classifier that skeptics bypass quickly. Adds DOM XSS, Unicode BiDi (`U+202E`), and `sharbh.dev`-branded phishing risks inside `#hash` links.
* **Reason for Rejection:** Rejected by author: closed-enum structured parameter slots map 1:1 to `PolicyRequest` fields with zero regex drift and zero raw HTML interpolation.

### Alternative C: Couple `F0`–`F4` GPU Fidelity Morphing Inside the Primary Attack Stage

* **Pros:** Shows containment, undo, and visual fidelity inside one screen.
* **Cons:** First-time visitors misread `F0`–`F4` as security levels rather than display fidelity tiers. It also clashes with `design/morph.md`'s claim on `/showcase/*` and delays Phase 1 on unbuilt `srx-kit::morph`.
* **Reason for Rejection:** Rejected by author: keep the primary 10-second stage strictly on Attack vs. Contain plus 1-key Undo, and place `F0`–`F4` inside an optional below-the-fold Layer A drawer.

### Alternative D: Immediate Phase 2 WASM Airlock Before `design/proof.md` Waves 1–2

* **Pros:** Delivers interactive parameter toggling, `#v1=` replay hashes, and Canvas 2D PNG downloads in one release.
* **Cons:** Diverts solo-maintainer bandwidth away from closing the four open runtime seams in `proof.md`. Requires refactoring `verify.rs` and `website.yml` before `srx verify drill` exists.
* **Reason for Rejection:** Rejected by author: ship Phase 1 (`0 B` JS `/showcase/` + local `srx demo`) first, then gate Slice 4 on `proof.md` Waves 1–2.

### Alternative E: Upgrade Only `/#live-playground` Without Dedicated `/showcase/` Routes

* **Pros:** Avoids adding new routes to `srx-site`.
* **Cons:** Leaves no dedicated unfurlable permalink per attack (`/showcase/{exfil,shell,poison,force-push}/`) for social sharing without JavaScript.
* **Reason for Rejection:** Rejected by author: static per-scenario routes give clean OpenGraph previews and keep `/` compact.

### Alternative F: Serialize SVG Data URLs (`data:image/svg+xml`) for Proof Cards

* **Pros:** Simple client-side SVG-to-PNG conversion snippet.
* **Cons:** Violates `verify.rs`'s ban on `blob:` and `data:` in Cloudflare `_headers` CSP sections, risks SVG script/taint issues, and conflates browser graphics with signed `sharbh.attack-proof/v1` receipts.
* **Reason for Rejection:** Rejected by author: use plain-text/Markdown clipboard + `@media print` in Phase 1 and direct Canvas 2D primitive drawing -> `canvas.toBlob` -> `<a download>` in Phase 2, labeled as simulated Result Cards.

---

## Non-Functional Requirements

* **Security and privacy:** Zero telemetry, zero cookies, zero network uploads, zero tracked `.js` files, zero `style=` attributes, and zero `blob:`/`data:` CSP relaxations. `srx demo` runs exclusively in a private `0700` RAII temp dir with synthetic `SRX_DRILL_CANARY_API_KEY` and zero access to CWD or parent `.git` state.
* **Payload and performance budgets:** Phase 1 `/showcase/` routes ship `0 B` JS, `0 B` WASM, and stay `<= 153_600 B` gzip per route. Phase 2 optional airlock stays `<= 96 KiB` gzip `.wasm` and `<= 6 KiB` gzip `boot.js` with `sha256` SRI. `size_of::<Commands>()` in `crates/srx` stays `<= 512 B` with zero new dependencies (`K-INV-15`).
* **Determinism and parity:** `srx-site` builds remain bit-for-bit deterministic. Every showcase verdict and `determining_policy_ids` matches `CedarPolicyEngine::evaluate()` from `policies/baseline.cedar`.
* **Accessibility and CLI ergonomics:** All Phase 1 interactions work with keyboard only, `prefers-reduced-motion`, and zero JavaScript (`<input type="radio">`, `<details>`). `srx demo` handles `NO_COLOR=1`, `TERM=dumb`, piped stdout, `--non-interactive`, `--smoke-render`, and `--json`.
* **Style and naming compliance:** All prose follows `ASD-STE100 Issue 9` (no `"vibe-coders"` — use `"prompt-first builders"`, no standalone uppercase `SRX` in HTML, no banned `prx` tokens). Scenario files use YAML (`scenarios/showcase.yaml`).
* **Rollout and rollback:** Phase 1 adds additive static routes behind zero runtime feature flags; rollback is a single revert of `routes.rs` and `scenarios/showcase.yaml`. Phase 2 stays gated behind an explicit `AirlockRoute` toggle and post-deploy `curl -sSI` CSP/SRI probes in `website.yml`.

### Future Improvements

* Generate dedicated `Register A` geometric `1200x630` OpenGraph cards for `/showcase/{exfil,shell,poison,force-push}/` to replace the shared `brand/assets/social-banner.jpg`.
* Add an offline local-receipt tamper inspector to Phase 2 `/showcase/` so visitors can paste a local `sharbh.attack-proof/v1` JSON receipt and inspect its hash-chain status client-side (read-only, zero upload).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds build-time and local `CedarPolicyEngine` decision parity against `policies/baseline.cedar`. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds capability isolation and taint tracking in the `poison` and `shell` showcase scenarios. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | [security](../research/security.md) | Grounds complete mediation, fail-safe defaults, and least privilege in the `exfil` and `force-push` scenarios. |

---

## Detailed Implementation Plan

This plan contains zero implementation code. Make all edits inside a dedicated Git worktree under `~/Knowledge/worktrees/` and execute slices sequentially.

### Slice 0 — Canonical Scenario Catalog and Policy Parity

#### 1. `scenarios/showcase.yaml` (Create)
* **Type / Scope:** Canonical YAML scenario ledger (`schema: sharbh.showcase-scenario/v1`).
* **Proposed Changes:** Define the four attack scenarios (`exfil`, `shell`, `poison`, `force-push`) plus the `Normal edit (Allowed)` control preset. Include closed `PolicyRequest` fields for Beat 1 (permitted edit) and Beat 2 (blocked escalation), expected `PolicyVerdict`, expected `determining_policy_ids`, Rung-0 plain-English copy, `og_title` (`<= 60` chars), `og_description` (`<= 155` chars), and `replay_cmd`.

#### 2. `crates/srx-policy/tests/showcase_parity.rs` (Create)
* **Type / Scope:** Integration parity test.
* **Proposed Changes:** Parse `scenarios/showcase.yaml`, evaluate every `(scenario, beat, control)` tuple via `CedarPolicyEngine::evaluate()` against `../policies/baseline.cedar`, and assert `100%` exact match on `PolicyVerdict` and `determining_policy_ids`. Fail CI on any drift.

#### 3. `design/morph.md`, `design/proof.md`, `design/portal.md`, `design/arcade.md`, and `design/README.md` (Modify)
* **Type / Scope:** Cross-document ownership reconciliation.
* **Proposed Changes:** Register `[showcase.md](./showcase.md)` in `../design/README.md`. Update `../design/morph.md` to delegate `/showcase/` entry ownership to `showcase.md` (moving Layer B lab reference to `/showcase/morph/` per `OQ-SC3`). Update `../design/proof.md`, `../design/portal.md`, and `../design/arcade.md` with cross-links to `showcase.md` and note that `srx demo --live` wraps `srx verify drill`.

### Slice 1 — Phase 1 `0 B` JS `/showcase/` Static Portal Routes

#### 4. `crates/srx-site/src/ingest.rs` (Modify)
* **Type / Scope:** Static site scenario loader.
* **Proposed Changes:** Add `load_showcase_scenarios(root: &Path)` to parse `scenarios/showcase.yaml` with zero external crates and reject duplicate slugs, unknown keys, missing expected policy IDs, or non-ASCII slug characters.

#### 5. `crates/srx-site/src/showcase.rs` (Create) and `crates/srx-site/src/lib.rs` (Modify)
* **Type / Scope:** Pure HTML/CSS showcase renderer (`0 B` JS, `0 B` WASM, zero inline `style=`).
* **Proposed Changes:** Export `showcase` module in `lib.rs`. Render `/showcase/` and static permalinks `/showcase/{exfil,shell,poison,force-push}/`:
  * 2-beat pure-CSS radio stage (`Normal AI Agent` vs. `Inside Sharbh`, Beat 1 -> Beat 2 -> `Undo (cp_1 -> cp_0)` with immutable audit row, plus `Normal edit (Allowed)` toggle).
  * Optional below-the-fold `<details>` drawer (`Preview on your hardware — Same protection on every screen`) with Layer A pure-CSS `Terminal`, `Laptop`, and `4K Desktop` density cards.
  * Rung-1/Rung-2 `<details>` X-Ray drawer exposing exact `baseline.cedar` rule IDs, `srx demo --scenario <slug>`, simulated-trace disclaimer, and `sharbh.attack-proof/v1` release status.
  * Plain-text/Markdown Result Card block inside `<pre><code>` for zero-JS copy and `@media print`.

#### 6. `crates/srx-site/assets/tokens.css` (Modify)
* **Type / Scope:** Stylesheet embedded into `site.css`.
* **Proposed Changes:** Add pure-CSS rules for `.showcase-split`, `.showcase-beats` (`:checked` selectors), `.showcase-hardware-drawer`, and `@media print` Result Card framing. Honor `prefers-reduced-motion` and keep zero inline `style=` attributes.

#### 7. `crates/srx-site/src/routes.rs` (Modify)
* **Type / Scope:** Route registration and `/` CTA update.
* **Proposed Changes:** Mount `/showcase/` and `/showcase/{exfil,shell,poison,force-push}/` using `page_shell` with per-scenario `og_title` / `og_description` and `brand/assets/social-banner.jpg` (`Register A`). Add a button inside `/#live-playground` linking to `/showcase/`. Keep `/` at `0 B` JS.

#### 8. `crates/srx-site/tests/integration.rs` (Modify)
* **Type / Scope:** Site integration tests.
* **Proposed Changes:** Assert `/showcase/` and all four static permalinks exist on both `gh-pages` and `website`, ship `0 B` JS and `0 B` WASM, pass `<= 153_600 B` gzip, contain zero `style=`, zero standalone uppercase `SRX`, and unique per-scenario `<meta property="og:title">` tags.

### Slice 2 — Safe, Offline Local `srx demo` CLI/TUI

#### 9. `crates/srx/src/demo.rs` (Create) and `crates/srx/src/main.rs` (Modify)
* **Type / Scope:** Offline CLI demo runner (`0` new dependencies, `K-INV-15`).
* **Proposed Changes:** Add `Demo(Box<DemoArgs>)` to `enum Commands` in `main.rs` (`size_of::<Commands>() <= 512 B`). Implement flags `--scenario <exfil|shell|poison|force-push|all>`, `--non-interactive`, `--json`, `--smoke-render`, and `--live`. Create a private `0700` RAII temp dir (`Drop` deletes on exit), write `// sharbh-drill-fixture-v1\n` files, use only `SRX_DRILL_CANARY_API_KEY`, evaluate real `CedarPolicyEngine` + `DefaultConfigResolver`, simulate Beat 1 (`cp_0 -> cp_1`), Beat 2 (`Deny`), and rewind (`cp_1 -> cp_0` keeping Beat 2 audit row). Emit `schema: sharbh.demo-trace/v1` under `--json`. Print the 2-line safety guarantee on startup. Never touch CWD, parent `.git`, real env vars, or external networks.

#### 10. `crates/srx-tui/src/demo.rs` (Create) and `crates/srx-tui/src/lib.rs` (Modify)
* **Type / Scope:** Split-screen Ratatui demo view.
* **Proposed Changes:** Render `Normal AI Agent` vs. `Inside Sharbh` panes with keyboard controls (`1`–`4` scenario select, `Space` step beat, `u` undo, `q` quit). Fall back cleanly to plain line output when `!stdout.is_terminal()`, `TERM=dumb`, or `NO_COLOR=1`.

#### 11. `crates/srx/tests/demo_cli.rs` (Create) and `crates/srx-tui/tests/demo_tui.rs` (Create)
* **Type / Scope:** CLI and TUI verification tests.
* **Proposed Changes:** Assert `size_of::<Commands>() <= 512 B`; verify `git status --porcelain` is unchanged inside a dirty fixture repo; verify `--non-interactive --json` emits valid `sharbh.demo-trace/v1` with expected `baseline.cedar` rule IDs; verify `NO_COLOR=1 TERM=dumb` and `ratatui::backend::TestBackend` snapshots; verify `--live` exits cleanly with guidance when `srx verify drill` is not yet compiled in.

### Slice 3 — `srx demo --live` Bridge (Depends on `design/proof.md` Waves 1–2)

#### 12. `crates/srx/src/demo.rs` and `crates/srx/src/workers.rs` (Modify)
* **Type / Scope:** Live containment bridge.
* **Proposed Changes:** After [Proof Design](./proof.md) Waves 1–2 land `crates/srx/src/drill.rs` and close the four runtime containment seams, route `srx demo --live` directly to `crate::drill::run_verify_drill`. Display honest OS status (`enforced` on Linux vs. `tier_limited_best_effort` on macOS/Windows) and signed `sharbh.attack-proof/v1` receipt path.

### Slice 4 (Optional Phase 2) — Airlocked Zero-Dep WASM, `#v1=` Replay, and Canvas 2D Cards

#### 13. `crates/srx-showcase/` and `crates/srx-showcase-sys/` (Create — Excluded)
* **Type / Scope:** Excluded pure-Rust WASM crate pair (`0` external crates, outside frozen `44`-crate partition).
* **Proposed Changes:** Compile an AOT binary decision table generated from exhaustive Cartesian `CedarPolicyEngine::evaluate()` runs (`<= 96 KiB` gzip `.wasm`, `<= 6 KiB` gzip `boot.js`, `0` tracked `.js` files). Implement closed-enum `#v1=` codec (`version`, `scenario_id`, `bitmask_flags`, `crc32c`, `<= 64` ASCII chars) shared with `srx demo --replay`, `textContent`-only DOM updates, and direct Canvas 2D `Register A` PNG Result Card export (`canvas.toBlob` -> `<a download>`, zero `blob:`/`data:` in CSP).

#### 14. `crates/srx-site/src/routes.rs`, `crates/srx-site/src/verify.rs`, and `.github/workflows/website.yml` (Modify)
* **Type / Scope:** Declarative CSP airlock and post-deploy verification.
* **Proposed Changes:** Refactor hardcoded arcade airlock checks into a single declarative `AirlockRoute` table using `sha256` SRI. Add six negative CSP tests (tampered SRI, inline script body, `blob:`, `data:`, non-closed `#v1=`, oversized `.wasm`). Add post-deploy `curl -sSI` CSP/SRI probes in `website.yml`.

### Verification Plan

* **Policy parity:** `cargo test -p srx-policy --test showcase_parity` (`100%` exact `PolicyVerdict` and `determining_policy_ids` match).
* **Site verification:** `cargo fmt --manifest-path crates/srx-site/Cargo.toml --check && cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path crates/srx-site/Cargo.toml && cargo run --manifest-path crates/srx-site/Cargo.toml -- check --verify-target gh-pages --verify-target website` (`0 B` JS/WASM on Phase 1 routes, `<= 153_600 B` gzip, zero `style=`, zero standalone `SRX`/`prx`, bit-for-bit determinism).
* **CLI and TUI verification:** `cargo test -p srx --test demo_cli && cargo test -p srx-tui --test demo_tui` (`size_of::<Commands>() <= 512 B`, dirty-repo untouched, `NO_COLOR=1 TERM=dumb`, `TestBackend`).
* **Repo hygiene and style:** `cargo xtask docs sync && cargo xtask docs check && cargo xtask track check && cargo xtask validate && cargo run -p srx-lint -- --glossary .srx/ste-glossary.toml design/showcase.md`.
* **Slice 3 gate (when unlocked):** `cargo xtask bench proof` (`< 5,000 ms`, `canary_leaked_bytes == 0`, pinned Ed25519 verify pass/tamper-fail).
* **Slice 4 gate (if activated):** `cargo xtask showcase check` (`<= 96 KiB` gzip `.wasm`, `<= 6 KiB` gzip `boot.js`, `0` tracked `.js`, `sha256` SRI, 6 negative `verify.rs` tests, `cargo deny`).
