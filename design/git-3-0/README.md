# Git 3.0 CLI & Spec

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [Git Documentation](https://git-scm.com/docs)
* **Access & License:** Spec public; `git` CLI **`GPL-2.0`**
* **Language / Stack:** C + Rust build components (`BreakingChanges.adoc`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Git 3.0 CLI & Spec** (`BreakingChanges.adoc`)

---

## Core Concepts & Technical Mechanisms

Git 3.0 (`BreakingChanges.adoc`) formalizes major format and security transitions that break long-standing tooling assumptions built around SHA-1 and loose `.git/refs` files:

* **SHA-256 default object format:** New repositories default to 64-hex-character SHA-256 OIDs instead of 40-hex-character SHA-1 OIDs. **SHA-1 and SHA-256 repositories cannot push or pull directly** without explicit interoperability translation.
* **`reftable` default ref backend:** Replaces filesystem-nested `.git/refs/*` files and `packed-refs` with a binary `reftable` storage engine. Any tool that directly scrapes `.git/HEAD`, `.git/refs/heads/`, or `.git/packed-refs` breaks immediately.
* **Hardened defaults & removals:** Defaults the initial branch name to `main`, enforces `safe.bareRepository=explicit`, and removes legacy features such as `grafts` and `git-pack-redundant`.
* **Pure-Rust library boundary (`gix` `0.80.x`):** `gitoxide` (`gix`, `MIT OR Apache-2.0`, MSRV `1.82.0`) ships `gix-transport` and `gix-reftable`, giving Sharbh a fast read path. However, `gix` `0.80.x` **lacks full high-level porcelain/protocol and `reftable`/LFS/submodule/sparse-checkout write parity**, so it cannot replace the `git` CLI as write authority yet.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External `git` C + Rust binary invoked out-of-process, paired with in-process `gix` `0.80.x` strictly for read-only object/status inspection.
* **Licensing & supply-chain posture:** Specification is public; `git` CLI is **`GPL-2.0`** (never bundled inside Sharbh's `MIT` release archives — discovered via `srx doctor`).
* **Hook & config execution risk:** Untrusted repositories can embed malicious `.git/config` aliases, `fsmonitor` commands, pager/diff filters, or hooks. All subprocess calls must pass hardened flags (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path, disabled external filters/fsmonitor).
* **Ecosystem split:** Initializing local repositories as SHA-256 by default breaks pushing to SHA-1-only remotes and CI services.
* **Verdict rationale:** Out-of-process `git` CLI is write authority (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path); initialize new repos as SHA-1 unless opted in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Universal DVCS ecosystem standard with battle-tested packing, delta compression, transport negotiation, LFS, submodules, sparse-checkout, and signing (`GPG`/`SSH`).
* Git 3.0 eliminates SHA-1 collision exposure, scales ref updates under `reftable`, and tightens bare-repo security defaults.

### How Sharbh Outperforms or Uses It
* **Format-safe Rust type system in `srx-vcs`:** Models repositories generically as `Repo<Sha1>` and `Repo<Sha256>` with tagged persistent OIDs `(oid_algo: u8, oid_bytes: BLOB)` rather than assuming 20-byte arrays or 40-char strings. Provenance anchors on immutable `ChangeId` plus patch/AST hashes so rebases and object-format differences never orphan records.
* **Read/write split (`gix 0.80.x` + hardened `git` CLI):** Uses `gix` `0.80.x` for fast read-only graph, object, and diff queries while routing every mutation, merge, submodule, LFS, sparse-checkout, and `reftable` write through the out-of-process `git` CLI with `GIT_CONFIG_NOSYSTEM=1` and an empty `core.hooksPath`.
* **CoW worktree acceleration:** Provisions isolated parallel-agent worktrees using APFS `clonefile` (macOS) and Linux `FICLONE` copy-on-write cloning (clean-room pattern) so multi-agent fan-out stays fast without duplicating multi-gigabyte working trees.
* **Remote format probing:** Probes remote object format before push/init and initializes new repos as SHA-1 unless the user explicitly opts into SHA-256, preventing dead-end pushes.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No `.git/refs` filesystem scraping:** Reads refs strictly through `gix-reftable` / `git for-each-ref`, remaining compatible with `reftable` repos.
* **No `GPL-2.0` bundling:** Discovers host `git` via `srx doctor` and invokes it across an explicit CLI boundary.
* **No blind hook/config execution on untrusted repos:** Sandboxes untrusted repository inspections against arbitrary `.git/config` command hooks and disables `fsmonitor` outside trusted workspaces.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 17.2, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
