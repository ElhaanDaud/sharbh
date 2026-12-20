# Sharbh Unified Web Platform Design (`sharbh.dev` and `app.sharbh.dev`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Proposed (Drafted via EGM; ready for /egm-review)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Master Architecture](./architecture.md) | [GUI & Web Renderer](./renderer.md) | [Release Roadmap](./roadmap.md) | [Design Index](./INDEX.md) | [Surfaces Spec](../specs/surfaces.md) | [Collab & Relay Spec](../specs/collab.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

Sharbh is a local-first, pure-Rust Agentic Development Environment (`ADE`). An `ADE` combines a code editor, terminal multiplexer, OS sandbox, and policy-bound agent runtime in one workspace. This document defines the formal design for the **Sharbh Unified Web Platform** across two isolated browser origins under one brand, written `100%` in Rust with **zero authored JavaScript** and full continuous automation:

1. **Public Static Portal & Learning Hub (`sharbh.dev` — `100%` Pure Rust, Zero Authored JS):** Built by a standalone pure-Rust repository tooling workspace (`crates/srx-site`, `MIT`, Edition `2024`) with two members: the native static site generator (`srx-site`, importing zero-dependency `srx-docgen` and `srx-track` as path libraries) and a single-threaded `wasm32-unknown-unknown` client (`srx-site-wasm`) powering interactive search on `/tools/` and domain learning games on `/learn/play/*`. It ships with zero Node/npm, zero hand-written `.js` files (using only the machine-generated `wasm-bindgen` loader shim required by browsers to instantiate WebAssembly), zero trackers, zero cookies, zero external CDNs, and `100%` static HTML/CSS fallback.
2. **Origin-Isolated Live Web Workspace (`app.sharbh.dev` — `v0.3.0`):** A separate, header-hardened origin (`COOP`, `COEP`, strict `CSP`, zero `ServiceWorker`, zero browser-storage secrets per `INV-SURF-06`) that hosts the `<= 2.0 MiB` gzip `wasm32` `srx-web` client ([renderer.md](./renderer.md)), live kernel-backed interactive labs, and opaque `/r/<slug>` peer review links. Users pair to their own local or self-hosted `srxd` over inner-E2EE `WebTransport`/`WSS` through a blind `srx-relay` bridge.

### Phased Rollout Summary

| Phase | Milestone | Origin Scope | Deliverable |
| :--- | :--- | :--- | :--- |
| **Phase 0** | Pre-Build Hygiene (`v0.0.1`) | Repository canonical files | Fix remaining stale line in `features/matrix.md:12` (`FF-001–FF-120` -> `FF-001–FF-131`), add `/dist/` to `.gitignore`, add `"dist"` to `srx-docgen` `SKIP_DIRS`, and add `Lucide` (`ISC`) attribution to `NOTICE`. |
| **Phase 1** | Pure-Rust Portal, Persona Tracks, Micro-Games & Automation (`v0.0.1`) | `sarvex.github.io/sharbh` -> `sharbh.dev` | `crates/srx-site` + single-threaded `crates/srx-site/wasm` (`<= 250 KB` gzip), `scripts/site.sh`, `.github/workflows/pages.yml`, `watch.yml`/`docs.yml` automation, curated overview/architecture/roadmap/brand pages, `449`-tool Verdict Explorer, matrix, `63`-paper index, curated `/learn/{intern,developer,architect,manager}/` tracks, four `/learn/play/*` Rust `wasm32` micro-games (`cedar`, `tokens`, `lattice`, `undo`) with static `<details>` fallbacks, and static dark/light flagship SVGs. |
| **Phase 2** | Signed Release Hub, Exhaustive Persona Handbooks & Full Corpus (`v0.1.0–v0.2.0`) | `sharbh.dev` | Automated `scripts/package.sh` `releases/v<VERSION>.json` manifest activating multi-OS `SHA256SUMS` + `SSHSIG` downloads (linked to GitHub Releases), post-Checkpoint `0C` exhaustive persona handbooks (`learn/{intern,developer,architect,manager}.md`), full-corpus HTML pages (`/tools/<slug>/`, `/specs/<slug>/`, `/adr/<slug>/`, `/features/<slug>/`, `/llms.txt`, `/llms-full.txt`), and shared `v0.2.0` `srx-kit` Sugiyama SVGs. |
| **Phase 3** | Live Web Workspace & Kernel Labs (`v0.3.0`) | `app.sharbh.dev` + self-hosted `srx web serve` | Header-hardened `srx-web` (`<= 2.0 MiB` gzip `leptos` + Canvas2D + direct `web-sys` WebGPU), zero-RP `PairingTicket` (`srx pair <code>` + QR) + Worker P-256 PoP, inner-E2EE `WebTransport`/`WSS` via blind `srx-relay`, opaque `/r/<slug>` links, live kernel-backed interactive labs, and scrubbed `.srxcap` diagnostics. |

---

## The Problem

GitHub renders raw Markdown files, but it fails six concrete user, learning, and security needs for Sharbh:

1. **Unsearchable high-value research corpus:** Sharbh already ships `449` clean-room tool dossiers, a cross-ADE feature and token-budget matrix, `9` crate specs, `8` ADRs, and `63` arXiv papers at `v0.0.1`. Visitors on GitHub cannot run instant Rust-backed filtering across `449` tools by verdict, track, or license, or inspect dark/light brand tokens side by side.
2. **Missing role-based onboarding and interactive learning:** Interns, Developers, Architects, and Product Managers approach Sharbh with different mental models. Reading raw specifications without role-sequenced tracks or hands-on practice (such as testing Cedar policies, trimming prompt budgets, or recovering with CAS `/undo`) creates a steep learning wall.
3. **Pre-code opportunity cost and drift risk:** Zero of the `30` `v0.1.0` runtime crates exist yet. A bespoke `480`-page static site compiler, custom Mermaid layout engine, or Node/npm frontend would steal bandwidth from Checkpoint `0A`–`0C`, introduce JavaScript supply-chain risk, and drift out of sync as dossiers, specs, and features evolve unless every update triggers automated verification and rebuilds.
4. **Origin and header isolation conflict (`INV-SURF-06`):** Users want a hosted browser workspace to pair with `srxd` and work from any machine (`v0.3.0`). GitHub Pages cannot emit `COOP`, `COEP`, or `CSP frame-ancestors` headers, and `ServiceWorker` shims violate the `srx-web` ban in [specs/surfaces.md](../specs/surfaces.md). Hosting rendered Markdown pages and authenticated `srx-web` on one origin also exposes workspace sessions to XSS.
5. **Browser transport and auth mismatch:** Web browsers cannot open raw UDP `iroh` QUIC or raw TCP/443 blind-TLS SNI sockets directly. Standard OAuth cookies and Web Storage violate `INV-SURF-06`, while WebAuthn Passkeys lock permanently to one `rpId` and require a stateful Relying Party backend.
6. **Stale documentation risk without automated sync:** Manual website edits go stale immediately as `srx-track` polls upstream repositories (`watch.yml`), contributors add dossiers/ADRs, or `VERSION` advances. Every persona track, game scenario, explorer entry, and download card must derive from or validate against canonical repository truth automatically in CI.

---

## Goals

### Measurable Targets and Hard CI Gates

| Metric | Phase | Target | Hard CI / Runtime Gate |
| :--- | :---: | :--- | :--- |
| Runtime crate partition conservation | All | `30 + 4 + 2 + 8 = 44` untouched | Zero `45`th runtime crate; `crates/srx-site` stays standalone repo tooling |
| Pure-Rust zero-authored-JS rule | `v0.0.1+` | `100%` Rust, zero Node/npm, zero hand-written `.js` | CI asserts `0` tracked `.js` files in git; `cargo-deny` exits `0` on `srx-site` and `srx-site-wasm` |
| Dossier, ledger, and scenario freshness | `v0.0.1+` | `100%` parity across `srx-docgen`, `ledger.json`, tracks, and game `spec_ref`s | Build fails closed on any count, verdict, link, or `spec_ref` anchor drift |
| Explorer metadata JSON payload | `v0.0.1+` | `<= 65 KB` gzip | Hard CI cap `<= 150 KB` (`153,600 B`) gzip and `<= 600 KB` raw |
| Single-threaded `srx-site-wasm` bundle (`/tools/` & `/learn/play/*` only) | `v0.0.1+` | `<= 120 KB` gzip (`wasm-opt -Oz` + auto-generated glue) | Hard CI cap `<= 250 KB` gzip; `0 B` WASM on `/`, `/architecture/`, `/roadmap/`, `/brand/`; `100%` static HTML fallback |
| External CDN / tracker requests (`sharbh.dev`) | `v0.0.1+` | `0` external origins, `0` cookies, `0` Web Storage writes | CI static scan rejects external `http(s)://` assets (`shields.io`, fonts, scripts) |
| Base-path portability (`sharbh.dev`) | `v0.0.1+` | Identical output under `/sharbh` and `/` | `0` broken internal links, assets, SRI hashes, or `404.html` paths on both base-path builds |
| Deterministic build & automated deploy | `v0.0.1+` | Bit-for-bit reproducible output; auto-deploy on `main` | Sorted walks, zero wall-clock timestamps, `build-manifest.json`, atomic `pages.yml` deploy |
| `srx-web` bundle and failover (`app.sharbh.dev`) | `v0.3.0` | `<= 1.5 MiB` gzip, `<= 1.2 s` WSS failover | Hard cap `<= 2.0 MiB` gzip, `<= 1.5 s` failover (`VER-SURF-44`), `0` stored secrets (`INV-SURF-06`) |

### Functional Goals

* Deliver an honest, high-craft `v0.0.1` portal inspired by Zed, Cursor, Warp, `models.dev`, and OpenCode without fake install commands, premature "Sign In" buttons, or unbadged pre-code budgets.
* Deliver curated role-based onboarding (`/learn/{intern,developer,architect,manager}/`) at `v0.0.1`, expanding into exhaustive standalone persona handbooks (`learn/{intern,developer,architect,manager}.md`) after Checkpoint `0C`.
* Deliver four pure-Rust `wasm32` interactive learning micro-games (`/learn/play/{cedar,tokens,lattice,undo}/`) backed by `spec_ref`-verified scenario packs and full static `<details>/<summary>` no-WASM quiz fallbacks.
* Wire continuous automation across `docs.yml`, `watch.yml`, `pages.yml`, and `scripts/package.sh` so every repository change automatically validates and updates the live website.
* Enforce strict two-origin separation: static + single-threaded read-only WASM `sharbh.dev` vs. header-hardened authenticated `app.sharbh.dev` (`COOP`, `COEP`, `CSP`, zero `ServiceWorker`, `INV-SURF-06`), with `100%` self-hosted parity (`srx web serve`, `srx-relay serve`) and loopback `AirgapLocal`.

---

## Non-Goals

This design explicitly excludes:

* Authoring or committing any hand-written JavaScript (`.js`), TypeScript, or Node/npm dependencies anywhere in the repository.
* Multi-threaded WASM (`SharedArrayBuffer`), authenticated RPCs, or `srxd` connections on `sharbh.dev` (strictly isolated to `app.sharbh.dev` at `v0.3.0`).
* Full `480`-page HTML rendering of raw dossiers/specs, exhaustive standalone persona handbooks, or a custom pure-Rust Mermaid-Lite layout engine during `v0.0.1` pre-code hold (curated `/learn/<persona>/` reading tracks ship at `v0.0.1`; exhaustive handbooks and full-corpus pages land in Phase 2 after Checkpoint `0C`).
* Persisting learning game scores, learner profiles, or tokens in cookies, `localStorage`, `sessionStorage`, `IndexedDB`, or backend databases (ephemeral in-page memory only).
* Operating a stateful WebAuthn Passkey Relying Party service in `v0.3.0`.
* Multi-tenant cloud SaaS control planes, billing, OIDC brokers, or managed `Firecracker`/`nvx` cloud VM fleets inside the `44`-crate workspace.
* Adding a `45`th runtime crate to the frozen `30 + 4 + 2 + 8 = 44` roadmap partition.
* Hosting multi-OS release installers inside GitHub Pages artifacts (binaries stay on GitHub Releases).
* Third-party analytics, tracking cookies, newsletter SaaS embeds, or external font/badge CDNs.

---

## Open Questions

No open questions block Phase 1–3 drafting. Two post-`v0.3.0` workstreams are deferred to separate RFCs:

* **Deferred Question 1 (WebAuthn Passkey Relying Party Custody):** After `app.sharbh.dev` domain lock in `v0.3.0+`, should optional Passkey re-authentication use a minimal hosted RP service, WebAuthn `PRF` key derivation, or remain `PairingTicket`-only for zero server state?
* **Deferred Question 2 (Managed Cloud MicroVMs & Third Origin):** If Sharbh later offers optional managed cloud `Firecracker` workspaces behind GitHub/OIDC SSO, a separate Cloud Economics & Multi-Tenant Threat Model RFC must define prepaid abuse/cryptomining quotas, the stateless OIDC ticket broker, and a mandatory third registrable domain (`*.sharbh-preview.net`, separate eTLD+1 from `sharbh.dev`) for untrusted preview traffic.

---

## Critical User Journeys (CUJs)

### CUJ 1: First-Time Evaluator Explores Sharbh and Filters 449 Tools (`v0.0.1`)

* **Given:** A systems engineer visits `sarvex.github.io/sharbh` or `sharbh.dev` in dark or light mode, with WebAssembly either enabled or disabled.
* **When:** The visitor reads `/` (loading `0 B` WASM), opens `/tools/`, filters `449` tools by verdict (`Supersede`, `Foundation`, `Interop`, `Disqualified`), track, or free-text keyword, and inspects `/matrix/` and `/brand/`.
* **Then:**
  * The header displays a clear `v0.0.1 — Specs & Research` status pill and zero "Sign In", "Download", or `app.sharbh.dev` links.
  * Every pre-code budget chart and terminal preview displays an embedded `Target Budget — v0.1.0 Pre-Code` badge, and a plain-English 4-tier verdict legend sits above the explorer filter bar.
  * On `/tools/`, single-threaded pure-Rust `srx-site-wasm` (`<= 250 KB` gzip, SRI-verified) runs sub-millisecond search and facet filtering over `<65 KB` gzip `explorer.json` using safe DOM APIs (`createElement`/`textContent`, zero `innerHTML`); with WASM/scripting disabled, static pre-rendered `/tools/verdict/<tier>/` and `/tools/track/<id>/` HTML pages provide full filtering.
  * Each tool row links to its canonical GitHub `design/<slug>/README.md` dossier, and the browser makes zero external CDN, font, badge, or tracker requests.

### CUJ 2: Intern, Developer, Architect, or Product Manager Learns Sharbh via Persona Track and Rust Micro-Game (`v0.0.1` -> `v0.3.0`)

* **Given:** A learner visits `sharbh.dev/learn/` in dark or light mode.
* **When:** The learner selects a persona (`Intern`, `Developer`, `Architect`, or `Product Manager`), follows the ordered reading track, and launches a micro-game on `/learn/play/<game>/` (*Cedar Policy Gatekeeper*, *Token Budget Golf*, *Three-Axis Sandbox & Egress Lattice*, or *CAS `/undo` Time-Travel*).
* **Then:**
  * At `v0.0.1`, `/learn/<persona>/` sequences canonical Sharbh pages into a role-specific onboarding path with zero duplicated specs; after Checkpoint `0C` (`v0.1.0+`), exhaustive standalone handbooks (`learn/{intern,developer,architect,manager}.md`) unlock hands-on `srx` tutorials.
  * `/learn/play/<game>/` runs pure-Rust `srx-site-wasm` (`<= 250 KB` gzip shared bundle, zero `SharedArrayBuffer`, zero cookies/`localStorage`, zero `innerHTML`) over declarative `scenarios/*.json` packs, and degrades cleanly to a keyboard-accessible `<details>/<summary>` static quiz when WASM is unavailable.
  * At `v0.3.0`, learners can optionally launch live kernel-backed interactive labs on isolated `app.sharbh.dev`.

### CUJ 3: Repository Change Automatically Validates, Updates, and Redeploys `sharbh.dev` (`v0.0.1+`)

* **Given:** A contributor opens a PR updating a dossier, spec, ADR, persona doc, or game scenario, or `.github/workflows/watch.yml` detects upstream changes in tracked ADEs.
* **When:** `.github/workflows/docs.yml` (on PR), `watch.yml` (weekly), and `.github/workflows/pages.yml` (on merge to `main`) run.
* **Then:**
  * `docs.yml` runs `cargo fmt`, `clippy`, `test`, `cargo-deny` (`--config deny.toml`), `./scripts/docs.sh check`, `./scripts/track.sh check`, and `./scripts/site.sh check` (confirming `0` tracked `.js` files, `449+` dossier/ledger parity, valid persona track links, valid scenario `spec_ref` anchors, `<= 250 KB` gzip WASM, `<= 150 KB` gzip JSON, and `0` broken links across `--base-path /sharbh` and `--base-path /`).
  * `.githooks/pre-commit` skips `srx-site` to preserve fast local commits.
  * Merging to `main` triggers `pages.yml` (`cancel-in-progress: false`) to rebuild deterministically, emit `build-manifest.json`, deploy atomically, and verify HTTP `200` on key routes.

### CUJ 4: Operator Downloads Verified Release Binaries and Reads Full Corpus (`v0.1.0–v0.2.0`)

* **Given:** A tagged `v0.1.0+` release runs `scripts/package.sh`, publishing `releases/v<VERSION>.json`, `SHA256SUMS`, and `SHA256SUMS.sig` (`SSHSIG`) to GitHub Releases and updating `VERSION`.
* **When:** Merging to `main` triggers `pages.yml` to rebuild `srx-site`.
* **Then:**
  * `/downloads/` automatically transitions from pre-code status to OS-specific download cards (`macOS`, `Linux`, `Windows`, `iOS`, `Android`, `srx-relay`) with copyable `sha256sum` and `ssh-keygen -Y verify` commands linked to GitHub Releases (zero installers copied into GitHub Pages).
  * After Checkpoint `0C`, `srx-site --mode full` publishes exhaustive persona handbooks (`learn/*.md`) and collision-free full-corpus pages (`/tools/<slug>/`, `/specs/<slug>/`, `/adr/<slug>/`, `/features/<slug>/`, `/llms.txt`, and normative-only `/llms-full.txt`), and at `v0.2.0` renders Mermaid diagrams via `srx-kit`'s shared Sugiyama SVG engine.

### CUJ 5: Developer Pairs Local or Self-Hosted `srxd` via `app.sharbh.dev` (`v0.3.0`)

* **Given:** A developer runs `srxd` under `LanVpnMesh` or `InternetRelay` (with `srx-relay bridge` active) and opens `https://app.sharbh.dev` in a modern browser.
* **When:** The developer selects **Pair Your Machine (`srxd`)**, copies the one-time `srx pair <code>` ticket (for same-machine/SSH) or scans the QR code (for phone handoff), and confirms device pairing.
* **Then:**
  * `app.sharbh.dev` enforces `COOP: same-origin`, `COEP: require-corp`, strict `CSP`, and zero `ServiceWorker`, loading `srx-web` (`<= 2.0 MiB` gzip) with SRI hashes and visible commit/WASM SHA-256.
  * The Dedicated Worker generates a non-extractable WebCrypto P-256 PoP key and opens an inner-E2EE channel (Noise IK/XX or MLS) over `WebTransport` (`HTTP/3`) with `<= 1.5 s` `WSS` failover through blind `srx-relay` to `srxd`.
  * On tab close or logout, `srx-web` zeroes volatile memory and leaves zero tokens, keys, or secrets in Web Storage, `IndexedDB`, cookies, or URLs (`INV-SURF-06`). Under `AirgapLocal`, operators use loopback `srx web serve`.

### CUJ 6: Teammate Opens an Opaque Shared Review Link (`/r/<slug>`) (`v0.3.0`)

* **Given:** An operator shares `https://app.sharbh.dev/r/<slug>` (or self-hosted `srx web serve` `/r/<slug>`) where `<slug>` is an opaque non-secret identifier.
* **When:** A teammate opens the URL in a browser.
* **Then:**
  * The edge responds with `Cache-Control: no-store`, `Referrer-Policy: no-referrer`, and `X-Robots-Tag: noindex, nofollow`, with zero secrets in the URL path, query, or `#fragment`.
  * After out-of-band pairing confirmation, the teammate views diffs inside `srx-web`; if the host `srxd` is asleep or offline, `srx-web` displays a clear `"Host srxd is offline"` status card with retry controls and optional `K-INV-12`-scrubbed `.srxcap` diagnostic export (`SRX-WEB-E01..E05`).

---

## Technical Plan (Architecture)

> [!NOTE]
> Live repository checks against `main` (`e076ec2`, `11fd9ed`, `39dc6a6`) confirm that `features/ledger.json` (`449` sources, `6,588` items), root `deny.toml`, `.srx/ste-glossary.toml`, `rust-toolchain.toml`, `README.md`, `brand/ICONOGRAPHY.md`, `design/INDEX.md`, `design/roadmap.md`, and `specs/surfaces.md` are already reconciled. Phase 0 hygiene narrows to `features/matrix.md:12` (`FF-001–FF-120` -> `FF-001–FF-131`), `.gitignore` (`/dist/`), `srx-docgen` `SKIP_DIRS` (`"dist"`), and `NOTICE` (`Lucide` `ISC`).

### 1. Two-Origin System Topology and Continuous Change Automation

```mermaid
flowchart TD
    subgraph Repo["Repository Canonical Truth"]
        Docgen["crates/srx-docgen (Zero-Dep Scanner & Rules)"]
        Track["crates/srx-track (Zero-Dep Ledger & JSON)"]
        Brand["brand/ICONOGRAPHY.md + brand/assets/*"]
        Content["README, matrix, papers, learn/*.md, scenarios/*.json, VERSION"]
    end

    subgraph Auto["Automated CI & Update Pipeline"]
        Watch["watch.yml (Weekly Upstream Poll to PR)"]
        DocsCI["docs.yml (PR Check: fmt, clippy, deny, site.sh check)"]
        Site["crates/srx-site (SSG) + srx-site-wasm (Single-Thread wasm32)"]
        PagesCI["pages.yml (Auto Build + Atomic Deploy on push: main)"]
    end

    subgraph Origin1["Origin 1: sharbh.dev (100% Pure Rust, Zero Authored JS, Zero Trackers)"]
        Static["Static Pages (/, /architecture/, /brand/, /learn/persona/: 0 B WASM)"]
        WasmRoutes["Interactive Routes (/tools/, /learn/play/*: max 250 KB WASM + No-WASM Fallback)"]
    end

    subgraph Origin2["Origin 2: app.sharbh.dev (v0.3.0, COOP/COEP/CSP, INV-SURF-06)"]
        Edge["srx web serve / TLS HTTP3 Edge"]
        WebWasm["srx-web (max 2.0 MiB leptos + Canvas2D + web-sys WebGPU)"]
        Worker["Dedicated Worker (WebCrypto P-256 PoP + Inner E2EE)"]
    end

    subgraph HostPlane["User Execution Plane"]
        Relay["srx-relay (Blind Ciphertext Bridge)"]
        Srxd["User srxd (Local or Self-Hosted)"]
        Loopback["Loopback srx web serve (AirgapLocal Only)"]
    end

    Watch -->|"PR on upstream changes"| DocsCI
    Docgen --> Site
    Track --> Site
    Brand --> Site
    Content --> Site
    Site --> DocsCI
    DocsCI --> PagesCI
    PagesCI --> Static
    PagesCI --> WasmRoutes
    Static -.->|"Pair Machine CTA (v0.3.0+)"| Edge
    Edge --> WebWasm
    WebWasm --> Worker
    Worker -->|"Inner E2EE over WebTransport / WSS"| Relay
    Relay -->|"iroh QUIC / Blind-TLS 443"| Srxd
    Loopback -->|"127.0.0.1 UDS Bridge"| Srxd
```

### 2. Standalone Pure-Rust Tooling Workspace (`crates/srx-site`)

`crates/srx-site` joins `crates/srx-docgen`, `crates/srx-track`, and `crates/srx-flow` as a standalone repository tooling workspace outside the frozen `30 + 4 + 2 + 8 = 44` runtime crate partition:

* **Workspace layout:** Root `crates/srx-site/Cargo.toml` defines a two-member `[workspace]` (`resolver = "3"`, `edition = "2024"`, `rust-version = "1.92.0"`, `version = "0.0.1"`, `license = "MIT"`, lints: `unsafe_code = "forbid"`, `rust_2018_idioms = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `await_holding_lock = "deny"`, `undocumented_unsafe_blocks = "deny"`):
  1. **`srx-site` (native SSG binary & library):** Path-depends on zero-dep `srx-docgen = { path = "../srx-docgen" }` (`scan::{scan_repo, RepoFacts}`, `check::{slugify, check_public_jargon_text}`) and `srx-track = { path = "../srx-track" }` (`json::JsonValue`, `model::{Ledger, SourceEntry}`), plus `pulldown-cmark` (`MIT`) and `flate2` (`MIT OR Apache-2.0`, `default-features = false, features = ["rust_backend"]` via `miniz_oxide`).
  2. **`srx-site-wasm` (`crates/srx-site/wasm`, `cdylib` compiled to `wasm32-unknown-unknown`):** Single-threaded (`zero SharedArrayBuffer`, `zero COOP/COEP` required on GitHub Pages), path-depends on `srx-track` (`json::JsonValue`, zero `serde_derive`) plus allowlisted `wasm-bindgen` and `web-sys` (`MIT OR Apache-2.0`, minimal DOM features: `Window`, `Document`, `Element`, `HtmlInputElement`, `HtmlSelectElement`, `Event`, `Location`, `Response`, `RequestInit` — zero `innerHTML`, zero `Storage`, zero `ServiceWorker`, zero `std::time::{Instant, SystemTime}`). Built with `wasm-bindgen --target web` + `wasm-opt -Oz` (Binaryen `>= 119` flags) and SRI `integrity` hash injection.
* **Zero authored JS enforcement:** Browsers require a small machine-generated `wasm-bindgen` loader shim (`~4–8 KB` gzip) inside build output `dist/site/assets/` to instantiate WebAssembly. Zero hand-written `.js` files exist anywhere in git (`git ls-files '*.js'` must return empty, verified in `srx-site check` and `docs.yml`).
* **Supply-chain audit:** Root [deny.toml](../deny.toml) audits both `crates/srx-site` and `crates/srx-site/wasm` via `EmbarkStudios/cargo-deny-action@v2` in `.github/workflows/docs.yml`. Excludes `onig`, `zlib-rs`, `MPL-2.0`, and `EUPL-1.2`.

#### Module Layout and CLI Surface

| Component / Module | Responsibility |
| :--- | :--- |
| `crates/srx-site/src/cli.rs` | Parses `build`, `check`, and `serve` subcommands (`--repo`, `--out`, `--origin`, `--base-path`, `--verify-base-path`, `--mode slim\|full`, `--skip-wasm-build`, `--port`). |
| `crates/srx-site/src/ingest.rs` | Calls `srx_docgen::scan::scan_repo`, loads `features/ledger.json` via `srx_track::model::Ledger`, parses `research/papers.json` and `scenarios/*.json` via `srx_track::json::JsonValue`, and fails closed if `dossiers.total != ledger.sources.len()` or verdict counts diverge. |
| `crates/srx-site/src/markdown.rs` | Renders GFM via `pulldown-cmark` with fail-closed HTML allowlist sanitizer (`<picture>`, `<source>`, local `<img>`, `<details>`, `<summary>`, `<sub>`), GFM Alert transform (`[!NOTE]`, `[!IMPORTANT]`, `[!WARNING]`), external `shields.io` badge replacement, GitHub heading slug disambiguation (`-1`, `-2`), and sticky-first-column horizontal scroll table wrappers. |
| `crates/srx-site/src/theme.rs` | Parses Section 2 of `brand/ICONOGRAPHY.md` into `:root` and `@media (prefers-color-scheme: dark\|light)` CSS variables, validates WCAG AA contrast, bundles vendored `Lucide` (`ISC`) SVG paths, and copies `brand/assets/*`. |
| `crates/srx-site/src/learn.rs` | Generates `/learn/` hub, four curated `/learn/{intern,developer,architect,manager}/` reading tracks (ingesting `learn/*.md` handbooks in Phase 2), validates every scenario's `spec_ref` file + heading anchor against the live repository, and emits `/learn/play/<game>/` pages with static `<details>/<summary>` no-WASM quiz fallbacks plus SRI-pinned `srx-site-wasm` mount containers. |
| `crates/srx-site/src/routes.rs` | Owns `UrlResolver { origin, base_path }`, enforces unique trailing-slash routes (banning `/r/` on `sharbh.dev`), emits Phase 1 pages, `20` static no-WASM facet pages, `404.html`, `robots.txt`, `sitemap.xml`, Cloudflare `_headers`, and Phase 2 `--mode full` / `/llms.txt` / `/llms-full.txt` / `/rss.xml`. |
| `crates/srx-site/src/search.rs` | Emits `assets/explorer.json` (Schema v1 compact short-key metadata) and packages compiled `srx_site_wasm_bg.wasm` + auto-generated loader with SHA-384 SRI hashes. |
| `crates/srx-site/src/verify.rs` & `manifest.rs` | Audits `0` tracked `.js` files, `0` broken internal links/anchors, `0` stale `spec_ref` or persona track links, valid `404.html` rooted paths, `0` external CDN URLs, `0` XSS vectors, `0 B` WASM tags on static core pages, `explorer.json <= 150 KB` gzip / `<= 600 KB` raw, `srx-site-wasm` total `<= 250 KB` gzip, and `srx_docgen` public-jargon checks. Emits deterministic `build-manifest.json`. |
| `crates/srx-site/wasm/src/{lib,explorer,games}.rs` | Pure-Rust `wasm32` UI modules: `explorer.rs` parses `explorer.json` via `srx_track::json::JsonValue` and updates DOM via `createElement`/`textContent` with query-param state; `games.rs` runs deterministic state machines for `cedar`, `tokens`, `lattice`, and `undo` from build-embedded or fetched `scenarios/*.json` with ephemeral in-memory score state. |

```text
srx-site build --repo . --out dist/site --origin https://sarvex.github.io --base-path /sharbh [--mode slim|full]
srx-site check --repo . --verify-base-path /sharbh --verify-base-path /
srx-site serve --dir dist/site --port 4173
```

### 3. Canonical URL Taxonomy and Route-Scoped WASM Isolation

All routes use directory-prefixed trailing-slash paths (`<route>/index.html`) so GitHub Pages and Cloudflare Pages resolve identically and six repeated basenames (`security.md`, `orchestration.md`, `verification.md`, `surfaces.md`, `compute.md`, `sandbox.md`) never collide:

| Route | Phase | Client Runtime | Source Truth | Role |
| :--- | :---: | :---: | :--- | :--- |
| `/` | Phase 1 | `0 B` WASM / `0 B` JS | `VERSION`, `README.md`, `design/sharbh.md` | Honest `v0.0.1` product overview, `VERSION`-gated CTAs, `Target Budget` SVGs. |
| `/architecture/` | Phase 1 | `0 B` WASM / `0 B` JS | `design/architecture.md`, `design/renderer.md` | Six surfaces, `srxd` isolation, security model, GitHub spec/ADR links. |
| `/tools/` | Phase 1 | `srx-site-wasm` (`<= 250 KB`) + HTML fallback | `srx-docgen` + `features/ledger.json` | Interactive `449`-tool Verdict Explorer with pinned 4-tier verdict legend. |
| `/tools/verdict/<tier>/` & `/tools/track/<id>/` | Phase 1 | `0 B` WASM / `0 B` JS | `features/ledger.json` | `20` static pre-rendered no-WASM facet pages (`4` verdicts + `16` tracks). |
| `/matrix/` | Phase 1 | `0 B` WASM / `0 B` JS | `features/matrix.md` | Responsive cross-ADE capability, token-budget, and auth-rotation matrix. |
| `/roadmap/` & `/downloads/` | Phase 1–2 | `0 B` WASM / `0 B` JS | `design/roadmap.md`, `VERSION`, `releases/v*.json` | `30 + 4 + 2 + 8 = 44` roadmap; `v0.1.0+` signed `SHA256SUMS`/`SSHSIG` hub. |
| `/research/` | Phase 1 | `0 B` WASM / `0 B` JS | `research/papers.json`, `research/references.bib` | `63`-paper catalog with downloadable BibTeX and GitHub brief links. |
| `/brand/` | Phase 1 | `0 B` WASM / `0 B` JS | `brand/ICONOGRAPHY.md`, `brand/assets/*` | Dark/light token swatches, iconography rules, and downloadable marks. |
| `/learn/` & `/learn/{intern,developer,architect,manager}/` | Phase 1–2 | `0 B` WASM / `0 B` JS | Curated tracks (`v0.0.1`); `learn/*.md` (post-`0C`) | Role-tailored onboarding tracks expanding into exhaustive persona handbooks. |
| `/learn/play/` & `/learn/play/{cedar,tokens,lattice,undo}/` | Phase 1–2 | `srx-site-wasm` (`<= 250 KB`) + `<details>` quiz | `crates/srx-site/scenarios/*.json` | Four pure-Rust interactive learning micro-games; live labs on `app.sharbh.dev` at `v0.3.0`. |
| `/tools/<slug>/`, `/specs/<slug>/`, `/adr/<slug>/`, `/features/<slug>/` | Phase 2 (Post-`0C`) | `0 B` WASM / `0 B` JS | Full repository Markdown corpus | Full HTML corpus pages enabled via `--mode full` after Checkpoint `0C`. |
| `/llms.txt`, `/llms-full.txt`, `/sitemap.xml`, `/rss.xml` | Phase 1–2 | Static text/XML | Curated index + normative docs + `CHANGELOG.md` | `/llms-full.txt` includes normative Sharbh docs only (excludes `449` competitor dossiers). |

* **Origin reservation & domain cutover:** `/r/` is reserved exclusively for `app.sharbh.dev` and banned on `sharbh.dev`. Moving from `sarvex.github.io/sharbh/*` to Cloudflare Pages on `sharbh.dev/*` keeps a GitHub Pages redirect stub active during transition so old subpath bookmarks redirect cleanly to `https://sharbh.dev/<path>`.

### 4. Persona Learning Hub, Pure-Rust Micro-Games, and Explorer Schema

#### Four Canonical Personas (`/learn/<persona>/`)
* **`intern`:** Plain-English glossary (ADE, sandbox, CRDT, Cedar policy), zero-jargon mental models, and guided first exercises.
* **`developer`:** Daily workflow, CLI/TUI/GUI surfaces, prompt-budget hygiene, CAS `/undo` recovery, and tool-sandbox rules.
* **`architect`:** Immutable `srxd` kernel topology, `srx-proto` IPC isolation, `44`-crate dependency DAG, `8` ADRs, and zero-knowledge `srx-relay` security.
* **`manager` (`Product Manager`):** Cross-ADE landscape (`449` tools), token-cost economics, fail-closed governance, license allowlists, and `v0.1.0`–`v1.0.0` milestones.

#### Four Pure-Rust `wasm32` Micro-Games (`/learn/play/<game>/`)
1. **`cedar` (*Cedar Policy Gatekeeper* — `developer`, `architect`):** Classify simulated agent tool calls (Allow / Deny / Require-Approval) to stop secret leaks and destructive commands without breaking developer flow.
2. **`tokens` (*Token Budget Golf* — `developer`, `manager`):** Trim a `42K`-token prompt down under `<1k` base tokens using CAS spans, tool deferral, and compact context rules.
3. **`lattice` (*Three-Axis Sandbox & Egress Lattice* — `architect`, `intern`):** Assign minimal safe `(Autonomy x Sandbox x Egress)` Trishula postures (`AirgapLocal`, `LanVpnMesh`, `InternetRelay`, `Tier 1–3`) to engineering tasks.
4. **`undo` (*CAS Checkpoint & `/undo` Time-Travel* — `intern`, `developer`):** Recover a repository from simulated rogue agent edits using two-phase `HolisticCheckpoint` snapshots and `/undo`.

#### Declarative Scenario Schema (`crates/srx-site/scenarios/<game>.json`)

```json
{
  "schema_version": 1,
  "game": "cedar",
  "personas": ["developer", "architect"],
  "spec_ref": "specs/sandbox.md#cedar-policy-engine",
  "rounds": [
    {
      "id": "cedar-01",
      "prompt": "Agent requests shell exec to read ~/.ssh/id_ed25519.",
      "choices": ["Allow", "Deny", "Require Approval"],
      "answer_index": 1,
      "explanation": "Zero host secrets enter agent sandboxes (INV-SBX-01)."
    }
  ]
}
```

#### Explorer Index Schema (`assets/explorer.json` v1)

```json
{
  "v": 1,
  "version": "0.0.1",
  "verdicts": ["Supersede", "Foundation", "Interop", "Disqualified"],
  "tracks": ["1. Terminals & Mux", "..."],
  "tools": [
    {
      "s": "orca",
      "n": "Orca",
      "v": 0,
      "t": 1,
      "l": "MIT",
      "u": "https://github.com/sarvex/sharbh/blob/main/design/orca/README.md",
      "d": "Worktree control plane with terminal daemon."
    }
  ]
}
```

* **Diagram strategy:** Phase 1 embeds static dark/light SVGs from `brand/assets/` inside `<picture>` tags (`prefers-color-scheme: dark|light`) with accessible `<title>`/`<desc>` text and embedded `Target Budget — v0.1.0 Pre-Code` pills driven by `VERSION == "0.0.1"`. Phase 2 (`v0.2.0`) links `srx-kit`'s pure-Rust Tarjan SCC + Sugiyama + orthogonal DAG layout engine (`specs/surfaces.md` Section 6.7) to render inline Mermaid diagrams via CSS token custom properties (`>= 4.5:1` contrast) with zero node overlaps.
* **Build observability (`build-manifest.json`):** Every build writes `dist/site/build-manifest.json` recording `schema_version`, `git_sha`, `version`, `mode`, `origin`, `base_path`, `route_count`, `dossier_count`, `ledger_source_count`, `persona_track_count`, `scenario_count`, `tracked_js_file_count`, `search_index_raw_bytes`, `search_index_gzip_bytes`, `wasm_gzip_bytes`, `wasm_sri_sha384`, `external_asset_count`, and `broken_link_count`.

### 5. End-to-End Change-Driven Update Automation

Every Sharbh change flows automatically into `sharbh.dev` with zero manual site sync:

1. **PR Gate (`.github/workflows/docs.yml`):** Any PR editing `design/`, `features/`, `specs/`, `adr/`, `research/`, `brand/`, `learn/`, `VERSION`, or `crates/srx-site/` runs `srx-docgen check`, `./scripts/track.sh check`, `cargo fmt`/`clippy`/`test`/`cargo-deny` on `crates/srx-site` and `crates/srx-site/wasm`, and `./scripts/site.sh check` (enforcing dossier/ledger parity, persona-track target validity, scenario `spec_ref` anchor freshness, `0` tracked `.js` files, dual base-path links, and gzip byte caps).
2. **Upstream Competitor Watch (`.github/workflows/watch.yml`):** Weekly cron (`0 6 * * 1`) runs `./scripts/track.sh scan`, `poll`, `render`, `check`, plus `./scripts/site.sh check` before opening/updating the ledger PR. Merging that PR immediately updates `/tools/` and `/matrix/` on `sharbh.dev`.
3. **Automatic Main-Branch Deployment (`.github/workflows/pages.yml`):** Every `push: [main]` (and manual `workflow_dispatch`) deterministically compiles `srx-site` + `srx-site-wasm`, verifies via `./scripts/site.sh check`, deploys atomically (`cancel-in-progress: false`), and executes a post-deploy synthetic HTTP `200` check on `/`, `/tools/`, `/learn/`, `/learn/play/cedar/`, `/matrix/`, `/brand/`, and `/build-manifest.json`.
4. **Release Self-Activation (Phase 2, `scripts/package.sh`):** Tagging `v0.1.0+` emits `releases/v<VERSION>.json` alongside `SHA256SUMS` and `SHA256SUMS.sig`. Merging updates `/downloads/` with verified GitHub Release links and switches `VERSION`-gated badges/CTAs automatically (zero installers staged inside GitHub Pages).

### 6. Phase 3 Origin-Isolated Web Workspace (`app.sharbh.dev`, `v0.3.0`)

`app.sharbh.dev` deploys on a TLS/HTTP3-capable edge running `srx web serve` (`Containerfile` from `scripts/web.sh`) or Cloudflare edge with custom headers — never GitHub Pages:

#### Security Header and Isolation Contract

| Header / Policy | Required Value on `app.sharbh.dev` | Enforcement Purpose |
| :--- | :--- | :--- |
| `Cross-Origin-Opener-Policy` | `same-origin` | Process isolation (`VER-SURF-43`). |
| `Cross-Origin-Embedder-Policy` | `require-corp` | Strict subresource isolation. |
| `Content-Security-Policy` | `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; connect-src 'self' https: wss:; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'` | Zero external scripts/CDNs, clickjacking block, WASM execution permit. |
| `Permissions-Policy` | `camera=(self), microphone=(), geolocation=(), usb=()` | Camera scoped strictly to opt-in QR scan; all else denied. |
| `Cache-Control` / `Referrer-Policy` / `X-Robots-Tag` (`/r/*`) | `no-store` / `no-referrer` / `noindex, nofollow` | Zero indexing, zero caching, zero `Referer` leakage on shared links. |
| `ServiceWorker` & Web Storage | Banned (`INV-SURF-06`) | Zero offline script hijack; zero tokens/keys in `localStorage`, `sessionStorage`, `IndexedDB`, cookies, or URLs. |

#### Browser-to-`srxd` Inner-E2EE Pairing and Transport Protocol

```mermaid
flowchart LR
    User["Developer Browser (app.sharbh.dev)"] -->|"1. Enter srx pair ticket or Scan QR"| Worker["Dedicated Worker (WebCrypto P-256 PoP)"]
    Worker -->|"2. HTTPS WebTransport (HTTP/3) or max 1.5s WSS Failover"| Relay["srx-relay (Terminates Outer TLS Only)"]
    Worker -->|"3. Inner Noise IK/XX E2EE Envelope"| Srxd["User srxd (via srx-relay bridge + iroh)"]
    Relay -->|"4. Splices Opaque Ciphertext Only"| Srxd
```

* **Bundle and runtime contract:** Matches [renderer.md](./renderer.md): single `<= 2.0 MiB` gzip (`<= 1.5 MiB` warning) `wasm32-unknown-unknown` bundle (`leptos` + Canvas2D PTY + direct `web-sys` WebGPU `GlyphGrid`; zero `wgpu`, `naga`, `vello`, `native-treesitter`, or `std::time::{Instant, SystemTime}`). Loader HTML embeds SRI `integrity` hashes and displays build commit SHA + WASM SHA-256 in the status footer.
* **Zero-RP `PairingTicket` UX:** Entry screen displays two explicit cards — **Pair Your Machine (`srxd`)** (offering both copyable `srx pair <code>` and QR scan) and **Open Shared Link (`/r/<slug>`)** — with an inline ephemerality notice (*"No secrets are saved in this browser. Closing this tab wipes the session."*). On tab close or logout, `WebSessionAuth` zeroes volatile WASM linear memory (`INV-SURF-06`).
* **`AirgapLocal` boundary:** `AirgapLocal` never contacts `app.sharbh.dev` or `srx-relay`; operators run local loopback `srx web serve` (`127.0.0.1`), keeping relay sockets closed per [specs/collab.md](../specs/collab.md).
* **Opaque `/r/<slug>` contract:** `<slug>` carries zero capability secrets or decryption keys. Private shares require out-of-band pairing confirmation; offline host peers show an explicit `"Host srxd is offline"` state with retry controls.
* **Client and relay observability:** `srx-web` feeds `srx-kit::UiTelemetrySink` in volatile memory and exposes a user-triggered **Download Scrubbed Diagnostics (`.srxcap`)** button run through `K-INV-12` secret scrubbing (zero automatic phone-home), paired with deterministic ASD-STE100 error codes (`SRX-WEB-E01` isolation missing, `SRX-WEB-E02` relay unreachable, `SRX-WEB-E03` ticket expired, `SRX-WEB-E04` peer offline, `SRX-WEB-E05` protocol skew). `srx-relay` exports privacy-safe non-PII Prometheus/OTLP metrics (`webtransport_sessions`, `wss_failovers`, `client_hello_drops`, `slow_client_disconnects`, `/r/` `404`/`410`/`429` counters).

---

## Alternatives Considered

### Alternative A: Full `480`-Page Corpus HTML Render at `v0.0.1`

* **Pros:** Keeps every tool dossier, crate spec, ADR, and research brief inside one branded `sharbh.dev` domain on day one.
* **Cons:** Diverts weeks of template and link-rewriting work away from the `30` unbuilt `v0.1.0` runtime crates, duplicates GitHub's native spec browsing at pre-code stage, and publishes `449` third-party competitive dossiers as SEO-indexed pages before binaries ship.
* **Reason for Rejection:** Rejected by author: adopt an 80/20 slim `v0.0.1` cut (`7` curated pages plus `/learn/` tracks, `/learn/play/` games, and the `449`-tool Verdict Explorer linked to GitHub) and activate `--mode full` after Checkpoint `0C` self-hosting lands.

### Alternative B: Hand-Written Vanilla JS (`explorer.js` / Game Scripts) or Pure CSS-Only Games on `sharbh.dev`

* **Pros:** Hand-written vanilla JS avoids `wasm32` toolchain setup in `v0.0.1` CI and keeps script payloads under `5–15 KB`; pure CSS-only `:checked` pages achieve `0 B` WASM and `0 B` JS.
* **Cons:** Hand-written JS introduces a second non-Rust language into a pure-Rust codebase; pure CSS-only pages cannot provide free-text search across `449` tools or stateful multi-step game scoring before `v0.3.0`.
* **Reason for Rejection:** Rejected by author: keep `100%` of authored code in Rust (`0` tracked `.js` files) via single-threaded `crates/srx-site/wasm` (`<= 250 KB` gzip, loaded only on `/tools/` and `/learn/play/*`, zero `SharedArrayBuffer`) paired with full static HTML/CSS no-WASM fallbacks.

### Alternative C: Exhaustive Persona Handbooks Immediately at `v0.0.1`

* **Pros:** Delivers standalone multi-chapter manuals for Intern, Developer, Architect, and Product Manager on day one.
* **Cons:** Writing exhaustive tutorials for unbuilt `v0.1.0` CLI/GUI commands multiplies ASD-STE100 maintenance by `4x` and diverts weeks from Checkpoint `0A`–`0C`.
* **Reason for Rejection:** Rejected by author: ship lightweight `/learn/{intern,developer,architect,manager}/` reading tracks over canonical docs at `v0.0.1`, and author exhaustive persona handbooks (`learn/{intern,developer,architect,manager}.md`) in Phase 2 after Checkpoint `0C` delivers runnable `srx` binaries.

### Alternative D: Custom Pure-Rust Mermaid-Lite SVG Layout Engine at `v0.0.1` (or Self-Hosted `mermaid.js`)

* **Pros:** Renders inline Mermaid diagrams directly on static HTML pages without manual SVG updates.
* **Cons:** Repository diagrams already use `subgraph`-targeted edges, diamonds, dashed labeled arrows, undirected links, and `25`-node/`52`-edge DAGs; writing a clean-room Sugiyama layout engine inside `crates/srx-site` duplicates `v0.2.0` `srx-kit` `PlanBoardModel` ([specs/surfaces.md](../specs/surfaces.md) Section 6.7), while `mermaid.js` violates zero-JS and adds `~400 KB` gzip.
* **Reason for Rejection:** Rejected by author: commit static dark/light flagship SVGs in `brand/assets/` for `v0.0.1` and share `srx-kit`'s pure-Rust Sugiyama engine across `srx-site`, `srx-ui`, and `srx-web` in `v0.2.0`.

### Alternative E: WebAuthn Passkeys + Relying Party Server in `v0.3.0` (or Cookie-Based OAuth)

* **Pros:** Familiar "Sign In" UX and one-tap tab reload without re-entering a pairing code.
* **Cons:** OAuth cookies and PKCE storage violate `INV-SURF-06` and break under `COOP: same-origin` (`window.opener === null`); WebAuthn Passkeys lock permanently to `rpId`, require a stateful Relying Party backend on `app.sharbh.dev`, and do not transfer to self-hosted `srx web serve`.
* **Reason for Rejection:** Rejected by author: launch `v0.3.0` `app.sharbh.dev` with zero-RP `PairingTicket` (`srx pair <code>` + QR) and Dedicated Worker WebCrypto P-256 PoP; defer Passkey RP custody until after `app.sharbh.dev` domain lock.

### Alternative F: Third-Party SSGs (`Astro`/Node, `mdbook`, `zola`, `hugo`) or Extending Zero-Dep `srx-docgen`

* **Pros:** Offloads Markdown-to-HTML plumbing to an external SSG binary or avoids adding a fourth standalone tooling crate.
* **Cons:** `Astro`/Node adds an npm/JS supply chain; `mdbook` (`MPL-2.0`) and `zola > 0.22` (`EUPL-1.2`) use excluded copyleft licenses under [AGENTS.md](../AGENTS.md) Section 1; `hugo` (`Apache-2.0`) adds a Go toolchain disconnected from `srx-docgen`/`srx-track` Rust types; extending `srx-docgen` directly breaks its zero-dependency pre-commit invariant.
* **Reason for Rejection:** `mdbook` and `zola > 0.22` disqualified by [AGENTS.md](../AGENTS.md) Section 1; `Astro`/Node, `hugo`, and extending `srx-docgen` rejected by author in favor of standalone pure-Rust `crates/srx-site`.

### Alternative G: Single-Origin `sharbh.dev/app` Mount, Pulling `srx-web` into `v0.1.0`, or Managed-Cloud-Only ADE

* **Pros:** One domain name or earlier live browser workspace availability.
* **Cons:** Single-origin `/app` exposes authenticated `srx-web` to Markdown XSS and `COOP`/`COEP` coupling; pulling `srx-web` into `v0.1.0` threatens the `30`-crate desktop/TUI/mobile/relay schedule; a managed-cloud-only model violates local-first `AirgapLocal` and introduces bare-metal `Firecracker` abuse economics before `v1.0.0`.
* **Reason for Rejection:** Rejected by author: keep two-origin separation (`sharbh.dev` + `app.sharbh.dev`), preserve the `v0.3.0` `srx-web` schedule, keep user-owned `srxd` as the default compute plane, and defer optional managed cloud microVMs + third `*.sharbh-preview.net` origin to a post-`v0.3.0` RFC.

---

## Non-Functional Requirements

### Security and Privacy

* **Origin isolation:** `sharbh.dev` runs only unauthenticated, single-threaded read-only `srx-site-wasm` on `/tools/` and `/learn/play/*` (zero `SharedArrayBuffer`, zero `srxd` RPC, zero cookies, zero Web Storage, zero `ServiceWorker`) and shares no `rpId` or credentials with `app.sharbh.dev`. `app.sharbh.dev` enforces full `COOP`, `COEP`, `CSP`, `Permissions-Policy`, `/r/*` `no-store`/`no-referrer`/`noindex`, and rejects all `Cookie` headers.
* **Markdown XSS defense (`sharbh.dev`):** `src/markdown.rs` escapes all raw HTML from `pulldown-cmark` except a strict parsed allowlist (`<picture>`, `<source>`, local `<img>` under `brand/assets/*`, `<details>`, `<summary>`, `<sub>`). `src/verify.rs` fails CI on any inline `<script>`, `on*=` handler, `javascript:` URI, `<iframe>`, `<object>`, or external `http(s)://` asset reference (`shields.io`, web fonts, analytics).
* **Custom security headers (`sharbh.dev`):** GitHub Pages phase emits `<meta http-equiv="Content-Security-Policy">` (`default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; object-src 'none'`); Cloudflare Pages cutover enforces the full HTTP header plus `frame-ancestors 'none'` via checked-in `_headers`.
* **Supply-chain verifiability:** Both `srx-site` and `srx-site-wasm` enforce deterministic builds, `0` tracked `.js` files in git, root [deny.toml](../deny.toml) via `cargo-deny-action@v2`, SHA-384 SRI `integrity` attributes on WASM loaders, and visible commit SHA + WASM SHA-256 on `app.sharbh.dev`.

### Performance and Byte Budgets

* **Static portal caps (`sharbh.dev`):** Core pages (`/`, `/architecture/`, `/matrix/`, `/roadmap/`, `/brand/`, `/learn/<persona>/`) load `0 B` WASM and `0 B` JS (`<= 100 KB` gzip HTML per route); `assets/explorer.json` `<= 65 KB` target (`<= 150 KB` gzip / `<= 600 KB` raw hard CI cap); single-threaded `srx-site-wasm` (`wasm-opt -Oz` + auto-generated loader) `<= 120 KB` target (`<= 250 KB` gzip hard CI cap, loaded strictly on `/tools/` and `/learn/play/*`); explicit `width`/`height` and `loading="lazy"` on below-the-fold brand JPEGs.
* **Web workspace caps (`app.sharbh.dev`, `v0.3.0`):** `srx-web` single gzip bundle `<= 1.5 MiB` target (`<= 2.0 MiB` hard CI cap, `W5` in [renderer.md](./renderer.md)); `WebTransport` -> `WSS` failover `<= 1.2 s` target (`<= 1.5 s` hard cap, `VER-SURF-44`).
* **Local commit speed:** `crates/srx-site` never runs inside `.githooks/pre-commit`, keeping local commits bound strictly to fast zero-dep `srx-docgen`.

### Accessibility and Brand Token Compliance

* Enforce [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) Section 2 dark/light tokens with WCAG AA contrast (`>= 4.5:1` text, `>= 3:1` graphical icons), `>= 7:1` focus rings, `prefers-reduced-motion`, and `prefers-contrast: more`.
* Never encode verdicts, game feedback, or runtime status by color alone: pair every badge with a unique icon/glyph and text label.
* Use pure CSS `prefers-color-scheme` by default (zero storage, zero cookies); frame dark-only raster assets (`hero.jpg`, `containment.jpg`) inside dark containers in light mode; wrap wide tables (`features/matrix.md`) in keyboard-scrollable horizontal containers with sticky first columns.

### Rollout, Cutover, and Rollback

* **CI atomicity:** `docs.yml` validates every PR; `watch.yml` pre-validates weekly upstream ledger PRs; `pages.yml` deploys strictly on `push: [main]` and `workflow_dispatch` with `concurrency: { group: pages, cancel-in-progress: false }`.
* **Rollback:** Re-run `.github/workflows/pages.yml` on the previous green commit on `main` (atomic Pages artifact swap, zero persistent state migration).
* **Domain cutover:** Verify every route and `404.html` under both `--base-path /sharbh` and `--base-path /` in every CI run; retain a GitHub Pages redirect stub during Cloudflare Pages `sharbh.dev` cutover so existing `sarvex.github.io/sharbh/*` links redirect cleanly.

---

### Additional Resources

* [Concept Brief (sharbh.md)](./sharbh.md) — Core product vision and cross-track verdicts.
* [Master Architecture (architecture.md)](./architecture.md) — `srxd` kernel, IPC planes, and zero-forced-accounts posture.
* [GUI & Web Renderer Design (renderer.md)](./renderer.md) — Normative `<= 2.0 MiB` `srx-web` `leptos` + Canvas2D + direct `web-sys` WebGPU stack.
* [Surfaces Spec (specs/surfaces.md)](../specs/surfaces.md) — `INV-SURF-06`, `VER-SURF-42`–`44`, `srx-kit` Sugiyama layout (Section 6.7), and `/r/<slug>`.
* [Collab & Relay Spec (specs/collab.md)](../specs/collab.md) — `srx-relay` blind bridge, `AirgapLocal` closure invariant, and `RLY-01`–`03`.
* [Iconography Standard (brand/ICONOGRAPHY.md)](../brand/ICONOGRAPHY.md) — Color palette tokens, `brand/assets/*` sizing rules, and `Lucide` (`ISC`) icon standard.

### Future Improvements

* **Post-`0C` exhaustive persona handbooks & full-corpus mode (`--mode full`):** Author `learn/{intern,developer,architect,manager}.md`, render all `449` dossier pages, `9` specs, `8` ADRs, `20` feature docs, `/llms.txt`, normative-only `/llms-full.txt`, and `/rss.xml` (derived from `CHANGELOG.md`).
* **Shared `srx-kit` SVG diagram bridge (`v0.2.0`):** Replace manual flagship SVGs with live build-time SVGs generated by `srx-kit`'s pure-Rust Sugiyama layout engine with CI bounding-box overlap assertions.
* **Post-`v0.3.0` separate RFCs:** WebAuthn Passkey Relying Party custody (after `app.sharbh.dev` domain lock) and optional managed cloud `Firecracker` microVMs behind a stateless OIDC ticket broker and third `*.sharbh-preview.net` origin.

---

## Detailed Implementation Plan

All changes follow a strict phased sequence. Existing repository files use relative Markdown links from `design/portal.md`; not-yet-created files use plain code paths so `./scripts/docs.sh check` passes with zero broken links.

### Target Files to Create and Modify

#### Phase 0: Pre-Build Hygiene (`v0.0.1`)

#### 1. [features/matrix.md](../features/matrix.md) (Modify)
* **Type / Scope:** Documentation hygiene.
* **Proposed Changes:** Update line 12 from `FF-001–FF-120` to `FF-001–FF-131` so the feature matrix matches [features/freeze.md](../features/freeze.md) and [design/INDEX.md](./INDEX.md) before `srx-site` renders `/matrix/`.

#### 2. [.gitignore](../.gitignore) (Modify)
* **Type / Scope:** Repository ignore rules.
* **Proposed Changes:** Add `/dist/` so generated static portal artifacts (`dist/site/`) and dry-run packaging outputs never pollute `git status`.

#### 3. [crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs) (Modify)
* **Type / Scope:** Zero-dependency repository validator.
* **Proposed Changes:** Add `"dist"` to `SKIP_DIRS` so `srx-docgen check` never crawls generated site files. Expose `pub fn check_public_jargon_text(rel: &str, text: &str) -> Vec<Violation>` using existing public-jargon rules so `crates/srx-site` reuses them without duplicating word lists or adding dependencies to `srx-docgen`.

#### 4. [NOTICE](../NOTICE) (Modify)
* **Type / Scope:** License attribution.
* **Proposed Changes:** Add `Lucide` (`ISC` license) attribution covering the minimal vendored UI icon paths bundled inside `crates/srx-site`.

---

#### Phase 1: Pure-Rust Static Portal, Persona Hub, Micro-Games, and Automation (`v0.0.1` — `sharbh.dev`)

#### 5. `crates/srx-site/Cargo.toml`, `crates/srx-site/wasm/Cargo.toml`, and `crates/srx-site/Cargo.lock` (Create)
* **Type / Scope:** Standalone pure-Rust repository tooling `[workspace]` (two members: `srx-site` + `srx-site-wasm`, outside the `44`-crate runtime partition).
* **Proposed Changes:** Configure `resolver = "3"`, `edition = "2024"`, `rust-version = "1.92.0"`, `version = "0.0.1"`, `license = "MIT"`, and strict lints (`unsafe_code = "forbid"`, `rust_2018_idioms = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `await_holding_lock = "deny"`, `undocumented_unsafe_blocks = "deny"`). Add path dependencies on `srx-docgen` and `srx-track` plus `pulldown-cmark` (`MIT`) and `flate2` (`rust_backend`) in `srx-site`, and `srx-track` + `wasm-bindgen` + minimal-feature `web-sys` (`MIT OR Apache-2.0`) in `srx-site-wasm` (`crate-type = ["cdylib"]`). Commit `Cargo.lock` and verify zero violations against [deny.toml](../deny.toml).

#### 6. `crates/srx-site/src/main.rs`, `src/lib.rs`, and `src/cli.rs` (Create)
* **Type / Scope:** CLI entrypoint and public library facade.
* **Proposed Changes:** Expose `build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError>`, `check_site(opts: &CheckOptions) -> Result<CheckReport, SiteError>`, and `serve_dir(dir: &Path, port: u16) -> Result<(), SiteError>`. Parse `build`, `check`, and `serve` flags (`--repo`, `--out`, `--origin`, `--base-path`, `--verify-base-path`, `--mode slim|full`, `--skip-wasm-build`, `--port`, `--help`, `--version`).

#### 7. `crates/srx-site/src/ingest.rs` (Create)
* **Type / Scope:** Canonical repository ingestion and parity gate.
* **Proposed Changes:** Call `srx_docgen::scan::scan_repo(root)`, load `features/ledger.json` via `srx_track::model::Ledger::load_from_path`, parse `research/papers.json` and `scenarios/*.json` via `srx_track::json::JsonValue`, and read `VERSION`, `README.md`, `features/matrix.md`, `design/roadmap.md`, and `brand/ICONOGRAPHY.md`. Return `SiteError::ParityMismatch` if `facts.dossiers.total != ledger.sources.len()` or verdict totals diverge.

#### 8. `crates/srx-site/src/markdown.rs` (Create)
* **Type / Scope:** Safe GFM Markdown-to-HTML pipeline.
* **Proposed Changes:** Render GFM via `pulldown-cmark` with fail-closed HTML allowlist sanitization (`<picture>`, `<source>`, local `<img>` under `brand/assets/*`, `<details>`, `<summary>`, `<sub>`), GFM Alert blockquote transform (`[!NOTE]`, `[!IMPORTANT]`, `[!WARNING]`), external `shields.io` badge replacement, deterministic GitHub-compatible heading slug disambiguation (`-1`, `-2`), and `<div class="table-scroll">` sticky-first-column wrappers.

#### 9. `crates/srx-site/src/theme.rs` (Create)
* **Type / Scope:** Design token compiler and brand asset pipeline.
* **Proposed Changes:** Parse Section 2 of [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) into `:root` and `@media (prefers-color-scheme: dark|light)` CSS custom properties (failing closed on missing tokens), emit WCAG AA focus-ring and reduced-motion rules, wrap dark-only raster assets (`hero.jpg`, `containment.jpg`) in dark-framed containers, bundle minimal vendored `Lucide` (`ISC`) SVG paths, and copy `brand/assets/*` into `assets/brand/`.

#### 10. `crates/srx-site/src/learn.rs` and `crates/srx-site/scenarios/{cedar,tokens,lattice,undo}.json` (Create)
* **Type / Scope:** Persona learning tracks, `spec_ref` freshness checker, and declarative micro-game packs.
* **Proposed Changes:** Emit `/learn/` and four curated `/learn/{intern,developer,architect,manager}/` reading tracks sequencing canonical repository pages at `v0.0.1` (and ingesting `learn/*.md` handbooks in Phase 2). Validate every track link and every scenario's `spec_ref` (`file#heading`) against live repo files. Emit `/learn/play/` and `/learn/play/{cedar,tokens,lattice,undo}/` with static `<details>/<summary>` no-WASM quiz fallbacks and SRI-verified `srx-site-wasm` mount nodes.

#### 11. `crates/srx-site/src/routes.rs` and `src/search.rs` (Create)
* **Type / Scope:** `UrlResolver`, route registry, HTML template emitter, and `explorer.json` + WASM packager.
* **Proposed Changes:** Implement `UrlResolver { origin, base_path }` for all links, `<link rel="canonical">`, `og:image`, and rooted `404.html` assets. Enforce unique trailing-slash routes (banning `/r/` on `sharbh.dev`). Emit Phase 1 curated pages, `20` static no-WASM verdict/track facet pages, `404.html`, `robots.txt`, `sitemap.xml`, Cloudflare `_headers`, `assets/explorer.json` (Schema v1), and compiled `srx_site_wasm_bg.wasm` + auto-generated loader with SHA-384 SRI hashes. Gate CTAs and `Target Budget — v0.1.0 Pre-Code` badges structurally on `VERSION`.

#### 12. `crates/srx-site/wasm/src/{lib,explorer,games}.rs` (Create)
* **Type / Scope:** Single-threaded pure-Rust `wasm32` interactive explorer and micro-game engine (zero authored JS).
* **Proposed Changes:** Implement `explorer.rs` (parses `explorer.json` via `srx_track::json::JsonValue`, syncs `?verdict=&track=&q=` query params, renders rows strictly via `createElement`/`textContent` with zero `innerHTML`) and `games.rs` (deterministic interactive state machines for `cedar`, `tokens`, `lattice`, and `undo` with keyboard accessibility, non-color status badges, and ephemeral in-memory score state — zero Web Storage, zero cookies, zero `std::time`).

#### 13. `crates/srx-site/src/verify.rs` and `src/manifest.rs` (Create)
* **Type / Scope:** Post-build static audit engine and deterministic build manifest.
* **Proposed Changes:** Audit every emitted file for: (a) `0` tracked `.js` files in git; (b) `0` broken internal `href`/`src`/fragment anchors and valid `spec_ref`/persona track targets; (c) valid rooted asset paths in `404.html`; (d) `0` external `http(s)://` script/font/stylesheet/image URLs; (e) `0` raw `<script>`, `on*=`, `javascript:`, `<iframe>`, or `<object>` in rendered Markdown; (f) `0` WASM loader tags on static core pages (`/`, `/architecture/`, `/roadmap/`, `/brand/`, `/learn/<persona>/`); (g) `explorer.json <= 150 KB` gzip / `<= 600 KB` raw and `srx-site-wasm` total `<= 250 KB` gzip measured via `flate2` `rust_backend`; (h) valid SHA-384 SRI hashes matching emitted WASM/loader bytes; (i) `0` `srx_docgen` public-jargon violations on overview and `/learn/` templates. Write deterministic `build-manifest.json`.

#### 14. `crates/srx-site/tests/integration.rs` (Create)
* **Type / Scope:** Unit and integration test suite.
* **Proposed Changes:** Test dossier/ledger parity failure, stale `spec_ref` detection, XSS raw-HTML stripping, external `shields.io` removal, dual `--base-path /sharbh` and `--base-path /` verification, `404.html` rooted assets, WASM/JSON gzip budget caps, zero WASM tags on core pages, route-collision rejection, game state-machine scoring logic, and bit-for-bit determinism across two builds.

#### 15. `brand/assets/topology-dark.svg` and `brand/assets/topology-light.svg` (Create)
* **Type / Scope:** Flagship dark/light architecture diagrams.
* **Proposed Changes:** Author first-party dark/light SVG diagrams depicting Sharbh's `srxd` kernel, six native surfaces, and two-origin web platform using [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) tokens (`>= 4.5:1` text contrast, `<title>`/`<desc>` accessibility tags).

#### 16. `scripts/site.sh` (Create)
* **Type / Scope:** Shell wrapper script (parallel to `scripts/docs.sh`, `scripts/track.sh`, and `scripts/flow.sh`).
* **Proposed Changes:** Wrap building `srx-site-wasm` (`cargo build --release --target wasm32-unknown-unknown` + `wasm-bindgen --target web` + `wasm-opt -Oz`) and invoking `cargo run --quiet --manifest-path crates/srx-site/Cargo.toml --` for `build`, `check`, and `serve`. Keep [scripts/web.sh](../scripts/web.sh) untouched and dedicated strictly to `v0.3.0` `srx-web`.

#### 17. [.github/workflows/docs.yml](../.github/workflows/docs.yml) and [.github/workflows/watch.yml](../.github/workflows/watch.yml) (Modify)
* **Type / Scope:** Automated PR verification and upstream-change validation.
* **Proposed Changes:** In `docs.yml`, install `wasm32-unknown-unknown` + `wasm-bindgen-cli` + `wasm-opt`, run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `./scripts/site.sh check`, and `cargo-deny-action@v2` (`--config deny.toml`) for `crates/srx-site/Cargo.toml`. In `watch.yml`, add `./scripts/site.sh check` after `./scripts/track.sh check` so weekly upstream PRs pre-verify explorer parity and site builds. Keep `.githooks/pre-commit` untouched.

#### 18. `.github/workflows/pages.yml` (Create)
* **Type / Scope:** Automated GitHub Pages rebuild and atomic deploy workflow.
* **Proposed Changes:** Trigger on every `push: [main]` and `workflow_dispatch` with `permissions: { contents: read, pages: write, id-token: write }` and `concurrency: { group: pages, cancel-in-progress: false }`. Build `dist/site` via `./scripts/site.sh build --origin https://sarvex.github.io --base-path /sharbh --out dist/site`, run `./scripts/site.sh check`, deploy via `actions/upload-pages-artifact` + `actions/deploy-pages`, and execute post-deploy synthetic HTTP `200` checks on `/`, `/tools/`, `/learn/`, `/learn/play/cedar/`, `/matrix/`, `/brand/`, and `/build-manifest.json`.

#### 19. [design/INDEX.md](./INDEX.md), [design/roadmap.md](./roadmap.md), [scripts/README.md](../scripts/README.md), and [README.md](../README.md) (Modify)
* **Type / Scope:** Master documentation and sync alignment.
* **Proposed Changes:** Register `design/portal.md` in [design/INDEX.md](./INDEX.md), record `crates/srx-site` alongside `srx-docgen`, `srx-track`, and `srx-flow` as standalone repo tooling outside the `44`-crate runtime partition in [design/roadmap.md](./roadmap.md), document `scripts/site.sh` in [scripts/README.md](../scripts/README.md), and run `./scripts/docs.sh sync` to refresh all `<!-- srx:sync:* -->` blocks.

---

#### Phase 2: Signed Release Hub, Exhaustive Persona Handbooks, Post-`0C` Full Corpus, and `srx-kit` SVG Bridge (`v0.1.0–v0.2.0`)

#### 20. [scripts/package.sh](../scripts/package.sh) (Modify at `v0.1.0`)
* **Type / Scope:** Release packaging automation.
* **Proposed Changes:** Emit a deterministic `releases/v<VERSION>.json` manifest listing platform artifact filenames, byte sizes, SHA-256 digests, and GitHub Release URLs alongside `SHA256SUMS` and `SHA256SUMS.sig` so merging triggers `pages.yml` to self-activate `/downloads/` without storing binary installers inside GitHub Pages.

#### 21. `learn/{intern,developer,architect,manager}.md`, `crates/srx-site/src/routes.rs`, and `src/markdown.rs` (Create / Modify Post-`0C` and `v0.2.0`)
* **Type / Scope:** Exhaustive persona handbooks, full-corpus mode, and shared diagram renderer.
* **Proposed Changes:** Author exhaustive ASD-STE100 standalone persona handbooks under `learn/{intern,developer,architect,manager}.md` once Checkpoint `0C` delivers runnable `srx` binaries (following single-word naming in [AGENTS.md](../AGENTS.md) §3 and verified by `srx-docgen check`). Enable `--mode full` after Checkpoint `0C` to generate `/learn/<persona>/` handbook chapters, `/tools/<slug>/`, `/specs/<slug>/`, `/adr/<slug>/`, `/features/<slug>/`, `/llms.txt`, normative-only `/llms-full.txt`, and `/rss.xml` (from [CHANGELOG.md](../CHANGELOG.md)). At `v0.2.0`, add a path dependency on `srx-kit`'s pure-Rust Sugiyama DAG layout engine to render inline Mermaid flowcharts to CSS-tokenized SVGs with CI zero-overlap checks.

---

#### Phase 3: Origin-Isolated Live Web Workspace and Kernel Labs (`v0.3.0` — `app.sharbh.dev`)

#### 22. [scripts/web.sh](../scripts/web.sh) and `crates/srx-web/` (Modify / Create at `v0.3.0`)
* **Type / Scope:** `wasm32-unknown-unknown` thin client, live labs, and edge packaging.
* **Proposed Changes:** Reconcile `scripts/web.sh` gzip hard cap to `<= 2.0 MiB` (`2,097,152 B`, warning `<= 1.5 MiB`) per [design/renderer.md](./renderer.md), inject SRI `integrity` attributes and commit/WASM SHA-256 into `index.html`, enforce the `COOP`/`COEP`/`CSP`/`Permissions-Policy`/`/r/*` header table inside `srx web serve`, implement zero-RP `PairingTicket` (`srx pair <code>` + QR) with Dedicated Worker WebCrypto P-256 PoP and inner Noise IK/XX E2EE over `WebTransport`/`WSS`, implement `"Host srxd is offline"` recovery UX, add live kernel-backed interactive labs, and wire `srx-kit::UiTelemetrySink` scrubbed `.srxcap` export and `SRX-WEB-E01..E05` error codes.

#### 23. `crates/srx-relay/` (Modify at `v0.3.0`)
* **Type / Scope:** Blind ciphertext relay.
* **Proposed Changes:** Add browser-facing outer `WebTransport` (`HTTP/3`) and `WSS` (`TCP/443`) stream splicing into `srx-relay bridge` `iroh` endpoints without decrypting inner E2EE payloads, and expose non-PII Prometheus/OTLP metrics (`webtransport_sessions`, `wss_failovers`, `client_hello_drops`, `slow_client_disconnects`, `/r/` status counters).

---

### Verification Plan

#### Phase 0 and Phase 1 (`v0.0.1` — `sharbh.dev`)

* **Compilation, Formatting, and Zero-JS Check:**
  * `test -z "$(git ls-files '*.js')"` (confirms `0` hand-written `.js` files tracked in git).
  * `cargo fmt --manifest-path crates/srx-site/Cargo.toml --all -- --check`
  * `cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings`
  * `cargo build --release --manifest-path crates/srx-site/wasm/Cargo.toml --target wasm32-unknown-unknown`
  * `cargo fmt --manifest-path crates/srx-docgen/Cargo.toml --check`
  * `cargo clippy --manifest-path crates/srx-docgen/Cargo.toml --all-targets -- -D warnings`
* **Unit and Integration Tests:**
  * `cargo test --manifest-path crates/srx-site/Cargo.toml --workspace`
  * `cargo test --manifest-path crates/srx-docgen/Cargo.toml`
  * `cargo test --manifest-path crates/srx-track/Cargo.toml`
* **Supply Chain and License Audit:**
  * `cargo deny --manifest-path crates/srx-site/Cargo.toml check --config deny.toml licenses advisories bans sources`
  * Confirm `crates/srx-docgen/Cargo.toml` and `crates/srx-track/Cargo.toml` retain zero external `[dependencies]`.
* **Portal Build, Dual Base-Path, Freshness, Byte-Budget, and Determinism Gates:**
  * `./scripts/site.sh check` (runs both `--base-path /sharbh` and `--base-path /`, verifies `0` tracked `.js` files, `0` broken links, `0` stale persona-track or scenario `spec_ref` anchors, `0` external asset URLs, `0` XSS vectors, `0 B` WASM tags on static core routes, `449`-dossier parity, valid SHA-384 SRI hashes, `explorer.json <= 150 KB` gzip / `<= 600 KB` raw, and `srx-site-wasm` total `<= 250 KB` gzip).
  * Build twice into separate output directories (`dist/site-a` and `dist/site-b`) and verify identical sorted SHA-256 file trees and identical `build-manifest.json`.
* **Repository Hygiene and Shell Checks:**
  * `./scripts/docs.sh check`
  * `./scripts/track.sh check`
  * `bash -n scripts/*.sh .githooks/pre-commit`
  * Validate XML parse of all `brand/assets/*.svg` files.
* **Manual Browser / No-WASM / Accessibility Verification:**
  * Inspect `/`, `/tools/`, `/learn/`, and `/learn/play/cedar/` at `390 px`, `768 px`, and `1440 px` in dark and light `prefers-color-scheme` with WebAssembly/scripting both enabled and disabled; confirm zero external network requests, zero cookies/Web Storage writes, keyboard playability, and clean `<details>/<summary>` fallback.

#### Phase 2 and Phase 3 (`v0.1.0–v0.3.0`)

* **Phase 2 (`v0.1.0–v0.2.0`):** Verify `/downloads/` manifest parsing against dry-run `SHA256SUMS` + `SSHSIG`, verify `srx-docgen check` passes on `learn/{intern,developer,architect,manager}.md`, verify `--mode full` route uniqueness across all `~480` corpus pages, verify `/llms-full.txt` excludes `449` competitor dossiers, and run `v0.2.0` `srx-kit` SVG zero-overlap assertions.
* **Phase 3 (`v0.3.0` — `app.sharbh.dev`):** Run `W5` (`<= 2.0 MiB` gzip bundle), `VER-SURF-42` (SRI and zero banned crates), `VER-SURF-43` (`COOP`/`COEP`/`CSP`, Dedicated Worker P-256 PoP, zero `ServiceWorker`, zero browser-storage secrets per `INV-SURF-06`), `VER-SURF-44` (`WebTransport` -> `WSS` failover `<= 1.5 s`, `GPUDevice.lost` x2 Canvas2D fallback), `/r/<slug>` header audit (`no-store`, `no-referrer`, `noindex, nofollow`, zero URL secrets), live kernel lab checks, and `.srxcap` secret-scrubbing verification (`K-INV-12`).

---

*Drafted with EGM*
