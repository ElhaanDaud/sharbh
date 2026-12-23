# Sharbh, Shulni, and Prangri Sovereignty: Hostile-Takeover and Copyright-Claim Defense

* **Author:** Sarvex ☠ Jatasra (sarvex.jatasra@gmail.com)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [Icon System](./icons.md) | [Dedicated Platforms](./platforms.md) | [Two-Track Architecture](./shulini.md) | [Core Principles](../principles/README.md) | [P-01 Clean-Room](../principles/cleanroom.md) | [P-05 Provenance](../principles/provenance.md) | [ADR Index](../adr/README.md) | [Governance](../GOVERNANCE.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document specifies a four-layer defense against hostile takeovers and copyright claims across three public Trinity repositories: `SharbhDev/sharbh` (Track A Rust ADE), `SharbhDev/shulni` (`Shulini` `.sn` language), and `SharbhDev/prangri` (`Pratyangira` GUI wing). It also defines the boundary with the opt-in sibling open-source repositories (`SharbhDev/sharbh-hub`, `SharbhDev/sharbh-gateway` per `ADR-0014`) and the one-way wall against commercial `SharbhDev/sharbh-enterprise` (per `design/business.md`).

The defense uses four coordinated layers:

1. **Core license switch:** Move core code in `sharbh`, `shulni`, and `prangri` from sole `MIT` to sole `Apache-2.0` while single-author at `0.0.1`. License `Shulni`'s linked runtime (`sn-base`) under `Apache-2.0 WITH LLVM-exception`. This adds explicit patent grant, Section 3 patent retaliation, Section 5 inbound symmetry, and Section 6 trademark exclusion inside `P-01`.
2. **DCO-only IP and anti-capture custody:** Accept contributions only under `DCO` 1.1 (`Signed-off-by:`, zero relicensing CLA) so no acquirer or board can relicense closed-source. Hold trademarks, domains, org ownership, and release keys under two-tier solo hardware custody at `0.0.1`, then move them to a Steward-Owned Purpose Trust or Golden-Share vehicle at `v0.1.0` GA, separate from commercial `sharbh-enterprise`.
3. **Strict two-room clean-room and Zone 1 / Zone 2 provenance wall:** Remove rival submodules (`zed`, `opencode`, `orca`, `rscode`), classify every file as Zone 1 (clean-room) or Zone 2 (attributed permissive upstream), block corporate commit emails, enforce SSH signatures and `REUSE 3.3` / `SPDX` headers, and confine AI-assisted code to spec-only Room B inputs checked against a one-way negative hash index.
4. **Governance and CI supply-chain gates:** Enforce server-side GitHub Organization Rulesets, pinned-SHA reusable workflows in `SharbhDev/.github`, OIDC Trusted Publishing on `crates.io`, strict `CODEOWNERS` locks, and bans on opaque binary test fixtures.

### Document Scope Split

| Document / Location | Single-Source Scope |
| :--- | :--- |
| `design/sovereignty.md` (this doc) | Technical, governance, clean-room, provenance, and custody defense architecture across `sharbh`, `shulni`, and `prangri`. |
| [design/business.md](./business.md) | Commercial strategy, pricing, four-tier boundary, and one-way `sharbh-enterprise` separation. |
| `adr/0015-licensing.md` or `adr/0016-licensing.md` (`OQ-S2`) | Normative `MIT` to `Apache-2.0` cutover, `sn-base` `LLVM-exception`, DCO-only policy, `P-01` amendment, and submodule eviction. |
| Root legal files (`LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `GOVERNANCE.md`, `REUSE.toml`) | Verbatim legal terms, §4(d) attribution notices, §6 trademark rules, and repo-level governance. |
| `SharbhDev/.github` | Org-level reusable pinned-SHA provenance workflows, community defaults, and Organization Rulesets. |
| Offline encrypted custody vault (outside Git) | Hardware token serials, Shamir custodian details, and break-glass registrar or `crates.io` procedures. |

**Legal Scope Note:** This document specifies technical, governance, trademark-policy, and clean-room controls. It is not formal legal advice. Trademark filings, employer IP waivers, and entity charters require review by qualified counsel in the applicable jurisdictions.

---

## The Problem

Live audit of `origin/main` (`c77a6ef2`) and local repository state identifies six active exposures that defeat hostile-takeover and copyright defense today:

1. **Employer PIIA and identity leak:** Two pushed unsigned founding commits on `origin/main` carry `sarvex@ethara.ai`: `25aefaa0` (`Initial Commit`) and `adb75978` (`First Draft`). Local unpushed `HEAD` `ff8a9fa7` (`Added Zed`) also carries `sarvex@ethara.ai`. Local email hooks cannot cure employer PIIA claims, and covert public history rewrites risk discovery spoliation.
2. **Active clean-room and `Apache-2.0` §4(b) breaches:** `origin/main:.gitmodules` mounts four rival repositories (`rscode`, `opencode`, `orca`, `zed`), and `zed/` (`GPL-3.0`) sits checked out locally. `vendor/gpui_platform_apple` and `vendor/zed-font-kit` omit `Apache-2.0` §4(b) change notices, retain `publish = true`, and rely on `[patch.crates-io]` (`Cargo.toml:142-144`). Cargo ignores `[patch.crates-io]` on `crates.io` publish, which re-injects `MPL-2.0` `cbindgen` and `option-ext`. `crates/srx-editor/src/{diff,tokens}.rs` lack upstream attribution despite `NOTICE:16-25` recording `rscode` adaptations.
3. **Permissive license and compiler-runtime gap:** Sole `MIT` omits an explicit patent grant, `Apache-2.0` §3 patent retaliation, §5 inbound symmetry, and §6 trademark exclusion. `design/business.md` notes this same patent-grant gap blocks regulated buyers. Conversely, sole `Apache-2.0` on `Shulni`'s linked runtime (`sn-base`) would force every user-compiled Shulni binary to redistribute `NOTICE`.
4. **Trademark collision, deity-name barriers, and uncopyrightable AI art:** Juniper Networks owns global Nice Class 9 and 42 marks on `SRX` for security and networking software. That overlaps `srx-sandbox`, `srx-relay`, and `srx-policy`. Direct Hindu deity references (`Sharabheshwara`, `Shulini`, `Pratyangira`) trigger India Trade Marks Act §9(2)(b) objections. AI-generated raster JPEGs in `brand/` hold zero US copyright. Older docs and `brand/DESIGN.md` still carry stale `prx` references despite `AGENTS.md` and `ADR-0009` banning the `prx` prefix.
5. **Capture-prone custody and solo bus-factor:** A 100% founder-owned LLC operating agreement can be changed unilaterally by an owner, acquirer, or bankruptcy trustee. Solo `@sarvex` ownership mixes daily commit keys with org, DNS, and `crates.io` root custody. It lacks structural separation between OSS brand stewardship and commercial `sharbh-enterprise`, and sets zero XZ-style locks on `CODEOWNERS` or binary test fixtures.
6. **CI, hook, and release supply-chain blind spots:** `deny.toml` sets `all-features = false`, so CI skips `gpui`, `vendor/*`, `llguidance`, `rustls`, and `webpki-roots`. `ci.yml:412` sets `continue-on-error: true` on Track B checks. Every workflow uses mutable GitHub Action tags and enforces zero server-side DCO, signature, email, or `SPDX` checks. `release.yml` exposes static `CARGO_REGISTRY_TOKEN` with `workflow_dispatch` `publish_registries: true`, swallows `cargo publish` errors with `|| echo "WARNING"`, omits a protected `release` Environment, and commits bot updates using `sarvex.jatasra@gmail.com`. `validate.rs:641-645` fails open if `.srx/allowed_signers` vanishes. `srx-flow/src/guard.rs:8,242` hardcodes `sarvex.jatasra@gmail.com` and blocks external contributors. `srx-flow/src/queue.rs:949-951` omits `-s` (`Signed-off-by:`) and prints `git push origin refs/heads/refinery/verified:main`.

---

## Goals

* **License cutover and runtime exception:** Migrate `sharbh`, `shulni`, and `prangri` (manifests, packagers, `srx-site`, validators, docs, and agent rules) to sole `Apache-2.0`. License `Shulni` `sn-base` under `Apache-2.0 WITH LLVM-exception`.
* **DCO-only anti-relicensing and two-entity anti-capture custody:** Require verbatim `DCO` 1.1 (`Signed-off-by:`) with zero relicensing CLA. Run two-tier solo hardware custody at `0.0.1`: 1-of-1 hot FIDO2 key for daily commits plus 2-of-3 cold root keys or SLIP-0039 shards across three physical spaces. Require `>= 180d` inactivity, multi-channel liveness checks, legal proof, and a 30d founder veto for succession. Defer entity incorporation and global filings to `v0.1.0` GA under a Steward-Owned Purpose Trust or Golden-Share vehicle separate from `sharbh-enterprise`.
* **Strict two-room clean-room and Zone 1 / Zone 2 provenance:** Evict `zed`, `opencode`, `orca`, and `rscode` from `.gitmodules` and workspace state. Switch public `shulni` and `prangri` entries in `.gitmodules` to HTTPS URLs and enforce a `SharbhDev/{shulni,prangri}`-only submodule allowlist. Tag every file as Zone 1 (clean-room) or Zone 2 (attributed permissive upstream). Add `Apache-2.0` §4(b) change notices to modified `vendor/` and adapted `srx-editor` files, eliminate `[patch.crates-io]` before `0.1.0` publish, and check clean-room diffs against an out-of-band one-way negative hash index.
* **Trademark, naming, and brand IP hygiene:** Publish `TRADEMARKS.md` with an `Apache-2.0` §6 carve-out, nominative-use rules, and mandatory fork renaming. Keep `srx` strictly as a technical CLI and crate prefix pending Juniper clearance. Anchor trademark filings on coined marks (`Sharbh`, `Shulni`, `Prangri`) plus human-authored geometric SVGs (`mark.svg`, `shulni-mark.svg`, `prangri-mark.svg`). Retire `prx` across `brand/`, `README.md`, and `srx-site`.
* **Identity remediation and provenance gates:** Discard unpushed local `ff8a9fa7` via `git reset --hard origin/main`. Keep pushed `25aefaa0` and `adb75978` intact to avoid spoliation, with a formal provenance note and tracked employer IP waiver requirement. Block corporate domains (`@ethara.ai`) in `.githooks/` and CI. Allow `users.noreply.github.com` under DCO, exempt verified `dependabot[bot]` PRs, and require local maintainer SSH-signed merges on `main` (zero `web-flow`). Confine unsigned Refinery worker commits to `refs/refinery/staging/*`. Enforce `REUSE 3.3` (`SPDX` headers plus `REUSE.toml`, covering `.sn` until `srx-sn fmt` preserves leading comments).
* **Zero-bypass CI and release supply chain:** Centralize pinned-SHA reusable provenance workflows in `SharbhDev/.github` and bind them with GitHub Organization Rulesets. Make `check_allowed_signers` fail closed. Audit optional Cargo features (`--all-features`) and `app/pubspec.lock`. Switch `release.yml` to `crates.io` Trusted Publishing (OIDC) with a protected `release` Environment and `SharbhDev/*` taps. Lock high-risk paths in `CODEOWNERS` and ban opaque binary test fixtures.

---

## Non-Goals

* Do not treat this design as formal legal advice or counsel sign-off. Trademark filings, employer waivers, and trust charters require qualified legal counsel.
* Do not incorporate a legal entity or spend `\$15k–\$100k+` on multi-class global trademark filings before `v0.1.0` GA.
* Do not adopt a relicensing CLA, copyright assignment, or copyleft (`GPL`/`AGPL`) core license.
* Do not covertly rewrite pushed public history (`25aefaa0`, `adb75978`) or force-push `main`.
* Do not add `.sh`, `.bash`, or `.ps1` scripts under `scripts/` or `benches/`. Local automation stays pure Rust in `cargo xtask`.
* Do not commit private keys, hardware token serials, custodian PII, or break-glass recovery runbooks to Git.
* Do not squat empty placeholder crate names on `crates.io`.
* Do not add a new `P-16` Rank 1 principle (`PRINCIPLE_RANK_ORDER` forbids it). Amend `P-01` and cross-reference `P-05`.

---

## Open Questions

* **`OQ-S1` (Wing Repo History Audit):** Run `git log --all --format='%H %ae %ce %G? %s'` across public `SharbhDev/shulni` and `SharbhDev/prangri` (currently unpopulated locally). Confirm zero corporate emails or unsigned commits exist before the `Apache-2.0` cutover.
* **`OQ-S2` (ADR Numbering Coordination):** `origin/main` already accepts `ADR-0001` through `ADR-0014`, and `design/business.md` reserves `ADR-0015` for enterprise seams. Confirm whether the licensing and sovereignty ADR claims `adr/0015-licensing.md` (moving business seams to `ADR-0016`) or `adr/0016-licensing.md`.
* **`OQ-S3` (Counsel Clearance Track):** Complete jurisdiction-specific legal review for three items: (a) written employer IP carve-out or waiver covering `25aefaa0` and `adb75978`, (b) `SRX` clearance against Juniper Networks plus India Trade Marks Act §9(2)(b) screening, and (c) `v0.1.0` Steward-Owned Purpose Trust or Golden-Share charter text.
* **`OQ-S4` (`[patch.crates-io]` Pre-`0.1.0` Exit Path):** Choose how to retire `Cargo.toml:142-144` `[patch.crates-io]` for `gpui_platform_apple` and `zed-font-kit`: upstream the `cbindgen`/`option-ext` removals, publish renamed permissive `srx-*` forks with §4(b) notices, or replace desktop `gpui` via `StranglerSeam`.
* **`OQ-S5` (Sibling Platform Repo Cutover):** Confirm whether opt-in sibling repositories `SharbhDev/sharbh-hub` and `SharbhDev/sharbh-gateway` (`ADR-0014`, currently labeled `MIT` in `design/business.md` and `design/platforms.md`) migrate to sole `Apache-2.0` in the same cutover wave as `sharbh`, `shulni`, and `prangri`.

---

## Critical User Journeys (CUJs)

### CUJ 1: External Contributor Submits a First PR Under DCO and REUSE

* **Given:** An external contributor forks `SharbhDev/sharbh` and configures a personal or `users.noreply.github.com` email with SSH or GPG signing.
* **When:** The contributor runs `cargo xtask install-hooks`, adds a new authored `.rs` file with `SPDX-License-Identifier: Apache-2.0`, commits with `git commit -S -s`, and opens a pull request.
* **Then:** Local `guard.rs` permits the non-founder, non-corporate email; `.githooks/commit-msg` verifies `Signed-off-by:`; reusable CI checks DCO, email denylist, signature validity via GitHub API, and `REUSE 3.3` coverage; and a maintainer lands the change onto `main` with a local SSH-signed merge (zero `web-flow`).

### CUJ 2: Hostile Fork or Acquirer Attempts Closed-Source Relicensing or Brand Hijacking

* **Given:** An external company forks `sharbh`, `shulni`, or `prangri`, attempts to relicense contributor code closed-source, and ships binaries branded as "Official Sharbh" with stripped `NOTICE` text.
* **When:** The company distributes modified binaries without renaming marks or preserving `NOTICE` §4(d).
* **Then:** DCO-only ownership blocks any unilateral relicensing claim across contributor commits; `Apache-2.0` §6 plus `TRADEMARKS.md` grant the steward entity immediate trademark enforcement standing; and §4(d) violation terminates license compliance for the stripped distribution.

### CUJ 3: Rival or Patent Holder Brings an Inbound Copyright or Patent Claim

* **Given:** A rival alleges copied code from a `Disqualified` repo or files a patent infringement claim against `SharbhDev/sharbh`.
* **When:** Maintainers or counsel inspect provenance evidence and invoke the repository license.
* **Then:** Zone 1 / Zone 2 manifests, negative-hash clean-room receipts, evicted `.gitmodules` history, and human-authored SVG records prove zero rival source access; Zone 2 files carry complete `Apache-2.0` §4(b) notices; and `Apache-2.0` §3 automatically terminates the claimant's patent license upon litigation.

### CUJ 4: Refinery Parallel Workers and Maintainer Promote a Verified Wave to `main`

* **Given:** Ten unattended Refinery worker sessions run in isolated worktrees with zero private signing keys on disk.
* **When:** Workers finish tasks and Refinery runs wave verification before human promotion.
* **Then:** Unsigned worker commits stay strictly inside ephemeral `refs/refinery/staging/*` (never pushed to `main`); the maintainer reviews the verified `tree_oid` and signs one atomic wave commit (`-S -s`) carrying `Signed-off-by:` and `Refinery-Attestation: sha256:<digest>`; and `origin/main` preserves an unbroken chain of human-signed, email-clean commits.

### CUJ 5: Release Engineer Publishes via OIDC or Executes Break-Glass Custody Recovery

* **Given:** A signed `v0.1.0` tag triggers `.github/workflows/release.yml` (or the founder loses access to the hot FIDO2 key).
* **When:** Release CI runs inside the protected `release` Environment, or cold custodians execute recovery.
* **Then:** `release.yml` publishes via `crates.io` Trusted Publishing (OIDC) with zero static `CARGO_REGISTRY_TOKEN`, fails loudly on publish errors, and updates `SharbhDev/*` taps using a dedicated bot email; hot-key theft cannot alter Org Rulesets, DNS, or `crates.io` root ownership; and cold succession requires 2-of-3 cold shards plus `>= 180d` inactivity, multi-channel liveness checks, legal proof, and a 30d founder veto window.

---

## Technical Plan (Architecture)

The defense architecture enforces four coupled technical and governance layers across `SharbhDev/sharbh`, `SharbhDev/shulni`, and `SharbhDev/prangri`. Every control runs either in pure Rust (`cargo xtask`, `srx-flow`, `srx-docgen`) or via standard GitHub and open-specification mechanisms (`REUSE 3.3`, `DCO 1.1`, `cargo-deny`, GitHub Organization Rulesets, and OIDC Trusted Publishing).

```mermaid
flowchart TD
    subgraph RoomA["Room A (External Study Sandbox)"]
        Rivals["Rival Repos (Evicted from SharbhDev)"] --> Refresh["design-refresh in Read-Only Sandbox"]
        Refresh --> SpecsOut["ASD-STE100 Specs (No Code or Prompts)"]
        Refresh --> NegHash["One-Way Negative Hash Index (Out-of-Band)"]
    end

    subgraph RoomB["Room B (SharbhDev Trinity Repos)"]
        SpecsOut --> Dev["Human and AI Authoring (Spec-Only)"]
        Dev --> ZoneSplit["Zone 1 (Clean-Room) / Zone 2 (Attributed Permissive)"]
        ZoneSplit --> LocalGates["Local Hooks (.githooks + cargo xtask + srx-flow)"]
    end

    NegHash --> CleanCheck["cargo xtask cleanroom check"]
    LocalGates --> CleanCheck
    CleanCheck --> OrgCI["SharbhDev/.github Reusable CI (Pinned SHAs)"]
    OrgCI --> Ruleset["Org Rulesets + CODEOWNERS + Human SSH Merge"]
    Ruleset --> Main["origin/main (Unbroken Signed Apache-2.0 Chain)"]
    Main --> Release["OIDC Trusted Publishing + Protected release Env"]
    Release --> Steward["v0.1.0 Steward Entity (Trademarks + Root Keys)"]
    Main -. "One-Way Dep (Zero Backflow)" .-> Ent["sharbh-enterprise (Separate Commercial Entity)"]
```

### 1. Layer 1: License Architecture, Runtime Exception, and `REUSE 3.3`

#### 1.1 Core License and `Shulni` Runtime Split
* **Core repositories (`sharbh`, `shulni`, `prangri`):** Switch all core Rust crates, tools, and UI code from sole `MIT` to sole `Apache-2.0` while single-author at `0.0.1`. This prevents licensees from choosing `MIT` to bypass `Apache-2.0` §3 (patent retaliation), §4(d) (`NOTICE` retention), §5 (inbound equals outbound), or §6 (trademark exclusion).
* **`Shulni` linked runtime (`sn-base`):** License `sn-base` under `Apache-2.0 WITH LLVM-exception` (already permitted in `deny.toml`). User-compiled `Shulni` binaries do not inherit `NOTICE` redistribution obligations.
* **Commercial boundary:** `SharbhDev/sharbh-enterprise` consumes versioned OSS crates one-way with `NOTICE` attribution (per `design/business.md`). Zero commercial code, entitlement checks, or proprietary dependencies enter the OSS repositories.
* **Legal holder standardization:** Standardize plain ASCII legal holder text (`Sarvex Jatasra`) across `LICENSE`, `NOTICE`, `TRADEMARKS.md`, and package metadata (`deb`, `rpm`, `WiX`, `WinGet`, `Chocolatey`). Keep `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` strictly as the Git signing identity.

#### 1.2 Strict `NOTICE` §4(d) and `vendor/` §4(b) Compliance
* **Trim `NOTICE` to legal notices only:** Remove internal `deny.toml` policy prose and non-derivative study commentary from `NOTICE`. Keep only mandatory upstream copyright notices, license notices, and `Lucide` (`ISC`, until superseded per [icons.md](./icons.md)), `Unicode-3.0`, `Zlib` (`zlib-rs`, `foldhash`, `slotmap`), and Zone 2 attribution records.
* **Add §4(b) modification headers:** Add prominent `Apache-2.0` §4(b) modification notices to every changed file in `vendor/gpui_platform_apple/`, `vendor/zed-font-kit/`, and adapted `crates/srx-editor/src/{diff,tokens}.rs`.
* **Seal vendored crates:** Set `publish = false` in `vendor/gpui_platform_apple/Cargo.toml` and `vendor/zed-font-kit/Cargo.toml`. Track removal of `[patch.crates-io]` (`Cargo.toml:142-144`) as a hard `v0.1.0` publish gate (`OQ-S4`) so `crates.io` never re-injects `MPL-2.0` `cbindgen` or `option-ext`.
* **Package license parity:** Add `/usr/share/doc/sharbh/copyright` in `package/deb.rs`, add `<license type="expression">Apache-2.0</license>` in `package/manifests.rs` Chocolatey output, and declare licenses in any mobile/Flutter manifests added under `app/` or `prangri/`.

#### 1.3 `REUSE 3.3` Dual Coverage and Legal-Text Exemption
* **Inline SPDX headers:** Place `SPDX-License-Identifier: Apache-2.0` (or `Apache-2.0 WITH LLVM-exception` for `sn-base`) on authored source files (`*.rs`, `*.c`, `*.h`, `*.dart`, and regenerated `brand/generated/tokens.rs`).
* **Declarative `REUSE.toml`:** Cover comment-hostile, line-1-constrained, third-party, and vendored files via root `REUSE.toml` instead of breaking existing gates:
  * SVG assets (`check_brand_svgs` requires `<svg` or `<?xml` on line 1).
  * Agent door templates (`doors.rs` requires `---` YAML frontmatter on line 1).
  * Authored Markdown docs (`srx-docgen` requires `# Title` on line 1).
  * `.sn` source files until Wave 1 `srx-sn fmt` preserves leading SPDX comments.
  * Third-party `vendor/` files and `Lucide` icon assets.
* **ASD-STE100 legal-text exemption:** Add an explicit Legal-Text Exemption List to `srx-docgen` covering verbatim legal files (`LICENSE`, `DCO`, `NOTICE`, `TRADEMARKS.md`) so prose-style linting never alters binding legal text.

### 2. Layer 2: Contributor IP, Anti-Capture Custody, and Brand Protection

#### 2.1 DCO-Only Enforcement and Split Enforcement Standing
* **No relicensing CLA:** Place verbatim `DCO` 1.1 text (`developercertificate.org`) at the root of `sharbh`, `shulni`, and `prangri`. Pair with `Apache-2.0` §5 (inbound equals outbound). Contributor copyright stays distributed across authors, so no single owner or acquirer can relicense the codebase closed-source.
* **Standing split:** Without a CLA, enforcement standing rests on two wholly owned levers:
  1. **Trademarks (`Apache-2.0` §6 + `TRADEMARKS.md`):** The steward entity holds sole standing to block counterfeit distributions, misleading forks, and brand hijacking.
  2. **Founding `0.0.1` corpus and `NOTICE` (§4(d)):** The founder (and later the steward entity, once assigned) holds direct standing against `NOTICE` stripping on the founding corpus.
* **Patent-retaliation shield:** Distributed DCO copyright prevents any hostile buyer from acquiring the full copyright graph to waive `Apache-2.0` §3 patent retaliation.

#### 2.2 Two-Tier Solo Custody (`0.0.1`) and `v0.1.0` Graduation
GitHub Organizations, DNS registrars, and `crates.io` lack native cryptographic M-of-N login multi-sig. Custody splits by authority tier and maturity phase:

| Custody Tier | Scope | Control at `0.0.1` | Graduation at `v0.1.0+` |
| :--- | :--- | :--- | :--- |
| **Tier 1: Hot Operational** | Daily commits, PR reviews, local wave promotion | 1-of-1 FIDO2 hardware key (zero Org Owner, DNS, ruleset, or `crates.io` root power) | Per-maintainer FIDO2 SSH signing keys in `.srx/allowed_signers` |
| **Tier 2: Cold Root** | GitHub Org Owner, DNS registrar lock + DNSSEC, `crates.io` root, signing CA | 2-of-3 founder-controlled cold hardware keys or SLIP-0039 shards in three physical locations | Steward-Owned Purpose Trust / Golden-Share custodian board (`>= 3` vetted Core Maintainers, `< 50%` single-employer cap) |
| **Succession Trigger** | Incapacity or permanent loss of founder | `>= 180d` inactivity + multi-channel liveness challenge + legal proof + 30d founder veto window | Same 180d + veto guard, updated to custodian quorum |

* **Operational vault rule:** Store hardware serials, custodian identities, and break-glass recovery steps strictly in an offline encrypted vault. Never commit custodian PII or recovery procedures to Git.
* **Public `SECURITY.md`:** Expand `SECURITY.md` across all three repos to publish SSH/PGP/age verification fingerprints and an intake channel for copyright contamination, license violations, and maintainer key compromise.

#### 2.3 Trademark Policy, `SRX` Clearance, and Human-Authored Brand Marks
* **Publish `TRADEMARKS.md`:** Define `Apache-2.0` §6 carve-out, nominative-use examples, mandatory fork renaming for modified binaries, and quality-control rules to prevent naked-licensing forfeiture.
* **Mark scope:** Keep `srx` strictly as a technical CLI and crate prefix pending counsel clearance against Juniper Networks (Nice Class 9/42). Anchor registrations on coined marks (`Sharbh`, `Shulni`, `Prangri`) at `v0.1.0` GA rather than spending `\$15k–\$100k+` at `0.0.1` on gated Track B names.
* **Human-authored vector IP:** Anchor visual IP solely on human-authored geometric SVGs (`mark.svg`, `shulni-mark.svg`, `prangri-mark.svg`) with recorded Git authorship history. Do not assert copyright over AI-generated raster JPEGs.
* **Prefix regression lock:** Keep and extend the existing `prx` visible-text guard (`crates/srx-site/src/verify.rs:247,684`) across `SharbhDev/.github` CI so `prx` cannot regress in docs, brand specs, or site routes.

### 3. Layer 3: Strict Two-Room Clean-Room and Provenance Firewall

#### 3.1 Zone 1 vs. Zone 2 File Classification
Every source and asset file inside `sharbh`, `shulni`, and `prangri` falls into one of two explicit provenance zones tracked in `REUSE.toml` and `NOTICE`:

* **Zone 1 (Strict Two-Room Clean-Room):** All code, specs, and tests superseding `Disqualified`, copyleft, source-available, or proprietary rivals (`zed`, `opencode`, proprietary ADEs). Input enters solely from ASD-STE100 behavioral specifications and black-box `Bucket D` tests.
* **Zone 2 (Explicitly Attributed Permissive Upstream):** Audited `Apache-2.0`, `MIT`, `BSD`, `ISC`, or `CC0-1.0` foundations, patched vendored crates (`vendor/`), `Lucide` icons, and selectively adapted `rscode` modules in `crates/srx-editor/src/{diff,tokens}.rs`. Every Zone 2 file retains upstream copyright notices and §4(b) modification headers.

#### 3.2 Submodule Eviction and Two-Room Tooling
* **Evict rival submodules:** Remove `rscode`, `opencode`, `orca`, and `zed` from `.gitmodules`, `.git/config`, `.git/modules/`, `.gitignore` (also remove `/yantra/`, `/trinity/`, `/mycelium/`), and `validate.rs` `SKIP_DIRS`.
* **Public HTTPS wing links:** Update `shulni` and `prangri` in `.gitmodules` to `https://github.com/SharbhDev/shulni.git` and `https://github.com/SharbhDev/prangri.git` and remove any remaining "private" wording in docs.
* **Allowlist gate:** Add a `.gitmodules` check in `validate.rs` and org CI allowing only `https://github.com/SharbhDev/shulni.git` and `https://github.com/SharbhDev/prangri.git`. Fail on any other submodule URL, path, or unrecorded nested `.git` directory.
* **Negative-hash clean-room gate:** Run `design-refresh` inside disposable, read-only Room A sandboxes outside Sharbh workspaces. Emit only ASD-STE100 behavioral summaries and an out-of-band one-way AST/token-shingle hash index (zero rival text enters `SharbhDev` repos). Add `cargo xtask cleanroom check` to scan Zone 1 diffs against that negative hash index and bind AI wave promotions to signed `DSSE` context receipts.

#### 3.3 Founding Identity Remediation
* Discard local unpushed `ff8a9fa7` (`Added Zed`) via `git fetch origin && git reset --hard origin/main` (zero force-push).
* Preserve pushed founding commits `25aefaa0` and `adb75978` on `origin/main` to avoid evidence spoliation. Record a public provenance note referencing the tracked employer IP carve-out/waiver item (`OQ-S3`).
* Air-gap all Sharbh development from employer laptops, networks, and employer-paid AI accounts.

### 4. Layer 4: Hooks, Refinery Promotion, `CODEOWNERS`, and Zero-Bypass CI/Release

```mermaid
flowchart LR
    ExtPR["External Contributor PR"] --> OrgCI["SharbhDev/.github Reusable CI"]
    DepBot["dependabot[bot] PR (Exempt DCO)"] --> OrgCI
    RefWork["Refinery Workers (refs/refinery/staging/*)"] --> WaveGate["Human Review + Sign (-S -s)"]
    WaveGate --> Main["origin/main (Local SSH-Signed Only)"]
    OrgCI --> LocalMerge["Maintainer Local SSH-Signed Merge (No web-flow)"]
    LocalMerge --> Main
    Main --> Tag["Signed v* Tag"]
    Tag --> EnvGate["Protected release Env"]
    EnvGate --> OIDC["crates.io OIDC Trusted Publishing"]
    EnvGate --> Taps["SharbhDev/homebrew-tap & scoop-bucket"]
```

#### 4.1 Pure-Rust Local Hooks and `srx-flow` Fixes
* **Global email denylist + scoped founder lock (`crates/srx-flow/src/guard.rs`):** Replace the single hardcoded `REQUIRED_SHARBH_EMAIL` check with two rules:
  1. **Global corporate denylist:** Reject commits carrying `@ethara.ai` (or configured employer domains) across all contributors. Fail closed when `user.email` is empty.
  2. **Founder identity lock:** Enforce `sarvex.jatasra@gmail.com` only when committing with `@sarvex` or a founder SSH key. External contributors pass with personal or `users.noreply.github.com` emails.
* **Add `.githooks/commit-msg`:** Add a minimal POSIX trampoline calling `cargo xtask hook commit-msg` to verify a valid `Signed-off-by:` DCO trailer (`DCO` 1.1). Add `"commit-msg"` to `validate.rs:check_git_hooks`.
* **Fail-closed `check_allowed_signers` (`crates/srx-xtask/src/validate.rs:641-645`):** Replace `return;` on missing `.srx/allowed_signers` with a hard validation error.
* **Refinery staging isolation (`crates/srx-flow/src/queue.rs`):** Confine unsigned worker commits strictly to ephemeral `refs/refinery/staging/*` (never ancestors of `main`). Remove `git push origin refs/heads/refinery/verified:main` (`queue.rs:951`). Update `promote_manifest` to emit an atomic human-signed command using `-S -s` (`Signed-off-by:` plus `Refinery-Attestation: sha256:<digest>`). Store per-worker logs out-of-band in `DSSE` envelopes or `refs/notes/provenance`.
* **Prebuilt hook binary refresh:** Document and gate `cargo xtask install-tools` so stale `~/.local/bin/srx-*` binaries never shadow updated hook logic.

#### 4.2 `SharbhDev/.github` Reusable Provenance CI and Org Rulesets
* **Single reusable workflow:** Host provenance checks once in `SharbhDev/.github/.github/workflows/provenance.yml`. Each of `sharbh`, `shulni`, and `prangri` calls it with an 8-line workflow pinned to a 40-char commit SHA.
* **Two-tier signature and DCO policy:**
  * **Pull requests:** Check `Signed-off-by:` (allow `users.noreply.github.com`), check corporate email denylist, check GitHub API `commit.verification.verified` for external contributor signatures, and exempt verified `dependabot[bot]` (`49699333+dependabot[bot]@users.noreply.github.com`) dependency PRs.
  * **`main` and `v*` tags:** Enforce strict `.srx/allowed_signers` verification on every promoted/merged commit. Disable GitHub `web-flow` squash and rebase merges so maintainers land PRs via local SSH-signed commits or merges.
* **Pin all actions and narrow permissions:** Pin every GitHub Action in `ci.yml`, `docs.yml`, `release.yml`, `pages.yml`, `website.yml`, `miri.yml`, `soak.yml`, and `bench-interop.yml` to full 40-char commit SHAs. Set top-level `permissions: contents: read` on every workflow.
* **Close license audit blind spots:** Run `cargo-deny` with `--all-features` covering `gpui`, `vendor/*`, `llguidance`, `rustls`, and `webpki-roots`. Remove `continue-on-error: true` from Track B license gates in `ci.yml:412`. Audit any non-Cargo lockfile (such as `pubspec.lock` when Flutter manifests exist). Fix `crates/srx-verify/src/sbom.rs` so `CC-BY-4.0` applies strictly to docs/weights and `Zlib` matches `deny.toml` (`zlib-rs`, `foldhash`, `slotmap`).
* **Org Rulesets and `CODEOWNERS`:** Require linear history, signed commits, passing reusable provenance checks, and locked `CODEOWNERS` approvals on `.github/workflows/`, `LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `GOVERNANCE.md`, `deny.toml`, `.srx/allowed_signers`, `vendor/`, `crates/srx-{sandbox,policy,pqc-sys}/`, and `build.rs`. Distinguish **Human Cold Reviewers** from **Automated LLM Cold-Review Agents** in `GOVERNANCE.md`. Ban opaque binary test fixtures unless generated deterministically or paired with source plus SHA-256.

#### 4.3 Hardened Release Pipeline and Drift Reconciliation
* **OIDC Trusted Publishing:** Replace static `CARGO_REGISTRY_TOKEN` in `.github/workflows/release.yml` with `crates.io` Trusted Publishing (`id-token: write`). Put publishing behind a protected `release` GitHub Environment requiring human approval.
* **Tag-only publish and loud failures:** Remove `workflow_dispatch` `publish_registries: true` from `release.yml`. Remove `|| echo "WARNING: skipped or already published"` so partial registry failures fail the workflow visibly. Replace `git config user.email "sarvex.jatasra@gmail.com"` in release bot commits with a dedicated noreply bot identity.
* **Sync and doc drift fixes:** Never place `srx:sync` markers inside `.agents/rules/sharbh.md` (to prevent `.cursor/rules/sharbh.mdc` desync). Fix `pages.yml` and `srx-site/src/cli.rs` origin URL to `https://sharbhdev.github.io/sharbh`. Reconcile stale counts and references across `README.md`, `MAINTAINERS.md`, `adr/README.md`, and `principles/README.md`. Amend `P-01` (`principles/cleanroom.md`) and cross-reference `P-05` (`principles/provenance.md`) without adding `P-16` as Rank 1.

---

## Alternatives Considered

### Alternative A: Keep Sole `MIT` Across Core Repositories

* **Pros:** Zero manifest churn across `sharbh`, `shulni`, and `prangri`; avoids updating `validate.rs`, `srx-docgen`, and packager templates; keeps `GPL-2.0-only` link compatibility.
* **Cons:** Omits an explicit patent grant and patent retaliation clause (`Apache-2.0` §3), omits §5 inbound-equals-outbound symmetry, and omits §6 trademark exclusion. `design/business.md` notes this same patent-grant gap slows regulated procurement.
* **Reason for Rejection:** Rejected by author: sole `MIT` leaves Sharbh without built-in patent retaliation or trademark non-grant protections while single-author `0.0.1` status makes switching to `Apache-2.0` cheap.

### Alternative B: Dual-License Core Apps and Crates as `MIT OR Apache-2.0`

* **Pros:** Matches standard Rust crates.io ecosystem norms and allows downstream `GPL-2.0-only` linking via the `MIT` branch.
* **Cons:** Any hostile litigant or fork can elect `MIT` to bypass `Apache-2.0` §3 patent retaliation, §4(d) `NOTICE` preservation, and §6 trademark exclusion.
* **Reason for Rejection:** Rejected by author: dual licensing defeats the purpose of adopting `Apache-2.0` protections for core applications. Use `Apache-2.0 WITH LLVM-exception` strictly for `Shulni`'s linked runtime (`sn-base`).

### Alternative C: Switch Core Code or Wings to Strong Copyleft (`AGPL` / `GPL`)

* **Pros:** Blocks proprietary fork-and-close commercial products directly through copyright terms.
* **Cons:** Violates `P-01` (`principles/cleanroom.md`), adds adoption friction for enterprise engineering teams, and conflicts with Sharbh's dual OSS/commercial boundary in `design/business.md`.
* **Reason for Rejection:** Rejected by author: retain permissive licensing and block hostile takeovers via `Apache-2.0`, DCO-only ownership, trademark custody, governance locks, and clean-room walls.

### Alternative D: Relicensing CLA or Copyright Assignment to One Entity

* **Pros:** Concentrates full copyright enforcement standing and allows future license upgrades in one step.
* **Cons:** Creates a single-point hostile-takeover target. An acquirer, creditor, or captured board can unilaterally relicense contributor code closed-source.
* **Reason for Rejection:** Rejected by author: DCO-only (`Signed-off-by:`, inbound equals outbound) removes the unilateral relicensing prize while trademark (§6) and founding-corpus (`NOTICE` §4(d)) ownership preserve enforcement standing.

### Alternative E: Incorporate a 100% Founder-Owned LLC With an "Anti-Capture Charter" at `0.0.1`

* **Pros:** Separates personal assets from project activity earlier.
* **Cons:** A 100% owner, acquirer, or bankruptcy/creditor trustee can unilaterally amend a single-member LLC operating agreement. Upfront LLC setup plus global 6-mark/multi-class filings cost `\$12k–\$25k` (US) to `\$40k–\$100k+` (global) and risk 36-month Intent-to-Use lapse on gated Track B names (`shulni`, `prangri`).
* **Reason for Rejection:** Rejected by author: defer entity incorporation and global filings to `v0.1.0` GA, use clean personal title plus defensive domains and `TRADEMARKS.md` during `0.0.x`, and adopt a Steward-Owned Purpose Trust or Golden-Share vehicle at `v0.1.0`.

### Alternative F: Neutral OSS Fiscal Host (SPI, SFC, or Open Source Collective) at `v0.1.0`

* **Pros:** Eliminates custom legal entity formation cost and provides immediate non-profit trademark and donation stewardship.
* **Cons:** Less founder control over long-term charter design and slower coordination alongside commercial `sharbh-enterprise` licensing boundaries.
* **Reason for Rejection:** Rejected by author: target a Steward-Owned Purpose Trust or Golden-Share vehicle at `v0.1.0` GA (keep fiscal hosting noted strictly as a fallback if counsel finds trust governance unworkable in the chosen jurisdiction).

### Alternative G: Individual BDFL Custody Permanently (Zero Legal Entity)

* **Pros:** Zero corporate overhead, zero board-capture surface, and fastest solo execution.
* **Cons:** Ties trademarks, domains, and signing root permanently to one individual's estate, liability, and creditor exposure; fails regulated enterprise procurement checks in `design/business.md`.
* **Reason for Rejection:** Rejected by author: individual title covers only `0.0.x` pre-GA development before graduating to a dedicated anti-capture steward vehicle at `v0.1.0` GA.

### Alternative H: External Multi-Sig and Hair-Trigger Dead-Man Switch at `0.0.1`

* **Pros:** Demonstrates multi-party governance early.
* **Cons:** GitHub Organizations, DNS registrars, and `crates.io` lack native cryptographic M-of-N login multi-sig. Adding unvetted external co-signers or short dead-man timers at `0.0.1` creates premature capture or permanent self-lockout risk.
* **Reason for Rejection:** Rejected by author: use 1-of-1 hot FIDO2 plus 2-of-3 founder-controlled cold hardware/SLIP-0039 shards across three physical locations with `>= 180d` inactivity and a 30d founder veto window during `0.0.x`.

### Alternative I: Covert `git filter-repo` Scrubbing of Pushed Founding Commits (`25aefaa0`, `adb75978`)

* **Pros:** Removes `sarvex@ethara.ai` from visible commit headers on `origin/main`.
* **Cons:** Public mirrors, forks, and employer logs persist anyway; covert history erasure risks discovery spoliation claims and breaks the signed `v0.0.1` tag.
* **Reason for Rejection:** Rejected by author: discard only unpushed local `ff8a9fa7`, preserve pushed `25aefaa0` and `adb75978`, record a transparent provenance note plus employer IP carve-out/waiver requirement, and block corporate emails in hooks and CI going forward.

### Alternative J: Keep Dual-Use `srx` Brand or Rename the CLI/Crate Prefix Immediately

* **Pros:** Registering `srx` as a brand preserves short naming; renaming away from `srx` immediately removes Juniper Networks overlap completely.
* **Cons:** Juniper Networks owns famous global Class 9/42 marks on `SRX` security and networking software, making brand registration risky. Conversely, renaming `srx` across `34+` crates, specs, and docs pre-`v0.1.0` stalls delivery without counsel confirmation.
* **Reason for Rejection:** Rejected by author: keep `srx` strictly as a technical CLI and crate prefix pending counsel clearance, anchor trademark registrations on `Sharbh`, `Shulni`, `Prangri`, and human-authored geometric SVGs, and enforce a CI ban against `prx` regression.

### Alternative K: Allow GitHub `web-flow` PR Merges or Reject `users.noreply.github.com` / `dependabot[bot]`

* **Pros:** Allowing `web-flow` simplifies UI merges; rejecting `noreply` emails ties DCO lines to personal domains; banning `dependabot[bot]` forces human signing on every dependency bump.
* **Cons:** `web-flow` breaks strict `.srx/allowed_signers` verification on `main`; rejecting `users.noreply.github.com` blocks privacy-conscious contributors; banning `dependabot[bot]` increases dependency update drag and CVE lag.
* **Reason for Rejection:** Rejected by author: allow `users.noreply.github.com` under DCO, exempt verified `dependabot[bot]` dependency PRs, and require local maintainer SSH-signed merges on `main` (zero `web-flow`).

### Alternative L: Squat 30 Empty Placeholder Crates on `crates.io`

* **Pros:** Reserves crate names before `v0.1.0`.
* **Cons:** Violates `crates.io` anti-squatting policy and risks forced revocation or account suspension.
* **Reason for Rejection:** Rejected by author: register real `0.0.1` / `0.1.0-alpha` core crates under a `SharbhDev` team with OIDC Trusted Publishing.

### Alternative M: Re-Implement All SPDX, DCO, and Signing Checks From Scratch in Pure Rust

* **Pros:** Keeps every tool inside `crates/srx-xtask`.
* **Cons:** Duplicates mature, zero-maintenance standards (`REUSE 3.3`, GitHub Organization Rulesets, native `git verify-commit`, and `cargo-deny`).
* **Reason for Rejection:** Rejected by author: pair `REUSE.toml`, GitHub Organization Rulesets, and `cargo-deny --all-features` with focused pure-Rust `srx-xtask` and `srx-flow` checks for Sharbh-specific invariants.

### Alternative N: Add `P-16` as a New Rank 1 Core Principle

* **Pros:** Places licensing and sovereignty into a standalone numbered principle file.
* **Cons:** `PRINCIPLE_RANK_ORDER` in `crates/srx-docgen/src/check.rs` forbids adding `P-16` as Rank 1.
* **Reason for Rejection:** Rejected by author: amend `P-01` (`principles/cleanroom.md`) via the licensing ADR and cross-reference `P-05` (`principles/provenance.md`).

---

## Non-Functional Requirements

* **Security and privacy:** Never commit private keys, hardware token serials, custodian identities, or break-glass runbooks to Git. Store operational custody documentation strictly in an offline encrypted vault. Redact employer documents and PII from `DSSE` receipts and public provenance notes. Run Room A rival study strictly in read-only disposable sandboxes outside `SharbhDev` workspaces.
* **Performance and latency:** Keep local `.githooks/commit-msg` and `guard.rs` email checks under `50 ms` per commit. Keep `cargo xtask cleanroom check` negative-hash scanning bounded to changed Zone 1 diff hunks (`O(diff_lines)`) rather than full-repo rescans on every commit.
* **Rollout and rollback:** Land changes in strict deadlock-free order (Phase 0 audit -> Phase 1 `SharbhDev/.github` -> Phase 2 `shulni` and `prangri` -> Phase 3 `sharbh` atomic cutover -> Phase 4 Org Rulesets and OIDC locks). Never enable a blocking Org Ruleset until its reusable workflow check passes on `main`. Retain tagged pre-cutover `v0.0.1` state and single-commit revertability on Phase 3 tooling changes.

### Additional Resources

* `concepts_brief.md` (EGM brainstorm artifact, 2026-12-23) — 7-lens Goldfish brainstorm synthesis and live git audit table.
* [principles/cleanroom.md](../principles/cleanroom.md) (`P-01`) and [principles/provenance.md](../principles/provenance.md) (`P-05`).
* [design/business.md](./business.md) — Four-tier OSS vs. commercial `sharbh-enterprise` boundary.
* [adr/0009-shulini.md](../adr/0009-shulini.md) and [adr/0014-platforms.md](../adr/0014-platforms.md).

### Future Improvements

* **Extend `srx-sn fmt` comment preservation:** Preserve leading `SPDX-License-Identifier` headers in `.sn` files so `REUSE.toml` fallback coverage shrinks to comment-hostile assets only.
* **Automated `DSSE` provenance notes in `refs/notes/provenance`:** Attach signed AI context receipts to every Refinery wave promotion so Room B compliance audits run in one command.
* **Pre-`v0.1.0` `[patch.crates-io]` retirement:** Upstream `cbindgen`/`option-ext` removals or replace `gpui` leaves via `StranglerSeam` (`OQ-S4`) before publishing `srx-ui`.
* **Cross-repo `cargo xtask sovereignty audit`:** Add a single subcommand checking `sharbh`, `shulni`, and `prangri` parity for `LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`, and pinned-SHA workflow callers.

---

## Detailed Implementation Plan

Execute this single unified plan in strict Phase 0 to Phase 4 order so no gate blocks itself mid-rollout. Perform repository edits inside a dedicated worktree under `~/Knowledge/worktrees/sharbh-sovereignty`. Do not add shell scripts under `scripts/` or `benches/`.

### Phase 0 — Local Hygiene and Pre-Flight Audits (Zero Blocking Rules Yet)

1. **Local primary workspace (`git reset --hard origin/main` + purge `.git/modules/zed`)** (Modify Git state)
   * **Type / Scope:** Local Git remediation.
   * **Proposed Changes:** Confirm `ff8a9fa7` (`Added Zed`, `sarvex@ethara.ai`) has not been pushed. Discard it with `git fetch origin && git reset --hard origin/main` (zero force-push) and delete `.git/modules/zed` plus stale `zed` working directory checkout.
2. **`SharbhDev/shulni` and `SharbhDev/prangri` Git histories** (Audit only)
   * **Type / Scope:** Read-only provenance audit (`OQ-S1`).
   * **Proposed Changes:** Run `git log --all --format='%H %ae %ce %G? %s'` on both public wing repos to record any corporate email or unsigned commit before Phase 2 cutover.
3. **External counsel and platform setup (Offline / Admin)**
   * **Type / Scope:** Non-code pre-flight (`OQ-S3`).
   * **Proposed Changes:** Enable hardware FIDO2 2FA on `SharbhDev` Org Owner, enable DNS registrar lock plus DNSSEC, store recovery codes and hardware serials in an offline encrypted vault (never in Git), initiate employer IP carve-out/waiver review covering `25aefaa0` and `adb75978`, and start `SRX`/`Sharbh`/`Shulni`/`Prangri` trademark screening.

### Phase 1 — `SharbhDev/.github` Organization Hub

4. **`SharbhDev/.github/.github/workflows/provenance.yml`** (Create)
   * **Type / Scope:** Reusable GitHub Actions workflow (`workflow_call`).
   * **Proposed Changes:** Accept repo inputs (`allowed_submodules`, `bot_dco_exempt`, `allowed_signers_path`). Enforce: (a) global corporate email denylist (`@ethara.ai`) and non-empty author/committer email; (b) `Signed-off-by:` DCO 1.1 check allowing `users.noreply.github.com` and exempting verified `49699333+dependabot[bot]@users.noreply.github.com` PRs; (c) two-tier signature check (GitHub API `commit.verification.verified` on PRs vs. strict `.srx/allowed_signers` on `main` and `v*` tags, zero `web-flow`); (d) `REUSE 3.3` lint; (e) `.gitmodules` allowlist (`https://github.com/SharbhDev/shulni.git` and `https://github.com/SharbhDev/prangri.git` only); (f) `prx` prefix regression scan; and (g) opaque binary test fixture check. Pin every action to a 40-char commit SHA and set top-level `permissions: contents: read`.
5. **`SharbhDev/.github/SECURITY.md` and org community defaults** (Create)
   * **Type / Scope:** Org-wide security and IP incident intake policy.
   * **Proposed Changes:** Publish maintainer SSH/PGP/age public fingerprints, private vulnerability reporting, copyright/license contamination triage steps, and maintainer key-compromise response path covering `sharbh`, `shulni`, and `prangri`.

### Phase 2 — Leaf Wing Repositories (`SharbhDev/shulni` and `SharbhDev/prangri`)

6. **`shulni/LICENSE`, `shulni/NOTICE`, `shulni/DCO`, `shulni/TRADEMARKS.md`, `shulni/REUSE.toml`, `shulni/GOVERNANCE.md`, `shulni/.github/CODEOWNERS`** (Create / Modify)
   * **Type / Scope:** Legal, trademark, REUSE, and governance files for `SharbhDev/shulni`.
   * **Proposed Changes:** Switch core license to sole `Apache-2.0`; declare `Apache-2.0 WITH LLVM-exception` on `sn-base` runtime crates and manifests; add verbatim `DCO` 1.1, strict §4(d) `NOTICE` (plain ASCII legal holder `Sarvex Jatasra`), `TRADEMARKS.md` (§6 carve-out, nominative use, fork renaming), `REUSE.toml` (covering `.sn` files until `srx-sn fmt` preserves leading comments), and path-locked `CODEOWNERS`.
7. **`prangri/LICENSE`, `prangri/NOTICE`, `prangri/DCO`, `prangri/TRADEMARKS.md`, `prangri/REUSE.toml`, `prangri/GOVERNANCE.md`, `prangri/.github/CODEOWNERS`** (Create / Modify)
   * **Type / Scope:** Legal, trademark, REUSE, and governance files for `SharbhDev/prangri`.
   * **Proposed Changes:** Same sole `Apache-2.0`, `DCO` 1.1, strict `NOTICE`, `TRADEMARKS.md`, `REUSE.toml`, and path-locked `CODEOWNERS` baseline as `shulni`. Declare SPDX license metadata in any Flutter/Dart `pubspec.yaml` present in `prangri`.
8. **`shulni/.github/workflows/provenance.yml` and `prangri/.github/workflows/provenance.yml`** (Create)
   * **Type / Scope:** Thin reusable workflow callers.
   * **Proposed Changes:** 8-line caller referencing `SharbhDev/.github/.github/workflows/provenance.yml@<40-char-sha>`. Verify green runs before Phase 4 Rulesets.

### Phase 3 — Flagship `SharbhDev/sharbh` Atomic Cutover

#### 3A. Normative Docs, Principles, and Legal Root Files

9. **`adr/0015-licensing.md` or `adr/0016-licensing.md`** (Create, per `OQ-S2`)
   * **Type / Scope:** Normative ADR (`ASD-STE100 Issue 9`).
   * **Proposed Changes:** Record sole `Apache-2.0` cutover, `sn-base` `LLVM-exception`, DCO-only/zero-CLA, `P-01` amendment, `REUSE 3.3`, submodule eviction, `Zone 1` / `Zone 2` classification, and `v0.1.0` custody graduation. Update `./README.md` (`adr/README.md`) index row.
10. **`principles/cleanroom.md` (`P-01`) and `principles/provenance.md` (`P-05`)** (Modify)
    * **Type / Scope:** Rank 1 and Rank 2 normative principles (zero `P-16` added).
    * **Proposed Changes:** Update `P-01` from `MIT` to sole `Apache-2.0` (plus `Apache-2.0 WITH LLVM-exception` for `sn-base`), codify `Zone 1` vs `Zone 2` separation and `Apache-2.0` §4(b) rules, and add DCO/REUSE/negative-hash provenance invariants in `P-05`.
11. **`design/sovereignty.md` and `design/README.md`** (Create / Modify)
    * **Type / Scope:** Strategic technical design document with five required analytical frameworks (`SWOT`, `STRIDE`, `Competitive/TCO`, `JTBD/Switching`, `FMEA`).
    * **Proposed Changes:** Finalize this draft into `design/sovereignty.md` and register it in `design/README.md`.
12. **`LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`** (Create / Modify)
    * **Type / Scope:** Root verbatim legal and REUSE files (exempted from ASD-STE100 linting).
    * **Proposed Changes:** Replace `LICENSE` with verbatim `Apache-2.0` (`Copyright 2026 Sarvex Jatasra`). Trim `NOTICE` to legal §4(d) notices only (`Lucide` `ISC`, `Unicode-3.0`, `Zlib`, Zone 2 `rscode` and `vendor/` notices; remove policy prose). Add verbatim `DCO` 1.1 text. Add `TRADEMARKS.md` (§6 carve-out, `SRX` technical-prefix status, human-authored SVG anchor, fork renaming). Add `REUSE.toml` covering SVGs, agent door templates, Markdown docs, `vendor/`, `Lucide`, and `.sn` files.
13. **`GOVERNANCE.md`, `MAINTAINERS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.github/CODEOWNERS`, `.github/PULL_REQUEST_TEMPLATE.md`, `README.md`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`** (Modify)
    * **Type / Scope:** Governance, contributor UX, security, and documentation alignment.
    * **Proposed Changes:** Separate **Human Cold Reviewers** from **Automated LLM Cold-Review Agents** in `GOVERNANCE.md`. Lock `.github/workflows/`, `LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `GOVERNANCE.md`, `deny.toml`, `.srx/allowed_signers`, `vendor/`, `crates/srx-{sandbox,policy,pqc-sys}/`, and `build.rs` in `.github/CODEOWNERS`. Add a short First-PR Quickstart and DCO 1.1 explanation to `CONTRIBUTING.md`. Add public signing fingerprints and IP/key-compromise triage to `SECURITY.md`. Update `PULL_REQUEST_TEMPLATE.md` license and binary-fixture checkboxes. Remove stale "private" labels for `shulni`/`prangri`, removed `OPA` references, and stale `MIT` wording across `README.md`, `MAINTAINERS.md`, `brand/DESIGN.md`, and `brand/ICONOGRAPHY.md`. Record the transparent provenance note for `25aefaa0` and `adb75978` referencing `OQ-S3`.
14. **`.agents/rules/sharbh.md` (plus rendered outputs)** (Modify + regenerate)
    * **Type / Scope:** Canonical agent rule source (zero `srx:sync` markers inside this file).
    * **Proposed Changes:** Update license posture from `MIT` to sole `Apache-2.0` (`sn-base` `LLVM-exception`), reconcile `Zlib` (`zlib-rs`, `foldhash`, `slotmap`) and `CC-BY-4.0` (docs/weights only), document Zone 1/Zone 2 and clean-room rules, then run `cargo xtask flow agents render` to update `.claude/`, `.codex/`, `.cursor/`, `.gemini/`, and `.opencode/`.

#### 3B. Submodule Eviction, Manifests, `vendor/`, and Attributed Source

15. **`.gitmodules`, `.gitignore`, `.git/config`** (Modify)
    * **Type / Scope:** Submodule and workspace hygiene.
    * **Proposed Changes:** Delete `rscode`, `opencode`, `orca`, and `zed` entries from `.gitmodules` and `.git/config` (and remove `.git/modules/{rscode,opencode,orca,zed}`). Convert `shulni` and `prangri` URLs to `https://github.com/SharbhDev/shulni.git` and `https://github.com/SharbhDev/prangri.git`. Remove stale `/yantra/`, `/trinity/`, `/mycelium/` entries from `.gitignore`.
16. **12 Cargo manifests (`Cargo.toml` plus 11 excluded crates)** (Modify)
    * **Type / Scope:** `Cargo.toml`, `crates/srx-{arcade-sys,arcade,docgen,dossier,flow,font,pqc-sys,research,site,track,xtask}/Cargo.toml`.
    * **Proposed Changes:** Change `license = "MIT"` to `license = "Apache-2.0"` across all 12 manifests. Standardize missing `authors` fields (`srx-docgen`, `srx-pqc-sys`).
17. **`vendor/gpui_platform_apple/{Cargo.toml,build.rs,src/gpui_platform_apple.rs}`, `vendor/zed-font-kit/{Cargo.toml,src/sources/fs.rs}`, and `crates/srx-editor/src/{diff,tokens}.rs`** (Modify)
    * **Type / Scope:** Zone 2 `Apache-2.0` §4(b) compliance and `crates.io` publish safety.
    * **Proposed Changes:** Set `publish = false` in both vendored `Cargo.toml` files. Add prominent `Apache-2.0` §4(b) change headers recording exact modifications and dates. Add upstream Zone 2 attribution headers to adapted `crates/srx-editor/src/{diff,tokens}.rs`.
18. **Authored source files (`*.rs`, `*.c`, `*.h`, `brand/generated/tokens.rs`)** (Modify)
    * **Type / Scope:** `REUSE 3.3` inline SPDX headers.
    * **Proposed Changes:** Add `SPDX-License-Identifier: Apache-2.0` as line 1 on first-party authored source files (and in the `srx-docgen` generator template for `brand/generated/tokens.rs`). Leave SVGs, frontmatter doors, Markdown docs, and `.sn` files covered by `REUSE.toml`.

#### 3C. Pure-Rust Tooling, Packagers, Hooks, and `srx-site`

19. **`crates/srx-xtask/src/validate.rs` and `crates/srx-xtask/src/hook.rs`** (Modify)
    * **Type / Scope:** Pure-Rust repository validator and hook dispatcher.
    * **Proposed Changes:** Change expected license from `MIT` to `Apache-2.0` (`validate.rs:139`) and extend `check_crate_licenses` across workspace plus all 11 excluded `crates/*/Cargo.toml`. Remove rival dirs from `SKIP_DIRS` (`validate.rs:252-264`). Add `check_gitmodules_allowlist` allowing only `https://github.com/SharbhDev/shulni.git` and `https://github.com/SharbhDev/prangri.git` and rejecting nested rogue `.git` dirs. Add `"commit-msg"` to `check_git_hooks` (`validate.rs:626`). Change `check_allowed_signers` (`validate.rs:641-645`) to push an error (fail closed) if `.srx/allowed_signers` is missing. Implement `commit-msg` handler in `hook.rs` checking verbatim `Signed-off-by:` DCO 1.1 trailers (allowing `users.noreply.github.com`). Add opaque binary test fixture check rejecting unattributed binary fixtures outside allowlisted test generators.
20. **`.githooks/commit-msg`** (Create)
    * **Type / Scope:** Minimal POSIX trampoline (matching existing `.githooks/*` style).
    * **Proposed Changes:** Delegate directly to `cargo xtask hook commit-msg "$1"` (fallback `srx-xtask hook commit-msg "$1"`).
21. **`crates/srx-xtask/src/cleanroom.rs` and `crates/srx-xtask/src/main.rs`** (Create / Modify)
    * **Type / Scope:** Pure-Rust negative-hash clean-room gate.
    * **Proposed Changes:** Add `cargo xtask cleanroom check [--index <path>]` scanning added lines in Zone 1 diffs against an out-of-band one-way AST/token-shingle hash index (`O(diff_lines)`), emitting zero rival source text. Wire CLI dispatch in `main.rs`.
22. **`crates/srx-flow/src/guard.rs` and `crates/srx-flow/src/queue.rs`** (Modify)
    * **Type / Scope:** Identity guard and Refinery promotion pipeline.
    * **Proposed Changes:** Split `guard.rs` email checks into: (a) global corporate denylist (`@ethara.ai`, extensible via config) failing closed when `user.email` is empty, and (b) founder identity lock enforcing `sarvex.jatasra@gmail.com` only for `@sarvex` or founder SSH signing keys. Update `queue.rs` to confine unsigned worker commits strictly to `refs/refinery/staging/*`, remove `git push origin refs/heads/refinery/verified:main` (`queue.rs:951`), and emit `git commit-tree ... -S -s` carrying `Signed-off-by:` and `Refinery-Attestation: sha256:<digest>` (with worker logs stored out-of-band in `DSSE` / `refs/notes/provenance`).
23. **`crates/srx-docgen/src/check.rs` and `crates/srx-docgen/src/lib.rs`** (Modify)
    * **Type / Scope:** Documentation checker and legal-text exemption.
    * **Proposed Changes:** Replace hardcoded `MIT` license assertions with `Apache-2.0` (`sn-base` `LLVM-exception` aware). Add `TRADEMARKS.md` and `DCO` to `PUBLIC_DOCS`. Add an explicit Legal-Text ASD-STE100 Exemption List for `LICENSE`, `DCO`, `NOTICE`, and `TRADEMARKS.md`. Keep `PRINCIPLE_RANK_ORDER` unchanged.
24. **`crates/srx-xtask/src/package/{deb.rs,fonts.rs,macos.rs,manifests.rs,mod.rs,relay.rs,rpm.rs,web.rs}`, `crates/srx-xtask/src/attest.rs`, `crates/srx-verify/src/sbom.rs`** (Modify)
    * **Type / Scope:** Packager metadata, OCI labels, and SBOM policy.
    * **Proposed Changes:** Update all `11` license templates/OCI labels from `MIT` to `Apache-2.0` (including `deb.rs` `/usr/share/doc/sharbh/copyright`, `manifests.rs` Chocolatey `<license type="expression">Apache-2.0</license>`, `rpm.rs`, `relay.rs`, `web.rs`, `fonts.rs`, `macos.rs`, `mod.rs`). Align `sbom.rs:22,229` so `CC-BY-4.0` applies strictly to docs/weights (never globally) and `Zlib` matches `deny.toml` (`zlib-rs`, `foldhash`, `slotmap`). Update `attest.rs` license constant text as needed.
25. **`crates/srx-site/src/routes.rs` and `crates/srx-site/src/cli.rs`** (Modify)
    * **Type / Scope:** Public site license labels and canonical origin URL.
    * **Proposed Changes:** Replace hardcoded `MIT License` / `MIT` strings in `routes.rs:404,625,2766-2769` with `Apache-2.0`. Set default Pages origin in `cli.rs` to `https://sharbhdev.github.io/sharbh`.

#### 3D. Supply-Chain Policy and GitHub Workflows

26. **`deny.toml` and `.github/dependabot.yml`** (Modify)
    * **Type / Scope:** Dependency license/ban graph and automated updates.
    * **Proposed Changes:** Switch `deny.toml:5` to `all-features = true` (auditing `gpui`, `vendor/*`, `llguidance`, `rustls`, and `webpki-roots`). Uncomment and enable Cargo updates in `.github/dependabot.yml`.
27. **`.github/workflows/{bench-interop,ci,docs,miri,pages,release,soak,watch,website}.yml` and `.github/workflows/provenance.yml`** (Modify / Create)
    * **Type / Scope:** GitHub Actions supply-chain hardening.
    * **Proposed Changes:** Pin every `uses:` directive to a full 40-char commit SHA across all 9 workflows and add top-level `permissions: contents: read`. Remove `continue-on-error: true` from Track B license/deny gates in `ci.yml:412`. Fix `pages.yml` origin to `https://sharbhdev.github.io/sharbh`. Create `provenance.yml` calling `SharbhDev/.github/.github/workflows/provenance.yml@<40-char-sha>`. In `release.yml`: remove `workflow_dispatch` `publish_registries: true`, gate publish behind protected GitHub Environment `release`, replace static `CARGO_REGISTRY_TOKEN` with `crates.io` Trusted Publishing (OIDC, `id-token: write`), remove `|| echo "WARNING"` failure swallowing on `cargo publish`, and replace `sarvex.jatasra@gmail.com` bot commits with a dedicated noreply bot identity.

### Phase 4 — Server-Side Locks (After Green Phase 2 and Phase 3 CI)

28. **GitHub Org Rulesets, `crates.io` Trusted Publishing, and `cargo xtask install-tools`** (Platform Config)
    * **Type / Scope:** Final server-side enforcement locks.
    * **Proposed Changes:** Enable Org Rulesets across `sharbh`, `shulni`, and `prangri` requiring linear history, signed commits (zero `web-flow`), passing `provenance.yml` status checks, and `CODEOWNERS` reviews on sensitive paths. Configure `crates.io` Trusted Publishing (OIDC) under a `SharbhDev` team and delete static `CARGO_REGISTRY_TOKEN`. Run `cargo xtask install-tools` locally so `~/.local/bin/srx-*` matches updated hook binaries.

### Verification Plan

* **Compilation and Formatting:** Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` (plus each excluded tool crate modified: `srx-xtask`, `srx-docgen`, `srx-flow`, `srx-site`).
* **Unit and Integration Tests:** Run `cargo test --workspace` plus targeted tests in `crates/srx-xtask/tests/`, `crates/srx-flow/tests/`, `crates/srx-docgen/tests/`, and `crates/srx-site/tests/`:
  * External contributor email passes `guard.rs`; `@ethara.ai` and empty email fail closed.
  * Missing `.srx/allowed_signers` fails `validate.rs`.
  * Missing `Signed-off-by:` fails `.githooks/commit-msg`; `users.noreply.github.com` passes.
  * Rogue submodule URL in `.gitmodules` fails `check_gitmodules_allowlist`.
  * `queue.rs` `promote_manifest` emits `-S -s` and never references `git push origin refs/heads/refinery/verified:main`.
  * `cargo xtask cleanroom check` flags a seeded matching shingle hash and passes clean Zone 1 diffs.
  * `srx-docgen` rejects unexempted prose violations and skips verbatim `LICENSE`, `DCO`, `NOTICE`, and `TRADEMARKS.md`.
* **License, Supply-Chain, and Agent-Rule Gates:**
  * `cargo deny check --all-features` (verifies `gpui`, `vendor/*`, `llguidance`, `rustls`, `webpki-roots` pass with zero banned `MPL-2.0`/`GPL`/`openssl-sys` crates).
  * `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask validate`, and `cargo xtask flow agents check`.
  * `reuse lint` (or equivalent SPDX/REUSE checker in org CI) passes across `sharbh`, `shulni`, and `prangri` with zero uncovered files.
* **End-to-End CI and Release Verification:**
  * Open a test PR with a non-founder email and valid `Signed-off-by:` + SSH signature: confirm `provenance.yml` passes.
  * Open a negative test PR with `@ethara.ai` or missing `Signed-off-by:` or rogue `.gitmodules` entry: confirm `provenance.yml` fails.
  * Verify `git log -n 5 --format=fuller --show-signature origin/main` shows `Good "git" signature` and zero `web-flow` or `@ethara.ai` new commits.
  * Verify `release.yml` dry-run passes with zero mutable tags and zero `CARGO_REGISTRY_TOKEN` secret references.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies verifiable authorization boundaries for repository provenance and maintainer release gates. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults anchor clean-room separation and signed commit enforcement. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation reinforces sovereignty boundaries against untrusted upstream inputs. |

---

*Drafted with EGM*



