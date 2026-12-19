# Rex (Superlogical)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** **Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed)
* **Language / Stack:** Go daemon/CLI, Zig (`libghostty`), Swift, Odin
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rex** (Superlogical)

---

## Core Concepts & Technical Mechanisms

* **Persistent Client-Server Multiplexer:** Runs long-lived shells and terminal state inside a standalone `rex` daemon so processes, scrollback, and layout survive client crashes, OS sleep, SSH drops, and cross-device handoffs across macOS, Linux, FreeBSD, and Windows.
* **Cross-Device Session Handoff:** Reattaches live sessions over SSH or Tailscale from native macOS, iOS/iPadOS, and alpha Windows clients with no mandatory vendor cloud account.
* **OSC 7501 (Program Status Protocol):** Terminal-native telemetry escape sequence emitted directly by CLIs, builds, and coding agents over the PTY (eliminating brittle title/output scraping):
  * Wire example: `ESC ] 7501 ; state=blocked:kind=permission:app=terraform:msg=<base64> ESC \`
  * Defined `state` values: `idle`, `working` (optional `progress=0-100`), `blocked` (requires `kind` such as `permission`, `question`, or `auth`), `done`, `error`, and `clear`.
  * Drives tab badges, progress spinners, desktop notifications, and unified agent attention inboxes across clients.
* **OSC 7577 (Program Resume Protocol):** Lets stateful TUIs, editors, REPLs, and coding agents report restart instructions (such as working directory and `argv`) so panes relaunch into the right program state after a daemon/host restart rather than dropping to a blank shell.
* **Token-Guarded Resume Security:** Relies on a host-injected `OSC7577_TOKEN` environment mechanism so untrusted terminal output (such as `cat`ing a remote log file over SSH) cannot forge auto-restart commands.
* **Scriptable Control Plane:** Ships a `rex` CLI supporting automation verbs (`run`, `wait`, `capture`) alongside Lua configuration and scripting.

---

## Architectural Trade-offs & Limitations

* **Closed Source & Undisclosed Wire Protocol:** Exact server/client license text and the client-server RPC wire protocol specification are not publicly verifiable. Teams cannot audit security boundaries, embed the daemon, or extend the transport protocol.
* **Polyglot Multi-Runtime Stack:** Combines Go (`rex` daemon and CLI), Zig (`libghostty` core), Swift (macOS/iOS/iPadOS clients), and Odin (Windows alpha). Maintaining protocol parity, memory safety boundaries, and cross-platform builds across four languages increases surface area and binary weight relative to a unified Rust workspace.
* **Terminal-Focused Scope:** Provides strong persistence and status/resume protocols, yet omits native worktree DAG orchestration, in-process code editing, formal verification lanes, CRDT provenance, and `Cedar`-governed tool sandboxing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves disconnect/reboot survival and cross-device terminal handoff without requiring a vendor account.
* Standardizes two public, composable terminal escape protocols: **OSC 7501** for structured program/agent lifecycle telemetry and **OSC 7577** (guarded by `OSC7577_TOKEN`) for safe pane resurrection.
* Exposes clean CLI automation primitives (`run`, `wait`, `capture`) suited for script-driven agent workflows.

### How Sharbh Outperforms or Uses It
* **Pure-Rust `ade-pty-shim` daemon:** Sharbh replaces Rex's Go server with a crash-isolated pure-Rust `ade-pty-shim` (`<15 MB` base RSS, `<50 ms` startup, never evicted while live PTYs exist). It maintains live sessions across `ade-daemon` and `ade-ui` restarts via framed Unix-domain-socket IPC supporting N-1 `proto_minor` skew and `prepareHandover` state transfer.
* **First-class OSC 133 / 7501 / 7577 support:** Sharbh implements clean-room parsers for public OSC 133 (prompt/output boundaries), OSC 7501 (`idle`, `working`, `blocked`, `done`, `error`, `clear` + `progress` and `kind`), and token-authenticated OSC 7577 resume records. `OSC 7501` feeds both the pinned attention-badge status bar and coalesced 10–15 Hz `AccessKit` accessibility tree updates.
* **Authenticated remote and local transport:** Local IPC enforces OS peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` + `LOCAL_PEERPID` on macOS) plus per-launch capability tokens across separate `client`, `worker`, and `admin` sockets; remote handoff rides over `rustls` / `iroh` QUIC P2P rather than a closed wire protocol.
* **Integrated agentic runtime:** Instead of external Lua scripts polling `rex wait`/`capture`, `ade-agent-worker` consumes structured lifecycle events straight from `ade-kernel` while enforcing `Cedar` policies, OS egress tiers, and `HolisticCheckpoint` snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, closed-source daemon/client licensing and undisclosed wire protocol specs that prevent auditing or core embedding.
* Four-language stack maintenance cost (Go + Zig + Swift + Odin) and Go GC runtime overhead inside the PTY multiplexer.
* Unauthenticated resume injection risks — Sharbh treats untrusted PTY output as tainted, validates `OSC7577_TOKEN` per launch, and never executes auto-resume `argv` outside `Cedar` approval boundaries.
* Clean-room boundary: zero proprietary Rex binaries, code, or private protocol schemas are reused.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
