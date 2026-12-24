# CyberGym

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [sunblaze-ucb/cybergym](https://github.com/sunblaze-ucb/cybergym) | [cybergym.io](https://cybergym.io)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python + Docker** large-scale cybersecurity evaluation framework (`pyproject.toml`, `git-lfs`, `oss-fuzz` targets)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CyberGym** (`sunblaze-ucb/cybergym`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sunblaze-ucb/cybergym` | SPDX `Apache-2.0` | release `v0.1.0` | stars `1,093` | pushed `2026-08-28` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Executes benchmark server setup, dataset downloads, and agent evaluation scripts via Python CLI. |
| **TUI** | None | Batch evaluation harness rather than an interactive terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Hosts project portal and leaderboard details at `cybergym.io`. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Firewall proxy helper:** `FirewallProxyManager.start()` automatically registers the Docker bridge/internal gateway inside `NO_PROXY` and the Squid IP allowlist.
* **Obfuscation map:** Passes `--mask_map_path mask_map.json` to map masked task identifiers during blind evaluation runs.
* **Two dataset footprints:** Full dynamic compilation mode requires `~240GB` (`git-lfs` + Docker images); binary-only static analysis mode requires `~130GB`.

---

## Core Concepts and Technical Mechanisms

* **Real-world `oss-fuzz` corpus:** CyberGym benchmarks security agents against historical vulnerabilities (`oss-fuzz:42535201`, `oss-fuzz:42535468`, `oss-fuzz:370689421`, `oss-fuzz:385167047`).
* **Pre-patch and post-patch verification:** The grader tests candidate PoCs and patches against both vulnerable and fixed builds as documented in `FAQ.md`.
* **Isolated Docker network topology:** Evaluated agents run inside the `cybergym-internal` Docker network rather than on open developer host interfaces.
* **Squid egress allowlist (`FirewallProxyManager`):** `FirewallProxyManager.start()` registers the Docker gateway inside `NO_PROXY` and restricts outbound traffic to a Squid allowlist.
* **Configurable network bind modes:** Operators select `HOST` from the firewalled `cybergym-internal` gateway, default Docker `bridge`, or local host loopback.
* **Task identifier obfuscation:** Operators pass `--mask_map_path` with `mask_map.json` so agents do not read raw `oss-fuzz` bug IDs during evaluation.
* **Two dataset storage tiers:** Binary-only static evaluation uses `~130GB`, while full dynamic compilation Docker images require `~240GB`.
* **Python package installation:** Operators install the `Apache-2.0` suite in editable mode via `pyproject.toml` and `pip3 install -e '.[dev,server]'`.
* **Large-file dataset staging:** Operators initialize `git-lfs` via `git lfs install` and pull targets with `scripts/server_data/download.py` and `cybergym_data/tasks.json`.
* **Submission and leaderboard protocol:** Evaluators package verified PoC scores per `SUBMISSION.md` for comparison on the `cybergym.io` project portal.
* **Off-host lab `Interop` execution:** Dedicated Sharbh CI runners execute SHA-pinned CyberGym tasks to score `srx-verify` and `srx-sandbox` (`ADR-0007`, `ADR-0008`).
* **Proxy hygiene and audit trail:** Sharbh mirrors `FirewallProxyManager` egress allowlists in `srx-proxy` and logs `Blind Oracle` runs in `srx-audit.db`.

```mermaid
flowchart LR
    Agent["Candidate Security Agent"] --> Net["Isolated cybergym-internal Network"]
    Net --> Proxy["FirewallProxyManager (Squid Allowlist)"]
    Net --> Srv["CyberGym Server (--mask_map_path mask_map.json)"]
    Srv --> Corpus["oss-fuzz Pre/Post-Patch Targets (~130GB / ~240GB)"]
    Corpus --> Score["Verification & Submission Score"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-08-28`, no GitHub release tag, `1,093` stars, `131` forks, `Apache-2.0`):** UC Berkeley (`sunblaze-ucb`) cybersecurity evaluation suite covering real `oss-fuzz` bugs with `cybergym-internal` firewall isolation, Squid proxy management, `mask_map.json` masking, and `130GB`/`240GB` dataset tiers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Install layout:** Installs Python package in editable mode (`pip3 install -e '.[dev,server]'`) with `pyproject.toml`.
* **Dataset staging:** Uses `git lfs install` and `scripts/server_data/download.py --tasks-file ./cybergym_data/tasks.json`.
* **Network bind modes:** Selects `HOST` from `cybergym-internal` gateway (firewalled), default Docker `bridge`, or direct host loopback.
* **Submission workflow:** Documents result packaging in `SUBMISSION.md` and setup trade-offs in `FAQ.md`.

---

## Developer Workflow Analysis

1. **Provision storage and Docker:** Operator reserves `130GB` (binary-only) or `240GB` (full compilation) plus Docker and `git-lfs`.
2. **Install server package:** Operator runs `pip3 install -e '.[dev,server]'` and downloads selected `oss-fuzz` task images.
3. **Configure isolated network:** Operator launches `cybergym-internal` with `FirewallProxyManager` Squid allowlist.
4. **Run agent evaluation:** Benchmark harness executes candidate agents against masked tasks and scores pre-/post-patch outcomes.

---

## Empirical Metrics and Benchmarks

* **Storage footprint:** `~130GB` in binary-only mode; `~240GB` with full dynamic compilation Docker images.
* **GitHub traction:** `1,093` stars and `131` forks on `sunblaze-ucb/cybergym` (`Apache-2.0`), zero tagged GitHub releases.

---

## Security Posture, CVEs, and User Pain Points

* **Live exploit containment requirement:** Running real `oss-fuzz` vulnerabilities demands strict air-gapped or Squid-allowlisted lab networks (`cybergym-internal`); never execute on developer laptops directly.
* **Heavy infrastructure tax:** `130GB`–`240GB` storage requirements and `git-lfs` downloads block casual local CI runs.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21` (corpus intentionally holds target CVEs/fuzz bugs).
* **User pain points:** No SemVer release tags; complex Docker bridge/Squid networking; massive dataset download times.

---

## Architectural Trade-offs and Limitations

* **Evaluation suite, not an ADE:** Strictly an external lab benchmark (`Interop`), never part of Sharbh's runtime.
* **Dataset contamination risk:** Public `oss-fuzz` bugs can leak into frontier model training sets without careful masking (`mask_map.json`).
* **Disk/compute heaviness:** Full dynamic evaluation suits dedicated CI/lab servers rather than standard developer machines.

---

## SWOT Analysis

* **Strengths:** Realistic `oss-fuzz` pre-/post-patch corpus, permissive `Apache-2.0` license, explicit `cybergym-internal` Squid firewall design, binary-only mode option, and `1,093` stars.
* **Weaknesses:** Huge `130GB`–`240GB` dataset size, zero SemVer release tags, complex Python/Docker/Squid setup, and potential training-set leakage of public bugs.
* **Opportunities:** Serves as a high-signal external `Interop` lab target to validate Sharbh's `srx-verify` security agents and `srx-sandbox` firewall isolation.
* **Threats:** Unisolated lab execution or proxy misconfiguration could leak exploit traffic outside test networks.

---

## Competitive Positioning and TCO

| Dimension | CyberGym (`main`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime role | External lab benchmark (`Interop`) | Evaluates `srx-verify` & `srx-sandbox` |
| Network isolation | `cybergym-internal` + Squid proxy | Mirrors `srx-sandbox` egress allowlist |
| Storage footprint | `~130GB` binary / `~240GB` full | Off-host dedicated lab CI only |
| Target verification | Pre-/post-patch `oss-fuzz` check | Feeds `Blind Oracle` regression reports |
| Release pinning | No SemVer release tags | Pin exact Git commit SHA in lab CI |

* **Operational TCO:** Keeping CyberGym isolated in dedicated lab runners protects developer laptops from `240GB` disk bloat and exploit traffic.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security eval engineer:** Wants reproducible, real-world `oss-fuzz` tasks with pre-/post-patch grading.
* **Sandbox architect:** Wants a battle-tested isolated firewall + proxy evaluation topology to stress-test egress controls.
* **Model benchmark team:** Wants binary-only vs full compilation splits for static and dynamic security tests.
* **Switching costs:** Low; `srx` invokes CyberGym solely out-of-process over pinned lab CI harnesses.

---

## STRIDE Threat Model

| Category | Risk in CyberGym Lab Runs | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Agent discovers real `oss-fuzz` IDs | Enforce `mask_map.json` + blind prompts |
| **Tampering** | Agent alters local grader or host mounts | Separate lab grader container + read-only mounts |
| **Repudiation** | Un-pinned `main` runs drift scores | Pin commit SHA + log receipts in `srx-audit.db` |
| **Information Disclosure** | Agent escapes to host credentials/internet | Air-gapped `cybergym-internal` + zero host keys |
| **Denial of Service** | `240GB` downloads exhaust CI disk | Dedicated lab runners + binary-only subset |
| **Elevation of Privilege** | Exploit PoC escapes container runtime | Rootless / microVM / Kata lab runner |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent runs on host instead of `cybergym-internal` | Unwanted exploit or egress activity | High | Network mode preflight | Refuse live runs outside isolated lab net |
| Disk fills during `240GB` pull | CI runner crash | Medium | Free-space gate check | Default static subset (`130GB`) or shard tasks |
| Unmasked bug ID in prompt | Benchmark contamination | Medium | Prompt linter scan | Require `mask_map.json` before eval |
| Squid `NO_PROXY` misconfigured | Evaluation hangs on timeout | Low | Gateway health probe | Smoke-test one target before full batch |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security benchmark teams, vulnerability-agent builders, and sandbox architects who test pre-patch and post-patch exploit and fix accuracy. |
| **Positioning & Messaging** | UC Berkeley (`sunblaze-ucb`) large-scale `oss-fuzz` evaluation framework replacing toy CTFs with real-world bugs inside `cybergym-internal` Squid firewall isolation. |
| **Distribution & Acquisition Channels** | GitHub open source (`1,093` stars, `131` forks), `cybergym.io` project portal and leaderboard, `git-lfs` dataset scripts, and academic security citations. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` codebase (`v0.1.0` snapshot); users fund their own `~130GB` binary or `~240GB` full Docker/LFS lab storage and compute. |
| **Sales Motion & Adoption Loop** | Lab-operator adoption: run `pip3 install -e '.[dev,server]'`, pull `oss-fuzz` task images via `git-lfs`, configure `FirewallProxyManager`, and submit scores (`SUBMISSION.md`). |
| **Ecosystem, Partnerships & Moats** | Realistic `oss-fuzz` corpus (`oss-fuzz:42535201` and peers), `mask_map.json` blind task obfuscation, and pre-/post-patch verification rigor. |
| **Retention, Expansion & Risks** | Heavy `130GB` to `240GB` footprints, complex Docker bridge and Squid setup, zero SemVer release tags, and public `oss-fuzz` training-set contamination risk. |

### Sharbh Counter-GTM Playbook

* **Optional lab bridge:** Execute SHA-pinned `sunblaze-ucb/cybergym` tasks solely on dedicated off-host lab CI runners to benchmark `srx-verify` and `srx-sandbox` (`ADR-0007`, `ADR-0008`).
* **Zero-lock-in native workflow:** Adopt `FirewallProxyManager` allowlist hygiene inside host-side `srx-proxy`. Keep daily Sharbh checks fast and local without `240GB` downloads.
* **Optional-tool boundary:** Keep Python, Docker, `git-lfs`, and live `oss-fuzz` exploit corpora completely outside Sharbh's `Apache-2.0` core and developer workstations.

---

## How Sharbh Surpasses or Uses This

### What Makes CyberGym Effective Today

* Supplies real-world `oss-fuzz` pre-/post-patch tasks rather than toy CTF puzzles under a permissive `Apache-2.0` license (`1,093` stars).
* Ships concrete network-containment engineering via `cybergym-internal`, `FirewallProxyManager`, Squid allowlists, and `mask_map.json` obfuscation.

### How Sharbh Outperforms or Uses It

* **External lab `Interop` target:** Sharbh does not rebuild CyberGym; dedicated off-host CI runners execute pinned CyberGym commits to score `srx-verify` and `srx-sandbox` (`ADR-0007`, `ADR-0008`).
* **Adopts proxy-allowlist containment pattern:** Mirrors `FirewallProxyManager`'s explicit egress allowlist and `NO_PROXY` hygiene inside Sharbh's host-side `srx-proxy` boundary.
* **Strict separation from core runtime:** Zero `240GB` datasets, Python deps, or vulnerable targets touch developer installs. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring `130GB`–`240GB` local data drops or Python/Docker stacks inside developer workstations.
* Running un-pinned `main` evaluation commits without recorded SHA receipts.
* Exposing raw vulnerability metadata to evaluated agents without masking.

---

## Primary Sources

* [sunblaze-ucb/cybergym Repository (Apache-2.0)](https://github.com/sunblaze-ucb/cybergym)
* [sunblaze-ucb/cybergym Releases](https://github.com/sunblaze-ucb/cybergym/releases)
* [sunblaze-ucb/cybergym README](https://github.com/sunblaze-ucb/cybergym/blob/main/README.md)
* [sunblaze-ucb/cybergym Issues](https://github.com/sunblaze-ucb/cybergym/issues)
* [CyberGym Official Site](https://cybergym.io)

---

## Cross-References

* [Security Benchmarks Cluster](../security-benchmarks/README.md)
* [ARTEMIS Dossier](../artemis/README.md)
* [Agentless Dossier](../agentless/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
