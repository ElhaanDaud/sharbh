# Cloudflare OS

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/cloudflare/cloudflare-os` (`12,117` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript**, **Cloudflare Workers**, self-hostable chat workspace with company context and sandboxed apps
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloudflare/cloudflare-os` | SPDX `Apache-2.0` | stars `12,118` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Deployment and Worker management through standard Cloudflare tooling. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No IDE plugin. |
| **Web** | Full | Primary chat UI hosted on Cloudflare Workers with sandboxed app execution. |
| **Mobile** | Partial | Browser-based mobile access through the Worker web UI. |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Workers-native isolation:** Runs agents and generated apps inside Cloudflare Workers sandboxes rather than local host processes.
* **Preloaded company context:** Injects shared organizational context into agent sessions at launch.
* **Self-hostable web OS:** Packages chat, task execution, and app preview inside one deployable Worker stack.
* **Vendor cloud integration:** Connects directly to Cloudflare storage, routing, and edge compute primitives.

---

## Architectural Trade-offs and Limitations

* **Cloudflare platform coupling:** Core architecture depends on Cloudflare Workers rather than local-first OS sandboxes and airgapped laptops.
* **No local Git/CoW ADE:** Does not ship a native code editor, GPU terminal, offline worktrees, or local `srx-oracle` checks.
* **Egress and tenancy assumptions:** Organizational context inside cloud Workers does not satisfy `AirgapLocal` zero-egress development rules.
* **Single-surface focus:** Lacks native TUI, Desktop, iOS/Android C-ABI, and TV kiosk surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Cloudflare OS Effective Today

* Strong official vendor backing (`12,117` stars, `Apache-2.0`) with edge-native isolation.
* Bundles company context, chat UI, and sandboxed app previews into one deployment.
* Demonstrates practical remote sandbox execution on lightweight isolates.

### How Sharbh Uses It as `Interop`

* **Optional remote target:** Sharbh can dispatch remote cloud workloads to Cloudflare Workers via `srx-remote` when operators opt out of `AirgapLocal`.
* **Local-first primary runtime:** `srxd`, `srx-sandbox`, and `srx-wasm` (`WASI 0.3`) provide offline isolation on macOS, Linux, and Windows without cloud lock-in.
* **Data-egress boundary:** Every cloud dispatch obeys `EgressTier` and `Cedar` taint gates before leaving the workstation.

### Structural Weaknesses Sharbh Refuses to Inherit

* Making a single cloud vendor runtime mandatory for everyday local coding.
* Storing sensitive repository prompts in remote SaaS state by default.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Cloudflare OS.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
