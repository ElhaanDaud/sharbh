# Conductor (Melty Labs)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** **Proprietary** *(acquired by Meta on November 4, 2026; team joined Meta Superintelligence Labs; Conductor Cloud shut down November 2026; local desktop wind-down scheduled through early 2027)*
* **Language / Stack:** macOS-only desktop app (initially Tauri, later migrated to Electron), wrapping third-party CLI harnesses (Claude Code, Codex, Cursor, OpenCode) plus GitHub/Linear hooks; Swift / AVF VM isolation with `VirtioFS` and egress allowlists
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Conductor**

---

## Core Concepts & Technical Mechanisms

### Per-Task Worktrees & Diff-First Review
* Automatically isolates each coding task inside a dedicated Git worktree on macOS and surfaces a centralized diff-first review pane per agent thread with GitHub PR and Linear ticket hooks.
* Supports BYOS dispatch across external CLI coding agents so developers can supervise parallel sessions side by side.

### Lightweight VM Isolation & Egress Allowlists
* Pairs workspace isolation with Apple `Virtualization.framework` (AVF) VM boundaries using `VirtioFS` folder mounts and explicit network egress allowlists to contain untrusted agent actions.

---

## Architectural Trade-offs & Limitations

* **Closed-source & active post-acquisition sunsetting:** Acquired by Meta on November 4, 2026; Conductor Cloud shut down the same month and third-party model/desktop maintenance is winding down through early 2027.
* **macOS-only platform lock:** Zero Linux support excludes Linux desktops, CI boxes, and headless remote SSH workflows.
* **Tauri-to-Electron regression in footprint:** Migrated from Tauri back to Electron for packaging/UI reasons, incurring Chromium memory overhead alongside VM guest RAM allocations.
* **No open orchestration protocol or local merge queue:** Proprietary shell exposes no reusable crates, Task DAG IR, or sequential local Refinery merge queue.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear diff-first per-worktree review UX and ticket-to-worktree linkage.
* Demonstrates the security value of hardware-virtualized `VirtioFS` VM-per-workspace isolation paired with explicit outbound egress allowlists.

### How Sharbh Outperforms or Uses It
* **Cross-platform pure-Rust `SandboxProvider`:** Clean-room implements VM-per-workspace isolation and egress allowlists cross-platform across Linux (**Firecracker** microVMs over `/dev/kvm`, or Tier 2 **Landlock** + `seccompiler` + netns) and macOS (**`apple/containerization`** Linux-guest microVMs on Apple Silicon macOS 26+, or best-effort Seatbelt Tier 2 badged visibly for older macOS / native Xcode builds) — eliminating macOS-only lock-in.
* **Host credential-injecting egress proxy & 3-tier egress lattice:** Enforces `Airgap-Local` -> `LAN/VPN-Mesh` -> `Internet-Relay` in `ade-sandbox` + `cedar-policy` with pinned `(scheme, host, path_prefix)` allowlists, keeping bearer tokens out of guest environments entirely.
* **Durable open-source ownership (`MIT OR Apache-2.0`):** Eliminates vendor-acquisition sunset risk (unlike Conductor Cloud's shutdown). Runs natively on `ade-daemon <50 MB` idle RSS, `ade-vcs` APFS `clonefile` / Linux `FICLONE` CoW worktrees, Task DAG IR scheduling, and a sequential **Refinery** verify-before-merge queue.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, closed-source SaaS/desktop lifecycle vulnerable to acquisition shutdowns.
* macOS-only architecture excluding Linux developers, CI runners, and SSH/TUI sessions.
* Electron Chromium memory overhead stacked on top of per-workspace guest VMs.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 2, 5, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
