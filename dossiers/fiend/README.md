# Fiend

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/fiend](https://github.com/anomalyco/fiend)
* **Access & License:** Open-source (`anomalyco/fiend`; root `LICENSE` SPDX identifier pending direct file audit — `NOASSERTION` in snapshot metadata, kept strictly out-of-process)
* **Language / Stack:** **TypeScript**, **Three.js** live 3D editor, **Cloudflare Workers**, **Durable Objects** (SQLite storage chunks), **Cloudflare Browser Run**, **MCP server**, **GLB** export
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fiend** (`anomalyco/fiend`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/fiend` | stars `20` | pushed `2026-11-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | No standalone CLI binary; driven via Web UI and `MCP` endpoint. |
| **TUI** | None | 3D graphical workshop unsuitable for character-cell terminals. |
| **Desktop GUI** | None | Runs inside browser `WebGL` rather than native desktop installers. |
| **IDE** | Indirect | Agents drive scene edits remotely via the public `MCP` endpoint. |
| **Web** | Full | Live `Three.js` collaborative editor on `Cloudflare Workers` + `Durable Objects`. |
| **Mobile** | Partial | Read-only browser inspection; desktop `WebGL` preferred for edits. |
| **Tablet** | Partial | Same browser `WebGL` viewer path. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Capability auth:** Edit URLs carry a `256`-bit secret inside the URL fragment (`#...`), sent as a `Bearer` token checked against a stored hash in `Durable Objects`.
* **Cloudflare bindings:** Uses `Workers`, `Durable Objects` `SQLite` storage chunks, and `Browser Run` configured via `Wrangler`.
* **Downstream targets:** Exported `.glb` files plug into `Bevy` (`BRP`), `Godot` `MCP`, `Unity`, and `Three.js`.
* **License audit note:** Snapshot lacks an SPDX identifier (`NOASSERTION`); inspect root `LICENSE` before any reuse beyond external `MCP`.

---

## Core Concepts and Technical Mechanisms

`Fiend` (`anomalyco/fiend`, `19` stars) is a live collaborative 3D asset workshop on `Cloudflare Workers` and `Three.js` where humans and AI agents co-author and export `.glb` assets over `MCP`.

* **Constrained `Three.js` tools:** Exposes typed geometry, `PBR` material, lighting, and camera primitives instead of raw mesh buffers.
* **`Durable Objects` state:** Coordinates live WebSocket sessions and atomic undo history inside `SQLite` storage chunks.
* **Headless `Browser Run` export:** Renders previews and compiles self-contained `.glb` files server-side for game engines.
* **Public `MCP`-first workflow:** Lets coding agents create, inspect, modify, and export 3D scenes beside human editors.
* **Fragment capability URLs:** Keeps `256`-bit edit secrets in URL fragments (`#...`) so they never leak in HTTP `Referer` headers.
* **`Bearer` write checks:** Hashes edit secrets inside `Durable Objects` while keeping viewer URLs read-only.
* **Atomic scene undo:** Serializes scene-graph mutations transactionally to stop conflicting human/agent overwrites.
* **Zero-install web preview:** Shares interactive 3D models in browsers without local `Blender` or `Unity`.
* **Standard `.glb` interchange:** Exports binary `glTF` (`GLB 2.0`) models straight into project repositories.
* **Early experimental status:** Small `19`-star repo (`pushed 2026-11-14`) representing an experimental prototype.

```mermaid
flowchart LR
    Human["Human Designer (Browser Three.js)"] --> Worker["Cloudflare Worker (Fragment Secret / Bearer)"]
    Agent["Sharbh Optional MCP Interop"] --> Proxy["Host Egress Proxy + Cedar Gate"]
    Proxy --> MCP["Fiend Public MCP Endpoint"]
    MCP --> Worker
    Worker --> DO["Durable Object (SQLite Chunks + Undo History)"]
    DO --> Export["Cloudflare Browser Run GLB Export"]
    Export --> WT["Project Worktree (.glb Asset)"]
```

---

## Release Notes and Feature Evolution

* **Collaborative `MCP` 3D workshop:** Combined `Three.js`, `Durable Objects` `SQLite` chunks, `256`-bit fragment secrets, and `Browser Run` `.glb` export.
* **Snapshot (`19` stars, pushed `2026-11-14`):** Early experimental prototype; root `LICENSE` SPDX remains pending direct audit (`NOASSERTION`).
* **Sharbh intake status (verified `2026-12-20`):** Optional external `MCP` **`Interop`** only, outside `MIT` Cargo graphs.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Field | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| URL fragment (`#...`) | Capability URL | Holds `256`-bit edit secret | Never logged in traces |
| `Bearer` hash check | `Durable Object` | Authorizes mutations vs. read-only | Enforced server-side |
| `Wrangler` bindings | Deploy config | Wires `Workers`/`SQLite`/`Browser Run` | External cloud host only |
| `.glb` export target | Asset output | Binary `glTF 2.0` scene file | Tracked inside `srx-vcs` |
| Root `LICENSE` check | Legal gate | `NOASSERTION` in snapshot | Blocks any code vendoring |

---

## Developer Workflow Analysis

1. **Gate outbound access:** Sharbh authorizes `Cloudflare Worker` / `MCP` egress explicitly via host proxy and `Cedar`.
2. **Co-author scene over `MCP`:** Agent invokes typed geometry, `PBR`, and lighting tools beside browser reviewers.
3. **Protect edit secrets:** `256`-bit fragment secrets stay off HTTP `Referer` headers and telemetry logs.
4. **Export `.glb` artifact:** `Browser Run` produces a portable `.glb` binary landed in an `srx-vcs` worktree.
5. **Verify downstream engine:** `Bevy`, `Godot`, or `Unity` loads the checked-in `.glb` with `VerificationEnvelope` receipt.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** Holds `19` GitHub stars with commits pushed `2026-11-14`.
* **Security parameter:** Uses `256`-bit edit-secret hashes for write auth inside `Durable Objects` with read-only viewer defaults.
* **Measured runtime benchmarks:** Upstream publishes no polygon-count scaling, WebSocket p99 latency, or `Browser Run` cost data (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Pending root `LICENSE` audit:** Missing SPDX identifier forbids assuming `MIT`/`Apache-2.0` before inspecting the root file.
* **Cloudflare hosting lock-in:** Runtime binds to `Workers`, `Durable Objects`, and `Browser Run`, blocking offline local-first operation.
* **`TypeScript`/`WebGL` mismatch:** Heavy `Three.js` code stays outside `<50 MB` pure-Rust `srxd`.
* **Cloud upload exposure:** Sending private game scenes to remote workers requires explicit egress approval.
* **Early experimental churn:** Small `19`-star base implies breaking API shifts are likely.
* **CVEs and advisories:** No specific NVD CVE identifier is verified as of `2026-12-20`; unverified licensing and cloud scene custody stay top risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Constrained `Three.js` primitives keep assets valid; `256`-bit fragment capability auth; clean `.glb` export; zero-install web preview. |
| **Weaknesses** | Missing SPDX (`NOASSERTION`); `Cloudflare` hosting coupling; `19`-star experimental maturity; `0%` offline mode. |
| **Opportunities** | Reuse fragment capability-URL auth concept and land exported `.glb` assets in `srx-vcs` worktrees (`FF-DSN-003`). |
| **Threats** | Private game assets uploaded to external cloud workers and license ambiguity blocking reuse. |

### Strategic Takeaways

* **SO:** Connect solely as an optional external `MCP` endpoint for `.glb` asset authoring (`FF-DSN-003`).
* **WO:** Keep `TypeScript`, `Three.js`, and `Cloudflare` code strictly outside Sharbh's `MIT` Cargo graph (`ADR-0001`, `ADR-0002`).
* **ST:** Gate remote `Worker`/`Browser Run` calls via the host egress proxy and `Cedar` rules (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never assume permissive licensing when SPDX metadata is absent (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Fiend` (`NOASSERTION` `Interop`) | `Baku` (`GPL-3.0` `Interop`) | Local `Bevy` / `glTF` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Unaudited (`NOASSERTION`) + CF fees | `GPL-3.0-or-later` (local) | `MIT`/`Apache-2.0` (`$0`) | Clean `MIT` core |
| **Idle Footprint** | Remote `Cloudflare` service | Warm Blender daemon | Zero daemon idle | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Blocked (`Workers` / `Browser Run`) | Full offline local | Full offline | Local-first |
| **Output Format** | `.glb` (`glTF 2.0`) | `.blend` / render outputs | Native `.glb` / assets | Portable files |
| **Sharbh Status** | Optional `MCP` `Interop` | Wire-only `MCP` `Interop` | Companion engine | Worktree-tracked |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Game Dev / Designer** | Co-author simple `.glb` assets fast. | Installing Blender feels heavy. | Low; standard `.glb` output. | Worktree `.glb` handoff. |
| **Legal / Compliance** | Avoid unaudited repo licenses. | Missing SPDX metadata. | Zero; external `MCP` only. | Zero code vendoring. |
| **Security Engineer** | Stop private scene uploads. | Cloud workers store prototypes. | Low; host egress proxy gate. | Explicit `Cedar` allowlist. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Leaked edit URL grants write access. | `256`-bit fragment + hash. | Rotate links and keep off logs. |
| **Tampering** | Conflicting edit corrupts scene graph. | Transactional `Durable Objects`. | Verify exported `.glb` checksum. |
| **Repudiation** | Disputed asset revision change. | Scene undo history. | Record `.glb` hash in `srx-vcs`. |
| **Information Disclosure** | Private prototype sent to CF cloud. | Viewer/editor split. | Block egress in `AirgapLocal`. |
| **Denial of Service** | `Browser Run` export cost spike. | Cloud rate limits. | Cap remote export calls per task. |
| **Elevation of Privilege** | Edit secret leaks via `Referer`. | URL fragment (`#...`). | Never place secret in query string. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unverified license code reused** | Critical | Low | `MIT` compliance breach | SPDX CI gate | Keep strictly external `MCP`. |
| **Private scene uploaded to CF** | High | Medium | Prototype IP egress | Egress proxy block | Require explicit `Cedar` opt-in. |
| **Edit secret leaked in chat logs** | High | Medium | Unauthorized scene edit | Log scrubber alert | Rotate capability URL fragment. |
| **Experimental API breaks `MCP`** | Medium | High | Failed export call | Schema probe error | Isolate optional `Interop` path. |
| **`Browser Run` outage offline** | Low | High | No `.glb` export | Network check | Keep core ADE fully offline. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Game developers, technical 3D designers, and AI-agent prototype builders who co-author lightweight `.glb` scenes in a browser without installing Blender or Unity. |
| **Positioning & Messaging** | Markets `Fiend` (`anomalyco/fiend`) as a zero-install collaborative 3D asset workshop on `Cloudflare Workers` and `Three.js` with constrained geometry, `PBR`, lighting, and `MCP` export tools. |
| **Distribution & Acquisition Channels** | Organic GitHub discovery (`20` stars, pushed `2026-11-14`) and browser capability links (`256`-bit fragment edit URLs) paired with a public `MCP` endpoint. |
| **Pricing, Packaging & Monetization** | Open-source repo carries `NOASSERTION` SPDX metadata (pending direct root `LICENSE` audit); operators pay `Cloudflare` `Workers`, `Durable Objects`, and `Browser Run` usage fees (`Unmeasured`). |
| **Sales Motion & Adoption Loop** | Zero-friction web loop: open a browser scene, share read-only or fragment edit URLs, co-edit via `MCP`, and export `.glb` (`glTF 2.0`) files for `Bevy`, `Godot`, or `Unity`. |
| **Ecosystem, Partnerships & Moats** | Combines `Three.js`, `Durable Objects` `SQLite` atomic undo chunks, headless `Cloudflare Browser Run` `.glb` compilation, and standard `glTF 2.0` outputs. |
| **Retention, Expansion & Risks** | Unaudited `NOASSERTION` license status, `20`-star experimental API churn, `0%` offline mode, and cloud prototype uploads limit commercial team adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect `Fiend` strictly as an optional external `MCP` `Interop` endpoint (`FF-DSN-003`) for `.glb` authoring. Never assume permissive licensing while root `SPDX` stays `NOASSERTION` (`ADR-0006`, `ADR-0008`).
* **Zero-lock-in expansion path:** Gate remote `Cloudflare Worker` and `Browser Run` calls via Sharbh's egress proxy and `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`). Land `.glb` exports in `srx-vcs` worktrees with `VerificationEnvelope` checks for `Bevy`, `Godot`, and `Unity` (`ADR-0002`, `ADR-0003`).
* **Boundary messaging:** Keep `TypeScript`, `Three.js`, and `Cloudflare` dependencies outside `<50 MB` `MIT` `srxd` (`ADR-0001`) so offline ADE workflows never depend on cloud asset editors.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Constrained modeling, `PBR`, and lighting primitives keep agent-generated 3D assets coherent instead of broken vertex soup.
* Clean capability-URL fragment secret design (`256`-bit hash + read-only viewer default) and standard `.glb` export.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects solely as an optional external `MCP` endpoint for `.glb` authoring, keeping `TypeScript`, `Three.js`, and `Cloudflare` strictly outside Sharbh's `MIT` Cargo graph (`ADR-0001`, `ADR-0006`, `FF-DSN-003`).
* **Host proxy and `Cedar` egress gate:** Guards any `Cloudflare Worker` or `Browser Run` call behind Sharbh's credential-injecting proxy to stop autonomous uploads of private scenes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Worktree-tracked `.glb` outputs:** Lands exported `.glb` binaries inside `srx-vcs` worktrees with `VerificationEnvelope` checks feeding `Bevy`, `Godot`, and `Unity` (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Assuming permissive repository licenses when `SPDX` metadata is absent.
* Requiring `Cloudflare Workers`, `Durable Objects`, or `Browser Run` inside a local-first solo developer tool.
* Linking heavy `WebGL`/`Three.js` editors into the core Rust daemon.

---

## Primary Sources

* [anomalyco/fiend GitHub repository](https://github.com/anomalyco/fiend)
* [Cloudflare Durable Objects SQLite storage docs](https://developers.cloudflare.com/durable-objects/)
* [glTF / GLB 2.0 specification (Khronos)](https://www.khronos.org/gltf/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
