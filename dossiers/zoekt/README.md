# Zoekt

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [sourcegraph/zoekt](https://github.com/sourcegraph/zoekt)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Go** trigram inverted-index code search daemons (`zoekt-indexserver`, `zoekt-webserver`, `.idx` shards, `Universal Ctags`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zoekt**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sourcegraph/zoekt` | SPDX `Apache-2.0` | stars `2,151` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zoekt-indexserver`, `zoekt-webserver`, `zoekt-git-index`, and query CLIs. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Editors query remote `zoekt-webserver` instances over `HTTP`/`gRPC`. |
| **Web** | Full | Built-in web search UI on `:6070` plus JSON `/api/search` (`-rpc`). |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Server flags:** `zoekt-webserver -index /data/index -listen :6070 -rpc -ssl_cert <pem> -ssl_key <key>`; `zoekt-indexserver -data_dir ~/.zoekt -mirror_config <json>`.
* **Shard-merging env vars:** `SRC_DISABLE_SHARD_MERGING`, `SRC_MERGE_INTERVAL` (`8h`), `SRC_MERGE_TARGET_SIZE` (`1000` MiB), `SRC_MERGE_MIN_SIZE` (`800` MiB), and `SRC_VACUUM_INTERVAL` (`24h`).
* **Official container:** `ghcr.io/sourcegraph/zoekt` bundles both binaries, `git`, and `Universal Ctags`.

---

## Core Concepts & Technical Mechanisms

Zoekt (`sourcegraph/zoekt`, originated at Google and maintained by Sourcegraph) is a fast **trigram inverted-index** code search engine in `Go` built for sub-millisecond substring and regex queries across massive multi-repository mirrors.

* **Positional trigram index (`.idx` shards):** Indexes `3`-byte substrings with line/offset metadata so regex queries skip untouched files and scan only matching candidates.
* **Compound shard merging:** Merges small repo shards into larger compound shards (`800`–`1000` MiB) to curb memory overhead across thousands of repos.
* **Tombstone cleanup & vacuuming:** Marks superseded repository versions with tombstones until periodic vacuum passes (`24h`) reclaim disk and RAM.
* **Indexer daemon (`zoekt-indexserver`):** Clones, mirrors, and re-indexes repos from `GitHub`, `GitLab`, `Gerrit`, or local paths using `-data_dir` and `-mirror_config`.
* **Query server (`zoekt-webserver`):** Loads `.idx` shards into memory and serves HTML UI, JSON `/api/search` (`-rpc`), and `gRPC` queries on `:6070`.
* **Rich query DSL:** Supports `repo:`, `branch:`, `lang:`, `file:`, regex, symbol (`sym:`), and boolean ranking filters.
* **`Universal Ctags` symbol extraction:** Bundles `Universal Ctags` inside official container images (`ghcr.io/sourcegraph/zoekt`) for lightweight symbol-aware ranking.
* **`TLS` hosting flags:** Supports direct `HTTPS` termination via `-ssl_cert` and `-ssl_key` flags.
* **Multi-branch indexing:** Tracks multiple branches per repository concurrently inside shared `.idx` shards without duplicating working trees.
* **Enterprise mirror focus:** Optimized for persistent org mirrors rather than ephemeral local agent `CoW` worktrees.

```mermaid
flowchart LR
    Hosts["GitHub / GitLab / Gerrit Mirrors"] --> Idx["zoekt-indexserver (Go + Universal Ctags)"]
    Idx --> Shards[".idx Compound Shards (800-1000 MiB)"]
    Shards --> Web["zoekt-webserver (:6070 / -rpc / gRPC)"]
    Web --> Agent["Sharbh srx-index (Opt-In Remote Interop)"]
    Local["Local Repo / CoW Worktrees"] --> Native["ripgrep + SQLite FTS5 + sqlite-vec (Default)"]
```

---

## Release Notes and Feature Evolution

* **Continuous maintenance (`2,149` stars, pushed `2026-12-17`):** Active `Apache-2.0` `Go` daemons shipping compound shard merging, tombstone vacuuming, `gRPC`, and `ghcr.io/sourcegraph/zoekt` containers.
* **Shard-tuning defaults:** Targets `800`–`1,000` MiB compound shards every `8h` with `24h` vacuum intervals.
* **Sharbh intake status (verified `2026-12-20`):** Optional remote **`Interop`** solely for orgs already hosting large multi-repo mirrors.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `zoekt-webserver -rpc -listen :6070` | Server | HTML UI, JSON `/api/search`, `gRPC` | Opt-in remote `Interop` target |
| `-ssl_cert` / `-ssl_key` | TLS | Direct HTTPS termination | Require TLS + reverse-proxy auth |
| `SRC_MERGE_TARGET_SIZE` / `MIN_SIZE` | Env var | `1000` / `800` MiB (`8h` interval) | Remote server tuning only |
| `SRC_VACUUM_INTERVAL` | Env var | `24h` tombstone cleanup | N/A on local `ripgrep`/`FTS5` |
| `repo:` / `branch:` / `sym:` | Query DSL | Multi-repo & symbol filters | Tag hits with commit hash in `srx-index` |

---

## Developer Workflow Analysis

1. **Default solo/local flow:** `srx-index` runs in-process `ignore`/`ripgrep` scans plus AST-chunked `SQLite` `FTS5` and `sqlite-vec` hybrid `RRF` with zero external daemons.
2. **Optional enterprise flow:** Team already operating `zoekt-indexserver`/`zoekt-webserver` points `srx-index` at the authenticated `HTTPS`/`gRPC` endpoint.
3. **Tag provenance:** `srx-index` stamps every remote Zoekt hit with branch and commit hash so agents never confuse mirror results with dirty local `CoW` worktree edits.
4. **Stay lean:** Solo laptops never pull `Go` search containers or `Universal Ctags`.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** Holds `2,149` GitHub stars with active commits pushed `2026-12-17`.
* **Default shard-tuning parameters:** Compound shard merge targets `800`–`1,000` MiB every `8h`, with vacuum sweeps every `24h`.
* **Measured local parity:** Upstream focuses on gigabyte-scale multi-repo mirrors; Sharbh tracks zero solo-laptop RSS advantage over in-process `ripgrep`/`FTS5` (`Unmeasured` single-repo overhead vs. ephemeral worktree churn).

---

## Security Posture, CVEs, and User Pain Points

* **External `Go` daemon stack:** Cannot be embedded inside pure-Rust `srx-index`; requires operating separate indexer and query servers plus `Universal Ctags`.
* **Worktree churn mismatch (pain point):** Rebuilding `.idx` shards across dozens of rapidly mutating agent `CoW` worktrees wastes CPU compared to direct `ignore`/`ripgrep` scans.
* **Memory-mapped shard RAM cost (pain point):** Serving large organization mirrors loads huge `.idx` shards into resident memory—unsuitable for solo laptops.
* **Mirror-staleness confusion:** Agents querying a Zoekt mirror risk reading an older indexed commit and missing unsaved local edits.
* **Unauthenticated `:6070` defaults:** Exposes full multi-repo source search unless protected behind reverse-proxy auth or `TLS` (`-ssl_cert`/`-ssl_key`).
* **CVEs and advisories:** No specific NVD CVE entries verified for `sourcegraph/zoekt` as of `2026-12-20`; unauthenticated exposure remains the top deployment risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proven `Apache-2.0` sub-millisecond trigram regex search (`2,149` stars); compound shard merging (`800`–`1,000` MiB); multi-repo DSL (`repo:`, `sym:`). |
| **Weaknesses** | Heavy external `Go` daemon + `Universal Ctags`; high mmap shard RAM; poor fit for ephemeral `CoW` worktrees; unauthenticated `:6070` default. |
| **Opportunities** | Querying operator-hosted Zoekt mirrors via optional remote `Interop` in `srx-index` with explicit branch/commit provenance tags. |
| **Threats** | Exposed unauthenticated `:6070` source search leaking org code and agents editing against stale indexed commits. |

### Strategic Takeaways

* **SO:** Keep local search zero-daemon using in-process `ignore`/`ripgrep` + `SQLite` `FTS5` + `sqlite-vec` hybrid `RRF` (`FF-IDX-001`).
* **WO:** Connect `srx-index` to operator-managed `zoekt-webserver` over authenticated `TLS`/`gRPC` strictly as opt-in enterprise `Interop`.
* **ST:** Exclude `Go` search daemons and `Universal Ctags` from solo Sharbh installs (`ADR-0001`, `ADR-0006`).
* **WT:** Stamp every remote Zoekt hit with branch and commit hash so agents never confuse mirror hits with dirty local worktrees.

---

## Competitive Positioning and TCO

| Dimension | `Zoekt` (Remote `Interop`) | Local `ripgrep` + `FTS5` | `Sharbh` (`srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (extra ops cost) | Permissive pure Rust | `MIT` core (`$0`) | Zero daemon tax |
| **Idle Footprint** | `Go` daemons + huge `.idx` RAM | Zero daemon overhead | Inside `<50 MB` `srxd` | Laptop-friendly |
| **Offline / Air-Gap** | Self-hostable mirror | Fully local instant | Full `AirgapLocal` default | Local-first |
| **Scale Sweet Spot** | Multi-GB multi-repo org | Single/medium + worktrees | Both (hybrid opt-in) | Fresh edits |
| **Sharbh Status** | Optional remote `Interop` | Primary local default | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise Search Admin** | Query multi-GB repo mirrors fast. | Connecting coding agents safely. | Zero; reuse existing `:6070` server. | Authenticated `srx-index` `Interop`. |
| **Solo Laptop Developer** | Search local code + dirty diffs. | `Go` daemon & `.idx` mmap bloat. | Zero; no container required. | In-process `ripgrep` + `FTS5`. |
| **Security Engineer** | Protect org source search APIs. | Default `:6070` lacks auth/TLS. | Low; put behind TLS/SSO proxy. | Fail-closed egress + commit tags. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue server fakes remote Zoekt hits. | `TLS` (`-ssl_cert`/`-ssl_key`). | Pin server cert + auth token. |
| **Tampering** | Stale mirror deceives agent refactoring. | Explicit mirror refresh. | Stamp branch + commit hash on hits. |
| **Repudiation** | Unlogged cross-repo source queries. | Reverse-proxy access logs. | Audit queries in `srx-audit.db`. |
| **Information Disclosure** | Open `:6070` exposes entire org code. | Manual reverse-proxy auth. | Require `TLS` + auth in `Interop`. |
| **Denial of Service** | Expensive regex spikes server memory. | Shard-merge/vacuum tuning. | Query timeout + result cap in `srxd`. |
| **Elevation of Privilege** | Vulnerable `Universal Ctags` parser in image. | Container boundary. | Never bundle `Ctags` in Sharbh. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unauthenticated `:6070` org code leak** | Critical | Medium | Full multi-repo exposure | Exposure scan | Mandate `TLS` + auth reverse proxy. |
| **Agent acts on stale mirror commit** | High | High | Wrong/conflicting patch | Hash mismatch | Stamp commit hash + verify local file. |
| **Mmap `.idx` RAM spikes on laptop** | Medium | High | Laptop swap / OOM | RSS alert | Keep solo repos on `ripgrep` + `FTS5`. |
| **Worktree churn stalls re-indexing** | Medium | High | CPU waste / stale hits | Index lag | Scan dirty worktrees with `ripgrep`. |
| **Remote Zoekt outage breaks search** | Low | Medium | Enterprise query error | Timeout | Fall back cleanly to local `srx-index`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering and developer productivity teams that operate multi-gigabyte, multi-repository code mirrors (`GitHub`, `GitLab`, `Gerrit`) across large organizations. |
| **Positioning & Messaging** | Presents `Zoekt` as a sub-millisecond `Go` trigram inverted-index search engine built for multi-branch regex and `sym:` queries across massive mirrors. |
| **Distribution & Acquisition Channels** | `sourcegraph/zoekt` GitHub repository (`2,151` stars, pushed `2026-12-17`), official `ghcr.io/sourcegraph/zoekt` containers with `Universal Ctags`, and Sourcegraph server stacks. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source server daemons (`zoekt-indexserver`, `zoekt-webserver`, `zoekt-git-index`), funded by enterprise Sourcegraph deployments (`Commercial pricing Undisclosed`). |
| **Sales Motion & Adoption Loop** | Infra admins configure `-mirror_config`, tune `800`–`1000` MiB compound shards (`8h` merge, `24h` vacuum), enable `-ssl_cert`/`-ssl_key`, and expose `:6070` web, `/api/search` (`-rpc`), or `gRPC`. |
| **Ecosystem, Partnerships & Moats** | Rich search DSL (`repo:`, `branch:`, `lang:`, `file:`, `sym:`), `Universal Ctags` symbol rank, multi-branch `.idx` shards, and Sourcegraph heritage. |
| **Retention, Expansion & Risks** | Multi-GB cross-repo speed keeps org mirrors sticky, while high mmap `.idx` RAM cost, `CoW` worktree churn waste, stale mirror hits, and unauthenticated `:6070` defaults hinder local IDE use. |

### Sharbh Counter-GTM Playbook

* **Optional enterprise bridge positioning:** Connect `srx-index` to operator-managed `zoekt-webserver` endpoints over authenticated `TLS`/`gRPC` (`FF-IDX-001`, `ADR-0005`) when orgs already host multi-GB mirrors. Stamp every hit with branch and commit hash.
* **Zero-lock-in local-first workflow:** Default solo laptops and dirty `CoW` worktrees to in-process `ignore`/`ripgrep` scans plus AST-chunked `SQLite` `FTS5` and `sqlite-vec` hybrid `RRF` inside `<50 MB` `srxd` (`ADR-0002`, `ADR-0003`, `ADR-0004`). Fall back cleanly if remote search times out.
* **Clean boundary messaging:** Keep `Go` daemons and `Universal Ctags` out of Sharbh's `MIT` installs (`ADR-0001`, `ADR-0006`, `ADR-0008`). Treat remote `Zoekt` mirrors as optional context rather than a local prerequisite.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven `Apache-2.0` sub-millisecond trigram regex search across multi-gigabyte, multi-repository organization mirrors with compound shard merging.

### How Sharbh Outperforms or Uses It

* **Optional remote `Interop`:** `srx-index` queries an operator-managed `zoekt-webserver` over HTTP/gRPC solely when an enterprise already hosts a large multi-repo mirror—tagging every result with branch and commit hash (`ADR-0001`, `ADR-0005`, `ADR-0006`, `FF-IDX-001`).
* **Zero-ops local default:** Solo laptops and single/medium repos run in-process `ignore`/`ripgrep` scans plus AST-chunked SQLite FTS5 and `sqlite-vec` hybrid RRF—zero Go daemons required (`ADR-0002`, `ADR-0003`, `ADR-0004`).
* **Fresh worktree consistency:** Never confuses remote mirror hits with dirty local CoW worktree edits (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Go search daemon or `Universal Ctags` container on solo developer laptops.
* Returning stale remote mirror results without explicit commit provenance tags.

---

## Primary Sources

* [sourcegraph/zoekt GitHub repository](https://github.com/sourcegraph/zoekt)
* [Sourcegraph shard merging documentation](https://sourcegraph.com/docs/admin/code_search/zoekt/shard_merging)
* [Zoekt Go package reference](https://pkg.go.dev/github.com/sourcegraph/zoekt)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
