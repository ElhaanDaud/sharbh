# NanoClaw (`nanocoai/nanoclaw`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [nanocoai/nanoclaw](https://github.com/nanocoai/nanoclaw) *(renamed from `qwibitai/nanoclaw`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js (`~3k LOC` host process), Docker container-per-agent runtime (running Bun/Node agent SDK inside), SQLite mailbox files (`inbound.db`, `outbound.db`, `journal_mode=DELETE`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **NanoClaw** (`qwibitai/nanoclaw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nanocoai/nanoclaw` | SPDX `MIT` | release `v2026.11.0` | stars `31,334` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Node.js host process manages messaging adapters, SQLite queues, and Docker lifecycles. |
| **TUI** | None | Interacts primarily through chat apps (WhatsApp, Telegram, Slack, Discord). |
| **Desktop GUI** | None | No first-party desktop IDE or visual DAG shell. |
| **IDE** | None | Orchestrates headless coding-agent runners inside containers rather than editing surfaces. |
| **Web** | None | No built-in multi-tenant web dashboard in core `~3k LOC` runtime. |
| **Mobile** | Indirect | Reaches users through external mobile chat clients (WhatsApp, Telegram, Slack, Discord). |
| **Tablet** | Indirect | Accessible via third-party messaging apps. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Skills-over-features layout:** Extends channels and tools via modular skills (`.claude/skills/`, `.agents/skills/`) rather than bloating core host code.
* **Mandatory `journal_mode=DELETE`:** Explicitly disables SQLite WAL mode because `-shm` shared-memory files lose coherency across Docker VirtioFS host-container bind mounts.
* **OneCLI Agent Vault integration:** Pairs with outbound credential-vault wrappers so containers never store raw long-lived API keys.
* **Docker Sandboxes MicroVM mode:** Supports upgrading per-session containers to Docker Sandboxes microVMs for stronger kernel isolation.

---

## Core Concepts & Technical Mechanisms

NanoClaw is an `MIT`-licensed, security-first personal agent orchestrator (~3k LOC host) connecting messaging apps to isolated per-session agent containers via dual-file SQLite mailboxes.

* **Single host process:** Owns all messaging platform adapters (WhatsApp via Baileys, Telegram, Slack, Discord), network ingress, routing, and container lifecycle management.
* **Entity routing model:** Maps `messaging group -> agent group -> session` cleanly inside persistent queue tables.
* **`inbound.db` (Host -> Container):** Written strictly by the host; mounted **read-only** inside the container; carries `messages_in`, scheduled triggers, `destinations`, `session_routing`, and `delivered`.
* **`outbound.db` (Container -> Host):** Written strictly by the container runner; read **read-only** by the host; carries `messages_out`, `processing_ack` markers, and session state updates.
* **Single-writer-per-file invariant:** Eliminates lock contention and prevents a crashed or hostile container from corrupting host scheduling queues.
* **Cross-mount coherency (`journal_mode=DELETE`):** Avoids SQLite WAL `-shm` mmap desynchronization across Docker VirtioFS mounts where guest readers could otherwise freeze on stale snapshots.
* **Container-per-agent airlock:** Every active session runs inside its own Docker container (or Docker Sandbox MicroVM) with no direct access to chat-platform tokens or host APIs.
* **Minimal filesystem mounts:** Mounts only the session workspace read-write and shared skills/assets read-only inside each guest.
* **Credential secrecy via vault:** Delegates sensitive outbound API calls to host-side or OneCLI Agent Vault request-time injection instead of embedding raw keys in guests.
* **Compact auditable core:** Keeps core host logic around `~3k LOC` and pushes optional integrations into fork-friendly agent skills.

```mermaid
flowchart LR
    Chat["WhatsApp / Telegram / Slack / Discord"] --> Host["Node.js Host (~3k LOC, Owns Tokens)"]
    Host -- "rw" --> InDB["inbound.db (journal_mode=DELETE)"]
    InDB -- "ro mount" --> Container["Per-Session Docker / MicroVM Agent"]
    Container -- "rw" --> OutDB["outbound.db (journal_mode=DELETE)"]
    OutDB -- "ro read" --> Host
    Container -.minimal rw mount.-> WS["Session Workspace"]
```

---

## Release Notes and Feature Evolution

* **`v2026.11.0` (verified `2026-12-20`, `31,322` stars):** Renamed from `qwibitai/nanoclaw` to `nanocoai/nanoclaw` while preserving `MIT` licensing and active development.
* **VirtioFS SQLite hardening:** Standardized on `journal_mode=DELETE` dual-file mailboxes after diagnosing `-shm` snapshot freezing across container mounts.
* **Docker Sandboxes alignment:** Added guidance and integration paths for running agent sessions inside Docker Sandbox microVMs with Agent Vault credential injection.
* **Skills-over-features expansion:** Shifted new messaging channels and custom providers into `.claude/skills/` and `.agents/skills/` modules.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `inbound.db` | Per-session SQLite | Host `rw`, container `ro`, `journal_mode=DELETE` | Consolidated `EventBus` table in `srx-kernel.db` |
| `outbound.db` | Per-session SQLite | Container `rw`, host `ro`, `journal_mode=DELETE` | Push-wakeup UDS RPC (`worker` socket) |
| `processing_ack` | Queue schema | Marks consumed container messages | `idempotency_key` + `request_sha256` dedupe |
| Session workspace mount | Docker | Single directory mounted `rw`; skills `ro` | `srx-sandbox` Tier 2 / Tier 1 mount policy |
| OneCLI Agent Vault | Optional proxy | Injects outbound API credentials at request time | Built-in host credential-injecting egress proxy |
| `.agents/skills/` | Extensibility | Loads optional channels/tools as skills | Native `SKILL.md` + `WASI 0.3` / `MCP` |

---

## Developer Workflow Analysis

1. **Ingress:** Chat message or cron trigger hits the Node.js host process, which authenticates the sender and maps the target session.
2. **Queue write:** Host appends the event into that session's `inbound.db` (`journal_mode=DELETE`) and boots or wakes the session container.
3. **Isolated execution:** Container reads `inbound.db` read-only, runs the agent SDK against the mounted workspace, and appends replies/acks to `outbound.db`.
4. **Delivery:** Host polls `outbound.db` read-only and relays the agent response back to the originating chat platform.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `31,322` GitHub stars on `nanocoai/nanoclaw`, release `v2026.11.0`, pushed `2026-12-19`, SPDX `MIT`.
* **Codebase size:** Upstream highlights a compact `~3k LOC` core host process for rapid security auditing.
* **Latency & RAM:** Per-container boot latency, Docker daemon RSS, and SQLite `DELETE`-mode polling overhead remain `Unmeasured` inside Sharbh benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Strong airlock model:** Keeps chat-platform API keys, webhooks, and outbound routing exclusively on the host while confining runners to containers/microVMs.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `nanocoai/nanoclaw` as of `2026-12-20`; track Node.js, Baileys, and Docker/containerd runtime advisories.
* **Docker daemon tax (pain point):** Mandatory Docker per session adds startup latency, RAM overhead, and friction with native macOS toolchains (Xcode/Metal).
* **`2×N` fragmented DB files (pain point):** Two `DELETE`-mode SQLite files per session fragment backup, audit history, and transactional rollback across directories.
* **Polling latency (pain point):** Polling `DELETE`-mode databases gives up WAL concurrency and instant push wakeups.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Compact `~3k LOC` `MIT` core; clean single-writer-per-file SQLite mailbox invariant; strong host credential airlock; explicit VirtioFS `journal_mode=DELETE` rigor; `31,322` stars. |
| **Weaknesses** | Mandatory Node.js host + Docker daemon per session; `2×N` fragmented `DELETE`-mode DB files; polling latency; poor native macOS Xcode/Metal fit; lacks `Cedar` policies and blind holdouts. |
| **Opportunities** | Applying NanoClaw's credential-airlock discipline inside Sharbh's single-writer `srx-kernel.db` WAL + authenticated UDS RPC removes Docker and polling overhead completely. |
| **Threats** | Container-runtime complexity pushing developers toward daemonless native sandboxes (`Landlock`/Seatbelt); chat-adapter maintenance drift (e.g., unofficial WhatsApp libraries). |

### Strategic Takeaways

* **SO:** Preserve NanoClaw's strict host-credential airlock and single-writer queue discipline across `srxd` and `srx-sandbox`.
* **WO:** Replace `2×N` `DELETE`-mode SQLite files with one WAL-mode `srx-kernel.db` `EventBus` and push wakeups over `SO_PEERCRED`/`LOCAL_PEERCRED` UDS sockets.
* **ST:** Eliminate mandatory Docker daemons for local coding by defaulting to Tier 2 OS confinement (`Landlock`/Seatbelt) with optional Tier 1 microVMs.
* **WT:** Keep security logs in an append-only `srx-audit.db` decoupled from session rollbacks.

---

## Competitive Positioning and TCO

| Dimension | `NanoClaw` | `OpenClaw` | `Claude Code` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API spend | Open-source (`$0`) | Proprietary + API | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Node + Docker daemon + N containers | Heavyweight agent framework | Bun native | `<50 MB` `srxd`, zero Docker needed |
| **Offline / Air-Gap** | Possible with local model + Docker | Cloud-centric adapters | Cloud-only Anthropic | `AirgapLocal` default + local weights |
| **Extensibility** | Fork-friendly skills (`.agents/skills/`) | Large plugin surface | `SKILL.md` + hooks + MCP | `SKILL.md` + `MCP` + `WASI 0.3` |
| **Governance / Audit** | `~3k LOC` auditable host + vault | Broader attack surface | 5-layer policy locks | `Cedar` + `srx-audit.db` + `TrustRank` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Personal Agent Operator** | Message coding agents safely from phone chat apps. | Docker boot lag and fragmented `2×N` SQLite queues. | Low; `MIT` and standard `SKILL.md` skills. | Instant `<50 MB` `srxd` + native mobile/relay (`iroh`) + `srx-sandbox`. |
| **Security-Minded Engineer** | Audit every line of the host trust boundary in one sitting. | Giant agent frameworks hide privilege paths. | Low; clear single-writer contract maps directly. | Clean single-writer `srx-kernel.db` + audited `srx-sandbox-sys`. |
| **macOS Developer** | Run isolated agents alongside native Xcode/Metal builds. | Linux Docker containers cannot run native macOS toolchains. | Low when using Seatbelt / `apple/containerization`. | Native OS confinement tiers without mandatory Docker Desktop. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized chat sender triggers container execution. | Host authenticates platform senders before `inbound.db` write. | No local `Cedar` identity/role checks across channels. |
| **Tampering** | Compromised container corrupts host scheduling DB. | `inbound.db` mounted `ro`; container writes only `outbound.db`. | Workspace directory writes still rely on host review. |
| **Repudiation** | Session deletes its own `outbound.db` hiding actions. | Host reads replies and controls container lifecycle. | No separate append-only hash-chained `srx-audit.db`. |
| **Information Disclosure** | Container steals chat-platform tokens or API keys. | Tokens stay on host; Agent Vault injects outbound creds. | Needs uniform `TrustRank` tainting across chat payloads. |
| **Denial of Service** | Container fills `outbound.db` or spawns runaway forks. | Per-session container boundary limits blast radius. | Requires explicit disk/CPU/PID cgroup caps and breakers. |
| **Elevation of Privilege** | Container escape via shared Docker kernel. | Supports Docker Sandboxes MicroVM escalation. | Default container mode shares kernel; needs explicit badges. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Accidentally switching back to WAL mode** | High | Medium | Frozen guest reads on VirtioFS `-shm` | Integration test / stale queue | Enforce `DELETE` for bind mounts or use UDS IPC. |
| **Docker daemon crash or update stall** | Medium | Medium | All active agent sessions halt | Healthcheck / spawn error | Restart daemon; Sharbh avoids mandatory Docker. |
| **Unofficial chat adapter breakage** | Low | High | Messaging channel stops ingesting | Adapter error logs | Update adapter skill; Sharbh keeps `iroh` first-party. |
| **Fragmented session DB backup gap** | Medium | Medium | Lost reply/ack history on disk failure | Backup verification | Consolidate into one WAL `srx-kernel.db` + `srx-audit.db`. |
| **Malicious prompt via group chat** | High | Medium | Unwanted workspace edits inside container | Workspace diff review | Add `Cedar` action gates + `TrustRank` taint tags. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious personal agent operators and macOS/Linux developers who trigger coding agents from chat apps inside auditable containers. |
| **Positioning & Messaging** | Markets an auditable `~3k LOC` `MIT` orchestrator (`v2026.11.0`, `31,334` stars) that airlocks messaging tokens from container-isolated agent runners. |
| **Distribution & Acquisition Channels** | Distributes via `nanocoai/nanoclaw` (formerly `qwibitai/nanoclaw`), `nanoclaw.dev`, fork-friendly `.agents/skills/`, and Docker Sandboxes guides. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source code at zero cost alongside BYO API spend and optional OneCLI Agent Vault; commercial monetization stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses developer fork-and-run adoption: clone the `~3k LOC` host, attach WhatsApp/Telegram/Slack/Discord adapters, and mount per-session Docker containers. |
| **Ecosystem, Partnerships & Moats** | Builds community traction via `.claude/skills/` and `.agents/skills/` extensions, OneCLI Agent Vault, and Docker Sandboxes MicroVM alignment. |
| **Retention, Expansion & Risks** | Retains users via simple auditability; mandatory Docker daemon overhead, `2×N` `DELETE`-mode SQLite polling, and unofficial chat-adapter breakage slow scale. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target macOS/Xcode developers blocked by Linux-only Docker containers and operators tired of `2×N` `DELETE`-mode SQLite polling lag.
* **Migration & proof-of-value motion:** Keep NanoClaw's host credential airlock and `.agents/skills/` packs while moving queues into WAL `srx-kernel.db` (`EventBus`) and `<50 MB` `srxd`. Run `srx-sandbox` (`Landlock`/Seatbelt/`Firecracker`/`apple/containerization`), `srx-audit.db`, and `iroh` relay.
* **Counter-messaging:** Container-per-turn polling and unofficial messaging libraries break under real engineering workloads; Sharbh enforces NanoClaw's trust airlock natively in Rust with `Cedar` and `TrustRank x ActionRisk`.

---

## How Sharbh Surpasses or Uses This

### What Makes NanoClaw Effective Today

* Small, auditable (`~3k LOC`) `MIT` architecture delivering a strict trust airlock between host messaging/credentials and isolated agent containers, backed by single-writer-per-file queues.

### How Sharbh Outperforms or Uses It

* **Consolidated `EventBus` inside `srx-kernel.db` (WAL):** Replaces `2×N` `DELETE`-mode SQLite files with one single-writer SQLite WAL table plus push wakeups over authenticated Unix-socket RPC (`client`/`worker`/`admin` with `SO_PEERCRED`/`LOCAL_PEERCRED`), transactional `idempotency_key` + `request_sha256` dedupe, and `UNIQUE WHERE released_at IS NULL` single-lease claiming.
* **Daemonless native Rust isolation:** Keeps NanoClaw's credential airlock via `srx-sandbox` Tier 2 (`Landlock` + `seccompiler` on Linux; best-effort Seatbelt on macOS) and optional Tier 1 microVMs (`Firecracker` / `apple/containerization`), keeping all secrets in the host egress proxy.
* **Cohesive audit trail & low RSS:** Writes immutable security events into append-only `srx-audit.db` unaffected by `HolisticCheckpoint` rollbacks, keeping idle `srxd` RSS under `<50 MB`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory Docker daemon requirement and Node.js host dependency for local agent turns.
* Polling `journal_mode=DELETE` SQLite mailboxes duplicated as `2×N` files across session directories.
* Absence of fine-grained `Cedar` capability policies, `TrustRank × ActionRisk` memory non-amplification, or Task DAG IR scheduling.

---

## Primary Sources

* [nanocoai/nanoclaw GitHub repository](https://github.com/nanocoai/nanoclaw)
* [NanoClaw Architecture Website](https://nanoclaw.dev/)
* [NanoClaw Releases (`v2026.11.0`)](https://github.com/nanocoai/nanoclaw/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
