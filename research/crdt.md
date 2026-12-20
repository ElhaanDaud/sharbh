# CRDTs and Local-First Collaboration

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-collab, iroh, DeltaDB`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Foundational and 2026 papers cover sequence CRDTs (`Eg-walker`, `ESBT`), undo semantics, OT-vs-CRDT trade-offs, and local-first replicas.

Sharbh runs one ADR-selected CRDT (`loro`, `automerge`, or `yrs`) over `iroh` QUIC P2P with `ChangeId` provenance.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2607.28101v1`](https://arxiv.org/abs/2607.28101v1) | 2026-07-30 | ESBT: A Scalable and Deterministic Sequence CRDT for Distributed Collaborative Editing | Moulay Driss Mechaoui, Abdessamad Imine | [Abstract](https://arxiv.org/abs/2607.28101v1) / [PDF](https://arxiv.org/pdf/2607.28101v1) |
| [`1207.5990v1`](https://arxiv.org/abs/1207.5990v1) | 2012-07-25 | File system on CRDT | Mehdi Ahmed-Nacer, Stéphane Martin, Pascal Urso | [Abstract](https://arxiv.org/abs/1207.5990v1) / [PDF](https://arxiv.org/pdf/1207.5990v1) |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | 2024-09-21 | Collaborative Text Editing with Eg-walker: Better, Faster, Smaller | Joseph Gentle, Martin Kleppmann | [Abstract](https://arxiv.org/abs/2409.14252v1) / [PDF](https://arxiv.org/pdf/2409.14252v1) |
| [`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) | 2020-06-18 | The Only Undoable CRDTs are Counters | Stephen Dolan | [Abstract](https://arxiv.org/abs/2006.10494v1) / [PDF](https://arxiv.org/pdf/2006.10494v1) |
| [`1810.02137v1`](https://arxiv.org/abs/1810.02137v1) | 2018-10-04 | Real Differences between OT and CRDT for Co-Editors | Chengzheng Sun, David Sun,  Agustina et al. | [Abstract](https://arxiv.org/abs/1810.02137v1) / [PDF](https://arxiv.org/pdf/1810.02137v1) |
| [`1708.04754v4`](https://arxiv.org/abs/1708.04754v4) | 2017-08-16 | Specification and Implementation of Replicated List: The Jupiter Protocol Revisited | Hengfeng Wei, Yu Huang, Jian Lu | [Abstract](https://arxiv.org/abs/1708.04754v4) / [PDF](https://arxiv.org/pdf/1708.04754v4) |
| [`2612.25200v1`](https://arxiv.org/abs/2612.25200v1) | 2026-10-14 | Text Editing with Character IDs: Collaboration Made Simple | Matthew Weidner | [Abstract](https://arxiv.org/abs/2612.25200v1) / [PDF](https://arxiv.org/pdf/2612.25200v1) |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | 2009-07-06 | CRDTs: Consistency without concurrency control | Mihai Letia, Nuno Preguiça, Marc Shapiro | [Abstract](https://arxiv.org/abs/0907.0929v1) / [PDF](https://arxiv.org/pdf/0907.0929v1) |

## Short Notes

* **[`2607.28101v1`](https://arxiv.org/abs/2607.28101v1) (ESBT: A Scalable and Deterministic Sequence CRDT for Distributed Collaborative Editing):** Modern collaborative editing systems require efficient mechanisms for managing concurrent updates across distributed replicas.
* **[`1207.5990v1`](https://arxiv.org/abs/1207.5990v1) (File system on CRDT):** In this report we show how to manage a distributed hierarchical structure representing a file system.
* **[`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) (Collaborative Text Editing with Eg-walker: Better, Faster, Smaller):** Collaborative text editing algorithms allow several users to concurrently modify a text file, and automatically merge concurrent edits into a consistent state.
* **[`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) (The Only Undoable CRDTs are Counters):** In comparing well-known CRDTs representing sets that can grow and shrink, we find caveats.
* **[`1810.02137v1`](https://arxiv.org/abs/1810.02137v1) (Real Differences between OT and CRDT for Co-Editors):** OT (Operational Transformation) was invented for supporting real-time co-editors in the late 1980s and has evolved to become a core technique used.
* **[`1708.04754v4`](https://arxiv.org/abs/1708.04754v4) (Specification and Implementation of Replicated List: The Jupiter Protocol Revisited):** The replicated list object is frequently used to model the core functionality of replicated collaborative text editing systems.
* **[`2612.25200v1`](https://arxiv.org/abs/2612.25200v1) (Text Editing with Character IDs: Collaboration Made Simple):** Text editors typically model their text as an array of characters addressed by index.
* **[`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) (CRDTs: Consistency without concurrency control):** A CRDT is a data type whose operations commute when they are concurrent.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
