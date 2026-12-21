# t-crate-srx-agent

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Done
Standard: ASD-STE100 Issue 9

## Changes

* Implement audited `AgentMode` transitions and read-only tool allowlists in `Plan` and `Explore` modes (`FF-019`).
* Implement the `/goal` autonomous loop with explicit opt-in, clamped caps, `BreakerLedger` checks, and edit-revert checks (`FF-023`). Add integrity-checked atomic snapshots.
* Implement read-only `/btw` side queries with `CacheRetention::None`, zero tool calls, and zero transcript mutation (`FF-024`).
* Implement proportional compaction with pinned Zone 0 entries, three-lane taint isolation, and four shrink retries on overflow (`FF-026`).
* Harden `BuiltinWorkspaceTools` against dangling symlinks, unsandboxed commands, secret leaks, and non-atomic writes.
* Add `compaction-budget` and `mode-check` subcommands to `srx-agent`.
