# Sharbh Trinity Pitch Deck and Dedicated `/investors/` Sections

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Venture Readiness](./venture.md) | [Business Model](./business.md) | [Web Platform](./portal.md) | [Concept Brief](./sharbh.md) | [GTM Strategy](./gtm.md) | [Brand System](./brand.md) | [Core Principles](../principles/README.md) | [ADR-0009](../adr/0009-shulini.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design specifies one canonical Sharbh Trinity investor thesis and pitch kit across GitHub and three Trinity websites: `sharbh.dev`, `shulni.sharbh.dev`, and `prangri.sharbh.dev`. The kit produces a zero-JS web deck, downloadable `.pptx`, searchable `.pdf`, founder-narrated audio, and narrated still-image video from one text-first source in `SharbhDev/sharbh`.

The pitch presents the Sharbh Trinity as one unified project under a `90/10` priority split:

* **`90%` Act-1 Sharbh:** Local-first pure-Rust Agentic Development Environment (`ADE`) and self-hosted enterprise control plane.
* **`10%` Act-2 Sharbh Labs:** `Prangri` edge UI (`./prangri`) and `Shulni` systems language (`./shulni`), both gated by public stop-loss rules under [ADR-0009](../adr/0009-shulini.md) with zero Cargo edges into Track A.

At `VERSION 0.0.1`, Sharbh is pre-revenue and pre-incorporation under single-project unified ownership. The operating entity forms upon Pilot `#1` LOI or formal financing per [Business Model](./business.md). Public pages carry zero securities-offering terms, zero valuation caps, and zero SAFE instruments. Every `/investors/` page displays an above-the-fold informational disclaimer and plain-text `investors@sharbh.dev` contact wrapped in `<!--email_off-->` tags.

The narrative leads with a bold end-state vision and concept visuals. Each slide pairs its visual canvas with a compact inline `P-06` provenance rail (`Shipped 0.0.1`, `Target Budget`, `Target Model — Pre-Revenue`, `Product Concept`, or `Gated R&D`).

### Two-Wave Phased Rollout

* **Wave 1 (Immediate, zero new crates):** Reconcile [Venture Readiness](./venture.md), [Business Model](./business.md), and [Web Platform](./portal.md). Author canonical `pitch/deck.yaml`, timeless `pitch/script.md`, and `pitch/README.md`. Ship the zero-JS `sharbh.dev/investors/` HTML deck with `@media print` 16:9 PDF export. Add footer-linked Act-2 Labs bridge pages on `shulni.sharbh.dev/investors/` and `prangri.sharbh.dev/investors/`. Add GitHub `README.md` discovery pointers across all three repositories.
* **Wave 2 (Standalone `crates/srx-pitch` and founder audio):** Compile deterministic `1920×1080` PNGs (`tiny-skia`, `ab_glyph`, `png`), searchable `.pdf` (`pdf-writer`), and PNG-per-slide `.pptx` (`flate2`, `crc32fast`) with editable OOXML speaker notes. Run external `Interop` `ffmpeg` to assemble founder-recorded audio into still-image `1–2 fps` H.264/AAC `.mp4` (`~2–6 MiB`), `.m4a`/`.opus` audio, and WebVTT captions. Publish compiled media under monotonic `SSHSIG`-signed `pitch-v<VERSION>-r<N>` GitHub Releases and serve same-origin `<audio>` and `<video>` on `sharbh.dev/investors/`.

### Six-Document Strategic Scope Split

| Document | Single-Source Scope |
| :--- | :--- |
| [Concept Brief](./sharbh.md) | Product concept, `16`-track architecture, idle-RAM budgets, dossier verdicts, and local threat model. |
| [GTM Strategy](./gtm.md) | Acquisition channels, PLG flywheel, displacement matrix, and `0.0.1` pre-launch posture. |
| [Dedicated Platforms](./platforms.md) | Wire contracts, `TUF` and `DSSE` trust, and six-origin isolation. |
| [Business Model](./business.md) | Commercial model, `Apache-2.0` vs. paid boundary, pricing hypothesis, legal setup, and risk frameworks. |
| [Venture Readiness](./venture.md) | Trinity `90/10` priority, `M0`–`M4` proof gates, angel economics, and bus-factor controls. |
| `pitch.md` (this doc) | Investor-deck authoring schema, pure-Rust and `Interop` media pipeline, signed release lane, and `/investors/` web presentation. |

---

## The Problem

Six concrete gaps prevent Sharbh from presenting a credible, drift-free investor thesis today:

1. **No structured investor entry point:** Pre-seed angels and strategic partners lack one concise visual narrative and downloadable diligence kit across GitHub and the three Trinity websites.
2. **Policy, pre-incorporation, and securities-law conflicts:** [Venture Readiness](./venture.md) forbids pitch decks during `M0`. [Business Model](./business.md) defers incorporation until Pilot `#1` LOI and states zero venture-capital mandates. An unguarded public investor page creates SEC Rule 502(c) general-solicitation risk and `P-06` empiricism violations.
3. **Git binary bloat and static-site security walls:** Committing `.pptx`, audio, and video files into Git `main` bloats clones permanently and risks GitHub's `45 MB` file limit. `srx-site` rejects `<iframe>`, `<script>`, inline `style=`, and external asset URLs.
4. **CI and media delivery gaps in existing tooling:** `.github/workflows/website.yml` exits `1` on non-SemVer release tags such as `pitch-v0.0.1`. `pages_deploy.rs` omits `.mp4`, `.m4a`, `.opus`, `.vtt`, `.pptx`, and `.pdf` MIME types, which breaks browser playback under `X-Content-Type-Options: nosniff`. `pages_deploy.rs` caps Base64 JSON upload batches at `12 MiB` (`~9 MiB` raw), while global `_headers` omit `media-src 'self'`. Cloudflare Scrape Shield injects JS into unguarded email addresses.
5. **License bans, font breakage, and live-count drift:** `resvg`, `usvg`, and `svg2pdf` use `MPL-2.0`, and `espeak-ng` uses `GPL-3.0` (both banned in `deny.toml`). Native `.pptx` text boxes referencing `Sharbh Nerd Font` clip on investor laptops that lack the font. Weekly `watch.yml` metric updates contradict frozen counts inside recorded founder audio.
6. **Scope-sprawl optics across three domains:** Three separate full pitch decks or top-navigation `/investors/` tabs on `shulni.sharbh.dev` and `prangri.sharbh.dev` signal three competing companies instead of one `90/10` project. A large media build before `M1` (`Checkpoint 0C`) also diverts solo-maintainer time away from runnable code.

---

## Goals

### Wave 1 Goals (Immediate, Zero New Crates)

* **Cross-doc reconciliation:** Align [Venture Readiness](./venture.md), [Business Model](./business.md), and [Web Platform](./portal.md) to accurate `0.0.1` pre-incorporation, pre-revenue posture and live `srx-docgen`, `srx-track`, `srx-research`, and `dispatch.rs` counts.
* **Single canonical source:** Author `pitch/deck.yaml`, timeless `pitch/script.md` (zero volatile counts), and `pitch/README.md` in `SharbhDev/sharbh`. Register `pitch/` in `srx-docgen` with typed `{{facts.*}}` placeholder sync.
* **Automated prose and compliance gates:** Add CI checks that reject Reg D solicitation phrases (`SAFE`, `valuation cap`, `pre-money`, `seed round`, `invest now`), unexpanded internal IDs (`ADR-*`, `K-INV-*`, `P-06`, `Track A/B`) outside `<details>` diligence blocks, and volatile repo counts inside `pitch/script.md`.
* **Zero-JS `sharbh.dev/investors/` hub:** Emit a pure-HTML/CSS slide deck under `150 KiB` gzip (`0 B` JS, `0 B` WASM) using CSS `scroll-snap` and a checkbox Memo/Print toggle. Preserve `Cmd+F` search, `#slide-NN` anchors, `@media print` 16:9 PDF export, inline `P-06` provenance rails, and above-the-fold informational disclaimer.
* **Footer-linked Act-2 Labs bridges:** Ship self-contained `~250`-word `/investors/` pages on `shulni.sharbh.dev` and `prangri.sharbh.dev` linked from the Sharbh Trinity footer only. Keep `pn-site` under `12 MiB` total and `sn-site` free of `<form` and filler verbs. Update smoke-test route lists in both submodule `ci.yml` files.
* **Zero Scrape Shield JS and GitHub pointers:** Wrap `investors@sharbh.dev` in `<!--email_off-->...<!--/email_off-->` on all three sites. Add `README.md` pointers across `sharbh`, `shulni`, and `prangri` with zero binary files in Git `main`.

### Wave 2 Goals (`crates/srx-pitch` and Signed Media Lane)

* **Clean-room pure-Rust renderer:** Compile `pitch/deck.yaml` into deterministic `1920×1080` PNGs (`tiny-skia`, `ab_glyph`, `png` over pinned `srx-font` TTFs), searchable `.pdf` (`pdf-writer`), and deterministic ZIP `.pptx` (`flate2`, `crc32fast`, fixed `1980-01-01` timestamps, PNG-per-slide visuals with editable OOXML speaker notes). Keep zero `MPL-2.0`, `GPL`, or `LGPL` crate linkage.
* **Compact cross-browser narrated media:** Assemble per-slide founder audio (keyed by `slide_id + script_sha256` for `-c:a copy` remux) via external `Interop` `ffmpeg` into still-image `1–2 fps` H.264/AAC `-movflags +faststart` `.mp4` (`<= 6–10 MiB`), `.m4a` and `.opus` audio tracks, and WebVTT captions (`<track kind="captions" default>`) plus a collapsible transcript.
* **Synthetic TTS publish block:** Mark local `Kokoro-82M` draft renders `draft: true`. Block release signing and public deployment unless authentic founder-recorded audio is present.
* **Disjoint signed release channel:** Publish compiled media under monotonic `pitch-v<VERSION>-r<N>` tags pinned in `pitch/release.yaml` with `PITCH-SHA256SUMS` and `SSHSIG` verification against `.srx/allowed_signers`. Keep `website.yml` `v*` and `pitch-*` lanes isolated.
* **Safe Cloudflare Pages delivery and observability:** Add MIME mappings, a `25 MiB` per-file guard, route-scoped `/investors/*` `media-src 'self'` CSP, and `immutable` cache headers for `/assets/pitch/<sha256>-*`. Extend `build-manifest.json` with pitch release fields and run post-deploy `HEAD` checks asserting HTTP `200`, non-`octet-stream` `Content-Type`, and `Accept-Ranges: bytes`. Keep `gh-pages` link-only.

---

## Non-Goals

* This design does not commit `.pptx`, `.pdf`, audio, or video binaries to Git `main` or `gh-pages`.
* This design does not publish active securities-offering terms, raise amounts, valuation caps, or SAFE instruments on public pages.
* This design does not add `POST` forms, third-party widgets, Calendly, DocSend, YouTube, or Google Slides `<iframe>` embeds.
* This design does not build three separate full pitch decks or create `pitch/` directories inside `shulni` or `prangri`.
* This design does not add `Investors` to the primary top navigation bar on `shulni.sharbh.dev` or `prangri.sharbh.dev`.
* This design does not link `MPL-2.0` (`resvg`, `usvg`, `svg2pdf`) or `GPL`/`LGPL` (`ffmpeg`, `espeak-ng`) libraries into any Rust crate.
* This design does not publish synthetic `Kokoro-82M` TTS audio on public `/investors/` releases.

---

## Open Questions

* **`OQ-P1` (Slide count and archetype set):** Confirm the exact Wave 1 slide count (`10` vs. `12` slides) and the fixed-grid Precision Foundry archetype catalog (`6` vs. `8` layouts) before authoring `pitch/deck.yaml`.
* **`OQ-P2` (`gh-pages` representation):** Confirm whether `sharbhdev.github.io/sharbh` omits `/investors/` completely (matching `/benchmarks/` and `/labs/`) or emits a one-paragraph static link stub pointing to `https://sharbh.dev/investors/`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Pre-Seed Angel Evaluates the Thesis on `sharbh.dev/investors/` (Wave 1)

* **Given:** An angel investor opens `https://sharbh.dev/investors/` on desktop or `390px` mobile without JavaScript.
* **When:** The visitor reads the hero thesis, scrolls through the `scroll-snap` slides, uses browser `Cmd+F`, toggles the pure-CSS Memo/Print view, and prints to `16:9` PDF.
* **Then:**
  * An above-the-fold notice states the page is an informational thesis, not a securities offering, and that Sharbh is pre-incorporation at `0.0.1`.
  * Every slide displays an inline `P-06` provenance rail (`Shipped 0.0.1`, `Target Budget`, `Target Model — Pre-Revenue`, `Product Concept`, or `Gated R&D`).
  * Zero `display: none` carousels hide text from `Cmd+F` or `@media print`.
  * `investors@sharbh.dev` renders as plain text wrapped in `<!--email_off-->` with `0 B` JS loaded.

### CUJ 2: Spoke Visitor Opens Footer `Investors` Link on `shulni` or `prangri` (Wave 1)

* **Given:** A developer or technical investor reads `https://shulni.sharbh.dev/` or `https://prangri.sharbh.dev/`.
* **When:** The visitor clicks `Investors` in the Sharbh Trinity footer.
* **Then:**
  * The visitor lands on a self-contained `~250`-word Act-2 Labs bridge page badged as `10%` gated R&D within the Sharbh Trinity.
  * The page explains the submodule's role, `ADR-0009` stop-loss gates, license boundary, and zero Track A Cargo edges.
  * One direct link routes the visitor to `https://sharbh.dev/investors/` for the canonical pitch deck.

### CUJ 3: GitHub Reader Discovers the Pitch Kit Without Clone Bloat (Wave 1)

* **Given:** A reader clones or browses `SharbhDev/sharbh`, `SharbhDev/shulni`, or `SharbhDev/prangri`.
* **When:** The reader opens the top-level `README.md` link to `pitch/README.md` (or `https://sharbh.dev/investors/` from submodules).
* **Then:**
  * `SharbhDev/sharbh` holds text-only `pitch/deck.yaml`, `pitch/script.md`, and `pitch/README.md`.
  * Submodules contain zero `pitch/` directories and zero binary pitch media.
  * `cargo xtask validate` rejects any committed `.pdf`, `.pptx`, `.mp4`, `.webm`, `.opus`, `.mp3`, or `.wav` file outside `SKIP_DIRS`.

### CUJ 4: Investor Plays Narrated Video or Downloads `.pptx`/`.pdf` (Wave 2)

* **Given:** A founder-recorded `pitch-v0.0.1-r1` release is pinned in `pitch/release.yaml` and verified by `website.yml`.
* **When:** An investor on Safari/iOS or Chrome opens `https://sharbh.dev/investors/` and presses play, or downloads `.pptx` and `.pdf`.
* **Then:**
  * Same-origin `<video controls>` streams H.264/AAC `-movflags +faststart` `.mp4` with HTTP `200`, `video/mp4` MIME type, and `Accept-Ranges: bytes`.
  * WebVTT `<track kind="captions" default>` and a collapsible full transcript accompany playback; standalone `<audio controls>` offers `.m4a` and `.opus` sources.
  * Release links serve `SSHSIG`-verified `.pptx` (pixel-identical PNG slides plus editable OOXML speaker notes) and searchable `.pdf` directly from GitHub Releases.

### CUJ 5: Maintainer Updates Live Repo Metrics Without Re-Recording Audio (Wave 2)

* **Given:** Weekly `watch.yml` or a merged PR updates dossier, ADR, or paper counts in the repository.
* **When:** `website.yml` rebuilds `sharbh.dev/investors/` and the maintainer runs `cargo xtask pitch build`.
* **Then:**
  * Live counts update automatically in the web Telemetry Rail and `.pptx`/`.pdf` export (`Data Snapshot: <git_sha> (<date>)`).
  * `pitch/script.md` lint blocks volatile counts, so spoken narration remains timeless and consistent with the screen.
  * Per-slide audio clips keyed by `slide_id + script_sha256` remain valid; `ffmpeg` remuxes unchanged audio via `-c:a copy` without re-recording.

---

## Technical Plan (Architecture)

### 1. System Topology

One canonical text-first pitch source in `SharbhDev/sharbh` drives both the Wave 1 zero-JS web deck and the Wave 2 pure-Rust and `Interop` media pipeline. Submodules `shulni` and `prangri` remain independent and hold zero `pitch/` directories.

```mermaid
flowchart TD
    subgraph Source["Canonical Source (SharbhDev/sharbh)"]
        Deck["pitch/deck.yaml + pitch/script.md + pitch/README.md"]
        RelPin["pitch/release.yaml (Wave 2 pinned tag + digest)"]
        Facts["srx-docgen + srx-track + srx-research"]
        Lint["pitch check (Reg D, internal IDs, volatile counts)"]
    end

    Deck --> Lint
    Facts --> Lint
    Lint --> Site["crates/srx-site (Wave 1: zero-JS HTML/CSS)"]
    Lint --> Pitch["crates/srx-pitch (Wave 2: PNG, PDF, PPTX)"]
    Deck --> Media["cargo xtask pitch media (Interop ffmpeg)"]
    Pitch --> Media
    Media --> Release["SSHSIG GitHub Release: pitch-v0.0.1-rN"]
    RelPin --> WebCI["website.yml (--pitch-media-dir)"]
    Release --> WebCI
    Site --> WebCI
    WebCI --> Hub["sharbh.dev/investors/ (media-src self)"]
    Site --> GhPages["sharbhdev.github.io/sharbh (link-only per OQ-P2)"]

    Shulni["shulni/crates/sn-site"] --> ShulniWeb["shulni.sharbh.dev/investors/ (Act-2 bridge)"]
    Prangri["prangri/crates/pn-site"] --> PrangriWeb["prangri.sharbh.dev/investors/ (Act-2 bridge)"]
    ShulniWeb -. "Footer cross-origin link" .-> Hub
    PrangriWeb -. "Footer cross-origin link" .-> Hub
```

### 2. Wave 1 Architecture: Canonical Schema, Fact Sync, and Zero-JS Web Deck

#### Source Files Under `pitch/`

* **`pitch/deck.yaml`:** Single source of truth for slide order, archetypes, headlines, body copy, inline `epistemic_tier` labels, typed `{{facts.*}}` references, and diligence citations.
* **`pitch/script.md`:** Timeless founder narration keyed by `slide_id`. Holds architectural invariants only and contains zero volatile repository counts.
* **`pitch/README.md`:** GitHub discovery guide for investors. `routes.rs::build_doc_route_map()` maps `pitch/README.md` to `/investors/`.
* **`pitch/release.yaml` (Wave 2):** Pins the active `pitch-v<VERSION>-r<N>` release tag and its expected `PITCH-SHA256SUMS` SHA-256 digest.

#### Slide Schema (`pitch/deck.yaml`)

Each entry in `pitch/deck.yaml` follows a closed schema:

```yaml
schema_version: 1
snapshot_label: "Data Snapshot: {{facts.git_sha}} ({{facts.build_date}})"
disclaimer: "Informational thesis only — not an offer or solicitation to sell securities; pre-incorporation project."
contact_email: "investors@sharbh.dev"
slides:
  - id: "vision"
    archetype: "hero_split"
    title: "One Local-First Rust Workspace for Code Agents"
    lead: "Replace fragmented agent stacks with verified confinement."
    epistemic_tier: "product_concept" # shipped_001 | target_budget | target_model_pre_revenue | product_concept | gated_rd
    hero_visual: "assets/pitch/slide-01.svg"
    telemetry_refs:
      - "facts.version"
      - "facts.dossier_count"
      - "facts.adr_count"
    bullets:
      - "Zero cloud custody of source code or keys."
      - "Zero ambient secrets in child tool environments."
    diligence_refs:
      - label: "Concept Brief"
        href: "/docs/design/sharbh/"
    speaker_notes_ref: "vision"
```

#### Two-Zone Slide Anatomy

Every slide divides its 16:9 canvas into two fixed zones:

* **`85%` Hero Canvas:** Displays high-contrast Precision Foundry typography, crisp statements, and vector diagrams.
* **`15%` Calibrated Provenance Rail:** Displays the mandatory inline `epistemic_tier` badge (`Shipped 0.0.1`, `Target Budget`, `Target Model — Pre-Revenue`, `Product Concept`, or `Gated R&D`) plus live build-synced `telemetry_refs`. This design satisfies `P-06` (Rank 2) directly on every slide instead of hiding status inside footers.

#### Fact Sync and Compliance Linter (`crates/srx-docgen`)

* Register `"pitch"` inside `HEADER_DIRS`, `PUBLIC_DOCS`, and `STYLE_STRICT_DOCS` in `crates/srx-docgen/src/check.rs`.
* Resolve typed `{{facts.*}}` tokens (`facts.version`, `facts.dossier_count`, `facts.adr_count`, `facts.paper_count`, `facts.crate_total`, `facts.tool_crate_count`, `facts.git_sha`, `facts.build_date`) from live `srx-docgen`, `srx-track`, `srx-research`, and `dispatch.rs` scans. Because `srx:sync` scans `*.md` only, `pitch/deck.yaml` uses typed placeholder substitution during site and deck builds.
* Add three blocking lint rules:
  1. **Reg D phrase block:** Reject `SAFE`, `valuation cap`, `pre-money`, `seed round`, `invest now`, and `accredited only` on public slides and `pitch/README.md`.
  2. **Internal-ID block:** Reject raw IDs (`ADR-*`, `K-INV-*`, `P-06`, `G0`, `G2`, `G14`, `Track A`, `Track B`, `Checkpoint 0C`) outside collapsible `<details>` diligence blocks.
  3. **Volatile-count block:** Reject mutable repository counts inside `pitch/script.md`. Allowlist structural constants (`90/10`, `0 B`, `M0`–`M4`, `16:9`).

#### Zero-JS Web Deck (`sharbh.dev/investors/`)

* Render semantic `<section id="slide-NN">` cards inside a CSS `scroll-snap` container styled exclusively by `assets/pitch.css` (registered in `check_duplicate_keyframes` in `crates/srx-site/src/verify.rs`, zero inline `style=`).
* Add a pure-CSS `<input type="checkbox">` Memo/Print toggle that expands all cards for linear reading and `@media print` `16:9` PDF export (`@page { size: 16in 9in; margin: 0; }`). Do not use `display: none` radio carousels (keeps `Cmd+F` intact) or `:target` selectors (keeps Back history clean).
* Externalize slide diagrams to `/assets/pitch/slide-NN.svg` with integer `width` and `height` attributes so HTML stays well below `PAGE_GZIP_HARD_CAP` (`153_600` bytes gzip).
* Place the above-the-fold informational disclaimer directly above Slide 1.
* Wrap `investors@sharbh.dev` in `<!--email_off-->...<!--/email_off-->` across all three sites so Cloudflare Scrape Shield does not inject `email-decode.min.js`.

#### Asymmetric Hub-and-Spoke Submodules (`shulni` and `prangri`)

* Keep zero `pitch/` directories inside `shulni` and `prangri`.
* Add a self-contained `~250`-word `/investors/` bridge page in `shulni/crates/sn-site` and `prangri/crates/pn-site`.
* Link `/investors/` from the **Sharbh Trinity footer only** on all three sites. Leave the six-link top navigation bars unchanged on `shulni.sharbh.dev` and `prangri.sharbh.dev`.
* Each bridge page states the `10%` Act-2 Labs role, `ADR-0009` stop-loss gates, license boundary, zero Track A Cargo edges, `<!--email_off-->investors@sharbh.dev<!--/email_off-->`, and one direct link to `https://sharbh.dev/investors/`.
* Keep `pn-site` below its `12 MiB` total size cap (`SITE_TOTAL_HARD_CAP`). Keep `sn-site` free of `<form` elements and banned filler verbs (`utilize`, `leverage`, `ensure`).

### 3. Wave 2 Architecture: Clean-Room `crates/srx-pitch`, `Interop` Media, and Signed Release Lane

#### Pure-Rust Renderer (`crates/srx-pitch`)

* Add `crates/srx-pitch` as a standalone excluded tool crate so `crates/srx-xtask/Cargo.toml` stays at zero external dependencies.
* Register `srx-pitch` in root `Cargo.toml` `exclude`, `crates/srx-xtask/src/dispatch.rs` (`TOOL_CRATES` and `prebuilt_is_fresh`), and `.github/workflows/docs.yml` (`cargo-deny` and lint/test checks).
* Constrain `pitch/deck.yaml` to `6–8` fixed-grid `16:9` Precision Foundry archetypes driven by `brand/tokens.toml` and pinned repo-local `srx-font` TTFs.
* Write all generated artifacts strictly under `dist/pitch/` or `.srx/pitch-cache/` (never inside tracked `pitch/`).
  * **PNG frames (`1920×1080`):** Render with allowlisted `tiny-skia` (`BSD-3-Clause`), `ab_glyph` (`Apache-2.0`), and `png` (`MIT OR Apache-2.0`). Do not add `resvg`, `usvg`, or `svg2pdf` (`MPL-2.0`).
  * **Searchable PDF:** Generate with `pdf-writer` (`MIT OR Apache-2.0`), embedding PNG slide visuals plus an invisible selectable text layer and slide outline bookmarks.
  * **Deterministic `.pptx` (OOXML ZIP):** Write a minimal ~150-line ZIP writer on already-allowlisted `flate2` and `crc32fast` with fixed `1980-01-01` DOS timestamps. Embed one `1920×1080` PNG per slide (zero font clipping on investor laptops) plus editable native OOXML speaker notes sourced from `pitch/script.md`. Stamp slide metadata with `Data Snapshot: <git_sha> (<date>)`.

#### External `Interop` Media Pipeline (`cargo xtask pitch media`)

* Invoke external `ffmpeg` strictly out-of-process as an `Interop` target. Never link `ffmpeg` or `espeak-ng` into any Rust crate.
* Cache per-slide founder audio clips under `.srx/pitch-cache/audio/` keyed by `slide_id + script_sha256`. Visual or metric updates remux unchanged audio via `-c:a copy` without re-recording.
* Encode static slides as still-image `1–2 fps` variable-frame-rate H.264 (`-tune stillimage`, `yuv420p`, `-movflags +faststart`) plus `64–96 kbps` AAC. Target `2–6 MiB` total for a `4–5` minute `1080p` `.mp4` file.
* Emit standalone audio in both `.m4a` (AAC for Safari and iOS) and `.opus` (Ogg/Opus for Chromium and Firefox), plus WebVTT captions (`<track kind="captions" default>`) and a collapsible `<details>` full transcript mounted outside the slide stage.
* **Synthetic TTS Draft Guard:** Optional local `Kokoro-82M` preview renders stamp `draft: true` into the audio manifest. `cargo xtask pitch package` and release signing abort on any manifest where `draft == true`.

#### Disjoint Signed Release Lane (`pitch-v<VERSION>-r<N>`)

* Keep `VERSION` at `0.0.1`. Publish pitch media under monotonic tags (`pitch-v0.0.1-r1`, `pitch-v0.0.1-r2`, ...).
* Attach `.pptx`, `.pdf`, `.mp4`, `.m4a`, `.opus`, `.vtt`, `PITCH-SHA256SUMS`, and `PITCH-SHA256SUMS.sig` (`SSHSIG`) to each GitHub Release.
* Pin the active release tag and expected `PITCH-SHA256SUMS` SHA-256 digest in tracked `pitch/release.yaml`.
* Split `.github/workflows/website.yml` into two independent release-resolution steps: one strictly matching `^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$` for product releases and one reading `pitch/release.yaml` for `pitch-*` media releases. Verify both signatures against `.srx/allowed_signers` with `ssh-keygen -Y verify`.
* Add `--pitch-media-dir` to `crates/srx-site` (mirroring `--arcade-dir`). When omitted in local development or PR CI, `srx-site` omits `<audio>` and `<video>` tags cleanly and reports zero broken links.

#### Cloudflare Pages Transport, CSP, and Observability

* **MIME types and size guards (`crates/srx-site/src/pages_deploy.rs` and `lib.rs`):** Add MIME mappings for `.mp4` (`video/mp4`), `.webm` (`video/webm`), `.opus` (`audio/ogg; codecs=opus`), `.mp3` (`audio/mpeg`), `.m4a` (`audio/mp4`), `.vtt` (`text/vtt; charset=utf-8`), `.pdf` (`application/pdf`), and `.pptx` (`application/vnd.openxmlformats-officedocument.presentationml.presentation`). Lower `MAX_SITE_BINARY_FILE_BYTES` from `32 MiB` to `24 MiB` and add a hard `25 MiB` per-file guard in `collect_deploy_bundle()`. Keep each `.mp4` below `9 MiB` so Base64 JSON upload batches stay under `MAX_BATCH_BYTES` (`12 MiB`).
* **Scoped CSP and immutable cache (`crates/srx-site/src/routes.rs`):** Detach CSP strictly on `/investors/*` via `! Content-Security-Policy` to permit `media-src 'self'` while keeping `script-src 'none'`, `connect-src 'none'`, and `form-action 'none'`. Set `Cache-Control: public, max-age=31536000, immutable` on content-hashed `/assets/pitch/*`.
* **Verifier gates (`crates/srx-site/src/verify.rs`):** Verify the scoped `/investors/*` CSP header, register `assets/pitch.css` in `check_duplicate_keyframes`, extend `check_external_assets()` and `check_internal_links()` to inspect `<video poster="...">` and `<track src="...">`, and enforce `--pitch-media-dir` gating.
* **Clean-room asset ban (`crates/srx-xtask/src/validate.rs`):** Add `pptx`, `mp4`, `webm`, `opus`, `mp3`, and `wav` to `BANNED_EXTS` alongside existing `.pdf` checks.
* **Build manifest and post-deploy smoke checks (`crates/srx-site/src/manifest.rs` and `.github/workflows/website.yml`):** Add `pitch_release_tag`, `pitch_manifest_sha256`, `pitch_media_file_count`, and `pitch_media_total_bytes` to `build-manifest.json`. Add post-deploy `HEAD` checks asserting HTTP `200`, `media-src 'self'`, and zero `email-decode.min.js` on `/investors/`, plus HTTP `200`, `video/mp4`, and `Accept-Ranges: bytes` on `/assets/pitch/*.mp4`.

---

## Alternatives Considered

### Alternative A: Three Separate Full Pitch Decks (`sharbh`, `shulni`, and `prangri`)

* **Pros:** Each repository and website hosts a tailored deck for its own domain and technical audience.
* **Cons:** Multiplies authoring drift by three whenever counts, roadmap gates, or strategic framing change. Signals three separate startups instead of one unified `90/10` project.
* **Reason for Rejection:** Rejected by author: creates drift and entity confusion under a single-project `90/10` Trinity thesis.

### Alternative B: Commit Binary `.pptx`, Audio, and Video Directly to Git `main` or Embed External Iframes

* **Pros:** Eliminates a separate release-asset download step during site builds. YouTube or Google Slides embeds avoid hosting media bytes on Cloudflare Pages.
* **Cons:** Binary media bloats Git clone history permanently and risks GitHub's `45 MB` file limit on updates. External iframes fail `crates/srx-site/src/verify.rs`, which rejects `<iframe>`, `<embed>`, `<script>`, and external asset origins.
* **Reason for Rejection:** Rejected by author: permanent Git bloat and incompatibility with the zero-JS, zero-iframe, zero-external-origin site verifier.

### Alternative C: Publish Active Raise Terms, Valuation Caps, or SAFE Instruments Publicly

* **Pros:** Gives cold inbound investors immediate round-sizing clarity without an email reply.
* **Cons:** Publicly listing active offering terms conflicts with `0.0.1` pre-incorporation status and creates SEC Reg D Rule 502(c) general-solicitation exposure.
* **Reason for Rejection:** Rejected by author: increases securities-law exposure and misaligns with pre-incorporation `0.0.1` status.

### Alternative D: Fabricate Shipped Traction or Hide `0.0.1` Status Solely in Footers

* **Pros:** Keeps main slide canvases uncluttered by caveats.
* **Cons:** Fails a 90-second public GitHub diligence check against `VERSION 0.0.1`, violates Rank-2 `P-06` (Empiricism), and creates Rule 10b-5 misstatement risk.
* **Reason for Rejection:** Rejected by author: undermines factual diligence and violates `P-06`; replaced with inline `epistemic_tier` provenance rails on every slide.

### Alternative E: Single-Sprint Full Stack Upfront or Pure Web-Only Forever Until `M1`

* **Pros:** A single sprint delivers `.pptx`, `.pdf`, audio, and video immediately. A pure web-only deck maximizes `M1` (`Checkpoint 0C`) engineering velocity with zero new crates.
* **Cons:** A single-sprint build before `Checkpoint 0C` risks scope-sprawl optics and delays the public thesis. Pure web-only omits the requested `.pptx`, audio, and video deliverables.
* **Reason for Rejection:** Rejected by author: phased Wave 1 plus Wave 2 ships an immediate zero-JS thesis deck without stalling `M1`, while committing Wave 2 for `.pptx`, `.pdf`, audio, and video.

### Alternative F: Rename `/investors/` to `/thesis/` or Place `Investors` in Top Navigation on All Sites

* **Pros:** A `/thesis/` path lowers general-solicitation optics further. Top-nav placement raises visibility on `shulni.sharbh.dev` and `prangri.sharbh.dev`.
* **Cons:** `/thesis/` breaks investor convention for canonical URL discovery. Adding `Investors` to the six-link top navigation on `shulni` and `prangri` crowds their headers and blurs the `90/10` hierarchy.
* **Reason for Rejection:** Rejected by author: keep `/investors/` footer-linked across all three sites with an above-the-fold informational disclaimer.

### Alternative G: Native Editable OOXML DrawingML With Universal Fallback Fonts and `Typst`/Browser `Interop`

* **Pros:** Keeps slide text directly editable inside PowerPoint and delegates `.pdf` and PNG frame rendering to external tools.
* **Cons:** Text boxes built around `Sharbh Nerd Font` or fallback fonts (`Helvetica`/`Arial`) shift metrics and clip across macOS, Windows, and Google Slides viewers. Requires heavier external layout toolchains in CI.
* **Reason for Rejection:** Rejected by author: pure-Rust `tiny-skia`, `ab_glyph`, `png`, `pdf-writer`, and `flate2`/`crc32fast` PNG-per-slide `.pptx` with editable OOXML speaker notes gives deterministic cross-viewer fidelity with zero `MPL-2.0` dependencies.

### Alternative H: Publish Explicitly Badged Synthetic `Kokoro-82M` TTS Releases Before Founder Recording

* **Pros:** Enables narrated audio and video immediately on day one without founder recording time.
* **Cons:** Synthetic narration lowers trust with pre-seed technical angels compared with authentic founder voice.
* **Reason for Rejection:** Rejected by author: keep `Kokoro-82M` strictly `draft: true` for local previews only, and block release signing until founder-recorded audio lands.

---

## Detailed Implementation Plan

All changes split cleanly into **Wave 1** (immediate, zero new crates) and **Wave 2** (standalone `crates/srx-pitch`, `Interop` media pipeline, and signed release lane). No implementation code appears below; each entry lists exact file scope, contract, and verification steps.

### Wave 1 Target Files (Create / Modify)

#### 1. `design/venture.md`, `design/business.md`, `design/portal.md`, `design/README.md`, and `README.md` (Modify)
* **Type / Scope:** Strategic documentation reconciliation (`SharbhDev/sharbh`).
* **Proposed Changes:**
  * Update `design/venture.md` to remove the `M0` Non-Goal against pitch decks, reconcile optional aligned angel conversations with the default-alive posture, and fix the standalone tool-crate count (`7` -> `8`, matching `dispatch.rs`).
  * Update `design/business.md` to note pre-incorporation ownership at `0.0.1` (operating entity forms upon Pilot `#1` LOI or financing), link `./pitch.md`, and update the `Five-Document Scope Split` to `Six-Document Scope Split`.
  * Update `design/portal.md` to document `/investors/`, the route-scoped `media-src 'self'` exception, the `<= 18 MiB` web-media budget, and synced dossier/ADR/paper counts.
  * Register `./pitch.md` in `design/README.md` (satisfying `DESIGN_INDEX_MISSING`) and link `pitch/README.md` from root `README.md`.

#### 2. `pitch/README.md`, `pitch/deck.yaml`, and `pitch/script.md` (Create)
* **Type / Scope:** Canonical text-first pitch source (`SharbhDev/sharbh`).
* **Proposed Changes:**
  * Create `pitch/README.md` with ASD-STE100 header, `0.0.1` pre-incorporation notice, above-the-fold informational disclaimer, link to `https://sharbh.dev/investors/`, and plain-text `investors@sharbh.dev`.
  * Create `pitch/deck.yaml` using the closed `schema_version: 1` slide schema from Technical Plan §2, covering `6–8` fixed-grid Precision Foundry archetypes, `epistemic_tier` badges, typed `{{facts.*}}` references, external SVG visual refs, and collapsible `diligence_refs`.
  * Create `pitch/script.md` holding timeless founder narration keyed by `slide_id`, with zero volatile repository counts.

#### 3. `crates/srx-docgen/src/check.rs` and `crates/srx-docgen/tests/docgen.rs` (Modify)
* **Type / Scope:** Documentation sync and investor-compliance linter.
* **Proposed Changes:**
  * Add `"pitch"` to `HEADER_DIRS`, `PUBLIC_DOCS` (`pitch/README.md`), and `STYLE_STRICT_DOCS` (`pitch/README.md`).
  * Add typed `{{facts.*}}` placeholder validation for `pitch/deck.yaml` against `RepoFacts`.
  * Add three blocking checks with unit tests (pass and fail cases): (a) Reg D solicitation phrase block (`SAFE`, `valuation cap`, `pre-money`, `seed round`, `invest now`, `accredited only`), (b) unexpanded internal-ID block (`ADR-*`, `K-INV-*`, `P-06`, `G0`, `G2`, `G14`, `Track A`, `Track B`, `Checkpoint 0C`) outside `diligence_refs` blocks, and (c) volatile-count block on `pitch/script.md` (allowlisting structural constants `90/10`, `0 B`, `M0`–`M4`, `16:9`).

#### 4. `crates/srx-site/src/routes.rs`, `crates/srx-site/src/theme.rs`, and `crates/srx-site/src/verify.rs` (Modify — Wave 1)
* **Type / Scope:** Zero-JS `sharbh.dev/investors/` page, slide CSS, and verifier checks.
* **Proposed Changes:**
  * Add `pitch/README.md -> /investors/` inside `build_doc_route_map()` (`routes.rs`).
  * Emit `/investors/index.html` from `pitch/deck.yaml` + live `SiteData` (`0 B` JS, `0 B` WASM): above-the-fold disclaimer, semantic `<section id="slide-NN">` cards inside CSS `scroll-snap`, pure-CSS `<input type="checkbox">` Memo/Print toggle, `@media print` `16:9` layout, two-zone `85% / 15%` inline `epistemic_tier` rail, collapsible `<details>` diligence refs, and `<!--email_off-->investors@sharbh.dev<!--/email_off-->`.
  * Add `Investors` to the Sharbh Trinity footer on `sharbh.dev`. Emit `assets/pitch.css` and externalize slide diagrams to `assets/pitch/slide-NN.svg` with integer `width` and `height` attributes.
  * Emit either no `/investors/` route or a one-paragraph static link stub on `gh-pages` per `OQ-P2`.
  * Register `assets/pitch.css` in `check_duplicate_keyframes` (`verify.rs`). Add verifier tests checking `0` `<script>`, `0` inline `style=`, `0` unguarded emails, and HTML size below `PAGE_GZIP_HARD_CAP` (`153_600` bytes gzip).

#### 5. `crates/srx-xtask/src/validate.rs` (Modify — Wave 1)
* **Type / Scope:** Repository binary-asset guard.
* **Proposed Changes:**
  * Extend `BANNED_EXTS` inside `check_cleanroom_assets()` from `["pdf", "ttf", "otf", "woff", "woff2"]` to include `"pptx"`, `"mp4"`, `"webm"`, `"opus"`, `"mp3"`, and `"wav"`.
  * Keep `SKIP_DIRS` unchanged so local outputs under `dist/pitch/` and `.srx/pitch-cache/` pass validation.

#### 6. `shulni/` and `prangri/` Upstream PRs Plus Submodule Pointer Bump (Modify — Wave 1)
* **Type / Scope:** Independent upstream commits in `SharbhDev/shulni` and `SharbhDev/prangri`, then pointer updates in `SharbhDev/sharbh`.
* **Proposed Changes:**
  * `shulni/crates/sn-site/src/routes.rs`, `shulni/README.md`, and `shulni/.github/workflows/ci.yml`: Add a self-contained `~250`-word `/investors/` Act-2 Labs bridge page (linked from the Sharbh Trinity footer only, zero `<form`, zero banned filler verbs, `<!--email_off-->investors@sharbh.dev<!--/email_off-->`, link to `https://sharbh.dev/investors/`). Add `/investors/` to `ci.yml` hardcoded route smoke-test arrays (`L278`, `L399`). Add a link inside `shulni/README.md` with zero `shulni/pitch/` folder.
  * `prangri/crates/pn-site/src/prangri/routes.rs`, `prangri/README.md`, and `prangri/.github/workflows/ci.yml`: Add a matching self-contained `~250`-word `/investors/` Act-2 Labs bridge page (footer-linked only, `<!--email_off-->`, link to `https://sharbh.dev/investors/`). Keep total site output below `SITE_TOTAL_HARD_CAP` (`12 MiB`). Add `/investors/` to `ci.yml` route smoke-test arrays (`L514`, `L587`). Add a link inside `prangri/README.md` with zero `prangri/pitch/` folder.
  * Bump `shulni` and `prangri` submodule pointers in `SharbhDev/sharbh` after upstream CI passes.

#### 7. `.github/workflows/website.yml` and `.github/workflows/pages.yml` (Modify — Wave 1)
* **Type / Scope:** Path-trigger updates.
* **Proposed Changes:**
  * Add `"pitch/**"` to `on.push.paths` in `website.yml` (and in `pages.yml` only if `OQ-P2` chooses the link stub).

---

### Wave 2 Target Files (Create / Modify)

#### 8. `crates/srx-pitch/` (Create — Standalone Excluded Tool Crate)
* **Type / Scope:** Pure-Rust deck renderer (`Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/schema.rs`, `src/render.rs`, `src/pdf.rs`, `src/pptx.rs`, `src/media.rs`, `tests/`).
* **Proposed Changes:**
  * Use strictly allowlisted crates only: `tiny-skia` (`BSD-3-Clause`), `ab_glyph` (`Apache-2.0`), `png` (`MIT OR Apache-2.0`), `pdf-writer` (`MIT OR Apache-2.0`), `flate2`, and `crc32fast`. Zero `MPL-2.0`, `GPL`, or `LGPL` dependencies.
  * Reuse internal `srx-docgen`, `srx-track`, and `srx-research` libraries for `{{facts.*}}` loading and SHA-256 hashing.
  * Implement `srx-pitch build` (emits `1920×1080` PNGs, searchable `.pdf`, and deterministic ZIP `.pptx` with fixed `1980-01-01` timestamps and editable OOXML speaker notes into `dist/pitch/`).
  * Implement `srx-pitch media` (invokes external `Interop` `ffmpeg` out-of-process; caches audio under `.srx/pitch-cache/audio/` keyed by `slide_id + script_sha256`; remuxes unchanged audio via `-c:a copy`; encodes `1–2 fps` H.264/AAC `-movflags +faststart` `.mp4` targeting `2–6 MiB`, plus `.m4a`, `.opus`, and WebVTT captions).
  * Implement `srx-pitch package` (emits `PITCH-SHA256SUMS`; refuses any audio manifest where `draft == true` so synthetic `Kokoro-82M` previews cannot ship publicly).

#### 9. `Cargo.toml`, `crates/srx-xtask/src/dispatch.rs`, and `.github/workflows/docs.yml` (Modify — Wave 2)
* **Type / Scope:** Workspace exclusion and tool dispatch (zero external deps added to `crates/srx-xtask/Cargo.toml`).
* **Proposed Changes:**
  * Add `"crates/srx-pitch"` to root `Cargo.toml` `exclude`.
  * Register `("srx-pitch", "crates/srx-pitch")` inside `TOOL_CRATES` and `prebuilt_is_fresh` in `crates/srx-xtask/src/dispatch.rs`; route `cargo xtask pitch {check,build,media,package}` to `srx-pitch`.
  * Add `crates/srx-pitch/Cargo.toml` to `cargo-deny`, `cargo fmt`, `clippy`, and `cargo test` jobs in `.github/workflows/docs.yml`.

#### 10. `pitch/release.yaml` (Create — Wave 2)
* **Type / Scope:** Pinned signed pitch release manifest (`SharbhDev/sharbh`).
* **Proposed Changes:**
  * Record `tag: "pitch-v0.0.1-r1"` and `sha256sums_digest: "<64-hex>"` after the first founder-recorded media release publishes.

#### 11. `crates/srx-site/src/cli.rs`, `lib.rs`, `pages_deploy.rs`, `routes.rs`, `verify.rs`, and `manifest.rs` (Modify — Wave 2)
* **Type / Scope:** Media transport, CSP, verification, and SRE manifest fields.
* **Proposed Changes:**
  * `cli.rs`: Add `--pitch-media-dir <PATH>` to `BuildOptions` and `CheckOptions` (mirroring `--arcade-dir`). Omit `<audio>` and `<video>` tags cleanly when unset.
  * `lib.rs`: Lower `MAX_SITE_BINARY_FILE_BYTES` from `32 MiB` to `24 MiB` (below Cloudflare Pages' `25 MiB` cap).
  * `pages_deploy.rs`: Add MIME types for `.mp4`, `.webm`, `.opus`, `.mp3`, `.m4a`, `.vtt`, `.pdf`, and `.pptx` in `content_type_for_path()`. Enforce a hard `25 MiB` per-file guard in `collect_deploy_bundle()` and document the `12 MiB` Base64 JSON batch constraint (`~9 MiB` raw asset ceiling).
  * `routes.rs`: Add route-scoped `/investors/*` `! Content-Security-Policy` detach allowing `media-src 'self'` (keeping `script-src 'none'`, `connect-src 'none'`, `form-action 'none'`). Add `Cache-Control: public, max-age=31536000, immutable` on `/assets/pitch/*`. Mount `<video controls>`, `<track kind="captions" default>`, `<audio controls>` (`.m4a` + `.opus`), and collapsible full transcript outside the slide stage when `--pitch-media-dir` is supplied.
  * `verify.rs`: Verify the scoped `/investors/*` CSP header inside `verify_website_headers()`, extend `check_external_assets()` and `check_internal_links()` to inspect `<video poster="...">` and `<track src="...">`, and enforce `--pitch-media-dir` gating.
  * `manifest.rs`: Extend `BuildManifest` (`build-manifest.json`) with `pitch_release_tag`, `pitch_manifest_sha256`, `pitch_media_file_count`, and `pitch_media_total_bytes`.

#### 12. `.github/workflows/website.yml` (Modify — Wave 2)
* **Type / Scope:** Disjoint release resolution and post-deploy smoke checks.
* **Proposed Changes:**
  * Add `"crates/srx-pitch/**"` to `on.push.paths`.
  * Split release resolution into two steps: (a) product release matching `^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$` (ignoring `pitch-*` tags in `gh release list`), and (b) pitch release pinned via `pitch/release.yaml`, downloaded with `PITCH-SHA256SUMS` and `PITCH-SHA256SUMS.sig`, verified with `ssh-keygen -Y verify -f .srx/allowed_signers`, and passed via `--pitch-media-dir`.
  * Add post-deploy `HEAD` smoke checks asserting HTTP `200`, `media-src 'self'`, and zero `email-decode.min.js` on `/investors/`, plus HTTP `200`, `video/mp4`, and `Accept-Ranges: bytes` on `/assets/pitch/*.mp4`.

### Verification Plan

* **Wave 1 Checks:**
  * `cargo xtask docs check` (confirms `HEADER_DIRS`, `DESIGN_INDEX_MISSING`, `{{facts.*}}` sync, Reg D phrase lint, internal-ID lint, and volatile-count lint).
  * `cargo xtask validate` (confirms `BANNED_EXTS` rejects `.pdf`, `.pptx`, `.mp4`, `.webm`, `.opus`, `.mp3`, `.wav` outside `SKIP_DIRS`).
  * `cargo test --manifest-path crates/srx-docgen/Cargo.toml` and `cargo test --manifest-path crates/srx-site/Cargo.toml`.
  * `cargo xtask site check --verify-target gh-pages --verify-target website` (confirms `0 B` JS, `<= 150 KiB` gzip `/investors/`, valid internal links, and `<!--email_off-->`).
  * Upstream submodule checks in `shulni` and `prangri` (`ci.yml` route arrays, `pn-site` `< 12 MiB` total cap, `sn-site` zero `<form` and filler verbs).
* **Wave 2 Checks:**
  * `cargo deny check licenses bans sources` on `crates/srx-pitch/Cargo.toml` (confirms zero `MPL-2.0`, `GPL`, or `LGPL` crates).
  * `cargo test --manifest-path crates/srx-pitch/Cargo.toml` (deterministic `.pptx` SHA-256 across two runs, `draft: true` TTS publish rejection, `script_sha256` audio cache hit, speaker-notes XML validity).
  * `cargo xtask pitch build` and `cargo xtask pitch media` (verifies `1920×1080` PNGs, searchable `.pdf`, `.pptx`, `.mp4 <= 9 MiB` with `-movflags +faststart`, `.m4a`, `.opus`, and WebVTT captions).
  * Live post-deploy smoke checks in `website.yml` (`HEAD` HTTP `200`, `Content-Security-Policy` includes `media-src 'self'`, `Content-Type: video/mp4`, `Accept-Ranges: bytes`, and zero `email-decode.min.js`).

---

## Research Evidence Base

Relation legend: `adopt` = use mechanism directly; `baseline` = classical reference standard; `counter` = empirical limit informing stop-loss framing.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds the Act-1 deterministic policy confinement thesis pitched to pre-seed angels and CISOs. |
| Debenedetti et al., *Defeating Prompt Injections by Design (CaMeL)* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds the capability-isolation narrative that separates Sharbh from prompt-only agent wrappers. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Grounds fail-closed `0 B` JS static-site boundaries, scoped `media-src 'self'` CSP, and `SSHSIG`-verified release pipelines. |
| Cassano et al., *MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation* (IEEE TSE 2023), [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | `counter` | [agents](../research/agents.md) | Grounds the `90/10` Trinity priority split and public `ADR-0009` stop-loss disclosure on Act-2 `Shulni` and `Prangri` bridge pages. |

---

*Drafted with EGM*
