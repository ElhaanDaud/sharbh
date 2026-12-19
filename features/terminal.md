# Feature Spec: Terminal and Persistent Multiplexer

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owner:** `ade-pty-shim`
* **ADRs:** [ADR-0005](../design/adr/vt.md)
* **References:** [Feature Matrix](./matrix.md) | [RTK](../design/rtk/README.md) | [Orca](../design/orca/README.md) | [Token Optimization](./tokens.md)

`ade-pty-shim` provides persistent, low-RSS terminal sessions that survive daemon restarts and live upgrades.

---

## 1. Core Mechanisms

* **One shim per workspace group:** Run `ade-pty-shim` outside `ade-daemon`'s process group. Target `<15 MB` base RSS and `<50 ms` startup.
* **Daemon-restart reconnect:** Store a sealed OS-keyring reconnect secret separate from ephemeral client tokens. Reconnect through `SessionManifest` (`session_id`, `shim_pid`, `ctl_sock`, `vt_backend`, `last_seq_id`, `child_exit_status`).
* **Live shim binary upgrade:** Separate daemon reconnect from shim upgrade. Transfer PTY state with a `4 MiB` `prepareHandover` swap and `CMD_FENCED_WRITE`.
* **Skew policy:** Keep `N-1` `proto_minor` compatibility. Bump `proto_major` only with an explicit drain-or-restart prompt and no silent `N-2` fallback.
* **Swappable `VtBackend`:** Default to pure-Rust `alacritty_terminal 0.26.x`. Support optional feature-gated `libghostty-vt 1.0.2` behind the same trait (per [ADR-0005](../design/adr/vt.md)).
* **Agent-aware escape sequences:** Parse `OSC 133` command boundaries, `OSC 7501` agent lifecycle states, and `OSC 7577` events natively.
* **Built-in output compaction:** Feed `OSC 133` blocks straight to Stage 2 of [tokens.md](./tokens.md) while raw bytes write to `CAS`.
* **Flood backpressure:** Enforce parse time slices and byte backpressure so runaway stdout never freezes the UI.

---

## 2. Trade-offs and Mitigations

* **APFS socket link check:** Verify APFS `link()` behavior on Unix sockets before lockless `link -> probe -> rename` claim logic.
* **Optional Zig/C++ build weight:** Isolate `libghostty-vt` behind a non-default Cargo feature so standard builds stay pure Rust.
* **Same-UID hijack risk:** Require the OS-keyring-sealed daemon-to-shim secret on reconnect so rogue same-UID processes cannot attach.

---

## 3. Verification Targets

* Kill and restart `ade-daemon` while interactive shells run; assert zero dropped bytes and exact `last_seq_id` resume.
* Replay 100 MB flood output and verify UI frame timing stays responsive under `ADEMark`.
