---
name: research
description: >-
  Run Sharbh academic research sweeps with pure-Rust srx-research. Checks
  source-class TTL freshness, queries arXiv, CrossRef, OpenAlex, and IETF RFCs,
  records PRISMA-S receipts, caches full-text PDFs outside Git, updates
  research/catalog.json, and renders verified domain briefs.
---

# Sharbh Academic Research Skill

Follow [research/protocol.md](../../../research/protocol.md) for all literature work. Do not invent citations from model memory (`T0`).

## Workflow

1. Check source freshness before firing queries:

   ```bash
   ./scripts/research.sh due --class arxiv-listing --query "<query>"
   ```

2. Run live discovery or exact ID resolution (records PRISMA-S receipt in `research/receipts.jsonl`):

   ```bash
   ./scripts/research.sh query --substrate arxiv --query "<query>" --domain <slug> --max 20 --sort date
   ./scripts/research.sh query --substrate openalex --query "<query>" --domain <slug> --max 15
   ./scripts/research.sh resolve --id 2503.18813 --domain security
   ./scripts/research.sh resolve --id doi:10.1145/3656436 --domain security
   ./scripts/research.sh resolve --id rfc:9000 --domain transport
   ```

3. Apply Two-Gate triage (`Gate 1` relevance to Sharbh specs/ADRs; `Gate 2` falsifiable `claims[]` with existing `target_artifact` paths). Assign `trust_tier`, `adjudication`, `liveness`, `grade_confidence`, `confidence_domains`, `relation`, `summary`, and `limitations`. Put off-domain hits in `rejected[]` with a `reason_code`.

4. Optionally fetch PDF and extracted text into the gitignored local cache:

   ```bash
   ./scripts/research.sh fetch --id arxiv:2503.18813
   ```

   Never place `.pdf` files under `research/`.

5. Evaluate the bounded stopping rule after serial query batches:

   ```bash
   ./scripts/research.sh stop-eval --batches 10:3,10:1,10:0 --axes foundational=1,recent=2,threat=1
   ```

6. Append an honest `swept[]` entry to `research/catalog.json`, then regenerate and verify all views:

   ```bash
   ./scripts/research.sh sync
   ./scripts/research.sh audit-citations
   ./scripts/docs.sh sync
   ./scripts/docs.sh check
   ```
