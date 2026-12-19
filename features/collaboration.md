# Feature Spec: Zero-Subscription Collaboration, Git + BitTorrent, and Voice

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-collab`, `srx-voice`, `srx-vcs`, `srx-index`
* **ADRs:** [ADR-0002](../adr/crdt.md), [ADR-0003](../adr/search.md)
* **References:** [Feature Matrix](./matrix.md) | [Surfaces](./surfaces.md) | [Radicle](../design/radicle/README.md) | [rqbit / mtorrent](../design/rqbit-mtorrent/README.md) | [git-bug](../design/git-bug/README.md) | [git-appraise](../design/git-appraise/README.md) | [OpenTunnel](../design/opentunnel/README.md) | [Iconography](../design/ICONOGRAPHY.md)

Sharbh replaces paid tools such as Notion, Linear, Jira, Confluence, Slack, Discord, Zoom, Git LFS, and Drive. It uses Git, `loro` CRDTs, `iroh` QUIC, and BitTorrent v2 (`BEP 52`).

---

## 1. Zero-SaaS Collaboration Stack

```mermaid
flowchart TD
    UI["All 6 Interfaces (CLI, GUI, Web, Mobile, Tablet, TV)"] --> CRDT["loro CRDT Store (Eg-walker algorithm)"]
    CRDT --> GitRefs["Git 3.0 Refs (docs, issues, boards, reviews)"]
    CRDT --> Iroh["iroh QUIC E2EE P2P Mesh + Offline Mailboxes"]
    GitRefs --> Index["srx-index.db (FTS5 Tables, Views, Backlinks)"]
    GitRefs --> Ptr["Tiny BEP 52 .torrent Pointers in .srx/blobs/"]
    Ptr --> Swarm["BlobSwarm (librqbit / mtorrent, BEP 27 private=1)"]
    Iroh --> Av["Built-in Text, Audio, and Video (webrtc-rs / LiveKit)"]
```

---

## 2. Subscription Tools Replaced Natively

| Replaced SaaS | Sharbh Native Replacement | Storage and Transport | Key Capability |
| :--- | :--- | :--- | :--- |
| **Notion / Confluence** | `srx-docs` (`refs/sharbh/docs/*`) | Git Markdown + YAML frontmatter + `loro` CRDT | Live co-editing, relational tables, backlinks, FTS5 search, `SSHSIG` signatures. |
| **Linear / Jira** | `srx-issues` (`refs/sharbh/issues/*`, `boards/*`) | Append-only CRDT DAG refs (clean-room `radicle-cob` / `git-bug`) | Issues, epics, sprints, Kanban boards, direct `ChangeId` and Task DAG links. |
| **GitHub PR Review** | `srx-reviews` (`refs/sharbh/reviews/*`) | Rebase-stable `ChangeId` review threads (`git-appraise` pattern) | Inline diff comments, `SSHSIG` approvals, EGM and `VerificationEnvelope` badges. |
| **Slack / Discord / Zoom** | `srx-collab` rooms | `iroh` QUIC P2P + `webrtc-rs` (opt `livekit-webrtc`) | Threaded chat, offline mailboxes, screen share, audio and video rooms. |
| **Git LFS / S3 / Drive** | `BlobSwarm` (`.srx/blobs/*.torrent`) | BitTorrent v2 (`BEP 52`) via `librqbit` or `mtorrent` (`Apache-2.0`) | `<2 KB` Git pointers swarm models, datasets, videos, and build caches P2P. |

---

## 3. Git + BitTorrent v2 (`BEP 52`) Artifact Rules

* **Single CRDT engine:** Standardize on `loro` (`MIT OR Apache-2.0`), based on `Eg-walker` ([2409.14252v1](https://arxiv.org/abs/2409.14252v1)), behind `CrdtStore` (per [ADR-0002](../adr/crdt.md)).
* **Small Git objects:** Store only text, Markdown, CRDT ops, and `<2 KB` `BEP 52` `SHA-256` Merkle-tree `.torrent` pointer manifests inside Git. Never bloat `.git/objects` with gigabyte media or model weights.
* **Verified chunk swarming:** `BlobSwarm` verifies every block against its `SHA-256` Merkle root before writing to local `CAS`. Peers, CI runners, and LAN nodes share bandwidth with zero cloud egress fees.
* **Strict `BEP 27` private-swarm lock:** Set `private=1` on every private team manifest. This hard-disables public BitTorrent DHT (`BEP 5`) and public PEX so internal file metadata never leaks.
* **`Egress Tier` alignment:** Restrict discovery to loopback and LAN (`BEP 14`) under `Airgap-Local`. Allow authenticated `iroh`, WireGuard, or private trackers under `LAN/VPN-Mesh`. Allow public DHT only for explicit public releases under `Internet-Relay`.

---

## 4. Local Voice Dictation (`srx-voice`)

* **Split-footprint wake model:** Keep CPU `Silero VAD` resident at `10–15 MB` RSS. Wake local `Parakeet INT8` (`1.5–2 GB` active lease) strictly on speech onset.
* **VRAM lease coordination:** Acquire codec and memory slots through the Host Resource Lease Broker before loading `Parakeet INT8`. Yield gracefully on pressure via a 5 s soft unload ack.
* **Safety confirmation gate:** Require explicit visual confirmation (`Non-Reversible` badge per [ICONOGRAPHY.md](../design/ICONOGRAPHY.md)) before any voice command runs destructive edits, pushes, or policy changes.
* **Live indicator clarity:** Display both `Voice Mic Live` and `Voice VAD Standby` with silhouette, color token, and `AccessKit` text label.

---

## 5. Trade-offs and Mitigations

* **Zero online seeders for rare blobs:** Designate an optional team NAS, CI runner, or self-hosted `iroh` seed peer to pin critical artifacts persistently.
* **Large CRDT history growth:** Compact old `loro` snapshots periodically into signed Git tree checkpoints while retaining verifiable history.
* **NAT traversal:** Fall back from `iroh` QUIC P2P to self-hosted `iroh-relay` or a blind-TLS port-443 SNI relay when firewalls block UDP. Permit relay fallback only under `LAN/VPN-Mesh` or `Internet-Relay`.
* **Noisy dictation transcripts:** Stage voice transcripts inside diff or prompt previews rather than direct silent shell execution.

---

## 6. Verification Targets

* Run `turmoil` partition tests proving deterministic `loro` convergence across offline edits to docs, issues, and boards.
* Confirm `BlobSwarm` rejects any private manifest missing `private=1` and emits zero public DHT packets under `Airgap-Local`.
* Verify `srx-voice` stays under `15 MB` RSS while idle on VAD and blocks unconfirmed `Non-Reversible` actions.
