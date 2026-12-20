section: Added
* Added `srx-llm` quota tracker with header parsers, bounded eviction, and SHA-256 hashes of account keys (`FF-031`, `t-crate-srx-llm`).
* Added fallback ladder router in `srx-llm` with airgap gates, distinct-family `Verify`, cache-miss attribution, and integer switch cost math (`FF-038`, `V-AGT-25`).
* Fixed pool quarantine races, JSON Schema allowlist checks, HTTP framing guards, and added `srx-llm route` and `srx-llm status --json`.
