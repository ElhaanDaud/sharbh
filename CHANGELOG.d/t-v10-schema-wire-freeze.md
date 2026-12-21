# Wire Protocol 1.0 and SQLite Schema Freeze (`t-v10-schema-wire-freeze`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Summary

* Added wire protocol `1.0` golden frame, header-layout, `N-1`/`N-4` skew-window, and TLV forward-compatibility freeze tests in `crates/srx-proto/tests/wire_freeze.rs`.
* Added primary SQLite schema freeze and future-version refusal tests for `srx-kernel.db` and `srx-audit.db` (`crates/srx-store/tests/schema_freeze.rs`).
* Added primary SQLite schema freeze tests for `srx-index.db`, `srx-oracle.db`, and `srx-collab.db`.
* Added drop-and-rebuild safety tests for rebuildable caches `srx-verify.db` and `srx-advisory.db` (`crates/srx-verify/tests/cache_rebuild.rs`).
