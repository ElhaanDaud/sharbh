---
name: research
description: >-
  Run Sharbh academic research sweeps with pure-Rust srx-research. Checks
  source-class TTL freshness, queries arXiv, CrossRef, OpenAlex, and IETF RFCs,
  records PRISMA-S receipts, caches full-text PDFs outside Git, updates
  research/catalog.yaml, and renders verified domain briefs.
---

# Sharbh Academic Research Skill

Follow [research/protocol.md](../../../research/protocol.md) for all literature work. Do not invent citations from model memory (`T0`). Run commands through `srx research` or `cargo xtask research`.

## Workflow

1. Check source freshness before firing queries:

   ```bash
   cargo xtask research due --class arxiv-listing --query "<query>"
   ```

2. Run live discovery or exact ID resolution (records PRISMA-S receipt in `research/receipts.jsonl`):

   ```bash
   cargo xtask research query --substrate arxiv --query "<query>" --domain <slug> --max 20 --sort date
   cargo xtask research query --substrate openalex --query "<query>" --domain <slug> --max 15
   cargo xtask research resolve --id 2503.18813 --domain security
   cargo xtask research resolve --id doi:10.1145/3656436 --domain security
   cargo xtask research resolve --id rfc:9000 --domain transport
   ```

3. Apply Two-Gate triage (`Gate 1` relevance to Sharbh specs/ADRs; `Gate 2` falsifiable `claims[]` with existing `target_artifact` paths). Admit or reject candidates with validated CLI mutations:

   ```bash
   cargo xtask research admit --file <paper-or-array.json>
   cargo xtask research reject --id <canonical-id> --title "<title>" --url "<url>" --domain <slug> --code <CODE> --reason "<reason>"
   ```

4. Optionally fetch a PDF and extract text into the gitignored local cache. Write SHA-256 digests into `research/catalog.yaml`:

   ```bash
   cargo xtask research fetch --id arxiv:2503.18813 --write-digests
   ```

   Never place `.pdf` files under `research/`.

5. Evaluate the bounded stopping rule after serial query batches:

   ```bash
   cargo xtask research stop-eval --batches 10:3,10:1,10:0 --axes foundational=1,recent=2,threat=1
   ```

6. Record the sweep window in `research/catalog.yaml`. Then update and verify all views:

   ```bash
   cargo xtask research record-sweep --from <YYYY-MM-DD> --to <YYYY-MM-DD> --battery full|targeted|seed --domains all --hits <n> --admitted <n> --rejected <n> --notes "<notes>"
   cargo xtask research sync
   cargo xtask research stats
   cargo xtask research check --strict
   cargo xtask research audit-citations
   cargo xtask research audit-coverage --strict
   cargo xtask docs sync
   cargo xtask docs check
   ```
