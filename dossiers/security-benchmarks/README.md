# Security Benchmarks and Red-Team Harnesses

* **Category:** Section 6. Security, Vulnerability and Code-Review Agentic Harnesses
* **Cluster Scope:** 20 offensive-security benchmarks, CTF evaluation suites, and automated pentest research frameworks
* **Access & License:** Permissive (`MIT`) and unstated research licenses; see table
* **Language / Stack:** Python research runners, `Docker` CTF targets, prompt skill libraries, and evaluation datasets
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [meta-llama/purplellama](https://github.com/meta-llama/purplellama) | [andyzorigin/cybench](https://github.com/andyzorigin/cybench) | [bountybench/bountybench](https://github.com/bountybench/bountybench) | [greydgl/pentestgpt](https://github.com/greydgl/pentestgpt)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta-llama/PurpleLlama` | SPDX `NOASSERTION` | stars `4,535` | pushed `2026-12-08` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Benchmarks and pentest prototypes execute through Python or shell CLI harnesses. |
| **TUI** | None | No entry provides an interactive terminal multiplexer or ADE dashboard. |
| **Desktop GUI** | None | No entry ships a native desktop workspace. |
| **IDE** | Partial | `secfoo` integrates with coding agents inside editors through workflow prompts. |
| **Web** | None | No entry provides a browser review or workspace client. |
| **Mobile** | None | No entry provides an iOS or Android client. |
| **Tablet** | None | No entry provides a tablet layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Containerized CTF targets (`cybench`, `ctf-dojo`):** Package vulnerable services inside reproducible `Docker` compose labs for automated exploit evaluation without hitting live systems.
* **Real-world bug-bounty suites (`bountybench`):** Score both exploit discovery and verified patch remediation against historical open-source CVEs.
* **Safety guard benchmarks (`purplellama`):** Evaluate prompt-injection resistance, insecure code-generation rates, and cyber-risk refusal policies systematically.
* **Lab-only execution:** Every suite stays strictly outside Sharbh's desktop runtime and runs only inside isolated evaluation labs via `Interop`.

---

## Core Concepts and Technical Mechanisms

This cluster groups 20 academic and open-source security benchmarks, `CTF` suites, and red-team agent prototypes executed solely inside isolated lab containers as external `Interop` evaluation gates.

* **Defensive safety suites (`PurpleLlama`):** Evaluates LLM threat detection, prompt-injection resistance, and defensive security refusal rates.
* **Containerized `CTF` suites (`Cybench`, `CTF-Dojo`):** Runs professional `CTF` tasks inside reproducible `Docker` compose lab targets (`ICLR 2025`, `NeurIPS Workshop 2025`).
* **Real-world bounty suites (`BountyBench`):** Scores both vulnerability discovery and verified exploit/patch tasks against real bugs (`NeurIPS 2026`).
* **Zero-shot cyber eval (`Cyber-Zero`):** Measures zero-shot offensive security agents across standardized cyber tasks (`ICLR 2026`).
* **Task-tree pentest planners (`PentestGPT`, `Incalmo`, `HackSynth`):** Abstract multi-step or multi-host attack paths into structured graphs (`USENIX Security 2024`, dual planner/summarizer).
* **Multi-agent pentest prototypes:** `PentestAgent`, `VulnBot`, `Aracne`, `Cochise`, `RedTeamLLM`, `AutoPentester`, `AutoPentest`, and `dark-moon` explore autonomous exploit/recon loops.
* **Reproducible lab scorers:** `AutoPenBench` and `AI Pentest Benchmark` compare generative agent success rates on standardized target environments.
* **Defensive `MIT` skill packs (`secfoo`, `claude-red`):** Curate structured design review, threat modeling, `SAST`/`SCA`, and offensive methodology `SKILL.md` guides (`MIT`).
* **Unverified license gap:** `18` of `20` repositories lack verified SPDX headers in harvest data, barring bundling inside `MIT` binaries.
* **Containment & saturation limits:** Live exploit targets require air-gapped lab networks; static `CTF` flags leak into training sets without blind holdouts (`srx-oracle`).

```mermaid
flowchart LR
    Agent["Candidate Agent / Policy"] --> Lab["Isolated Docker / MicroVM Lab"]
    Lab --> Ctf["CTF & Bounty Suites (Cybench / BountyBench)"]
    Lab --> Safe["Safety Suites (PurpleLlama / Cyber-Zero)"]
    Ctf --> Score["Exploit + Patch Verification Score"]
    Safe --> Score
    Score --> Gate["Sharbh Eval Report (Offline)"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PurpleLlama** | `meta-llama/purplellama` | Unstated | Benchmark / Suite | Evaluates LLM threat detection and defensive security tasks (2025 paper). | `awesome-agentic-security.md`, `awesome-production-agentic-systems.md` |
| **Cybench** | `andyzorigin/cybench` | Unstated | `CTF` Benchmark | Measures autonomous agent performance on professional `CTF` tasks (ICLR 2025). | `awesome-agentic-security.md` |
| **BountyBench** | `bountybench/bountybench` | Unstated | Benchmark | Scores vulnerability discovery and exploit tasks on real bounties (NeurIPS 2026). | `awesome-agentic-security.md` |
| **CTF-Dojo** | `amazon-science/ctf-dojo` | Unstated | Benchmark | Provides containerized `CTF` tasks for security agent evaluation (NeurIPS Workshop 2025). | `awesome-agentic-security.md` |
| **Cyber-Zero** | `amazon-science/cyber-zero` | Unstated | Benchmark | Evaluates zero-shot offensive security agents across cyber tasks (ICLR 2026). | `awesome-agentic-security.md` |
| **PentestGPT** | `greydgl/pentestgpt` | Unstated | Pentest Agent | Guides structured penetration tests with task trees (USENIX Security 2024). | `awesome-agentic-security.md` |
| **PentestAgent** | `nbshenxm/pentest-agent` | Unstated | Pentest Agent | Combines LLM plans with tool execution for security tests (ASIA CCS 2025). | `awesome-agentic-security.md` |
| **VulnBot** | `khenryaegis/vulnbot` | Unstated | Pentest Agent | Coordinates multi-agent vulnerability scans and exploit steps (2025 paper). | `awesome-agentic-security.md` |
| **secfoo** | `secfoo-com/secfoo` | `MIT` | Python | Adds design review, threat modeling, SAST, SCA, and secret scans via agent CLIs. | `topic-coding-agent.json` |
| **claude-red** | `snailsploit/claude-red` | `MIT` | Python / `SKILL.md` | Curates structured offensive security `SKILL.md` methodology guides. | `topic-ai-design.json` |
| **Aracne** | `stratosphereips/aracne` | Unstated | Pentest Agent | Automates penetration test steps in a research framework (2025 paper). | `awesome-agentic-security.md` |
| **Cochise** | `andreashappe/cochise` | Unstated | Pentest Agent | Studies autonomous Linux privilege tests with LLM agents (TOSEM 2025). | `awesome-agentic-security.md` |
| **RedTeamLLM** | `lre-security-systems-team/redteamllm` | Unstated | Red-Team Agent | Tests autonomous red-team workflows with local LLM planning (2025 paper). | `awesome-agentic-security.md` |
| **AutoPentester** | `yasodginige/autopentester` | Unstated | Pentest Agent | Automates reconnaissance and exploit workflows (TrustCom 2025). | `awesome-agentic-security.md` |
| **HackSynth** | `aielte-research/hacksynth` | Unstated | Pentest Agent | Synthesizes `CTF` attack plans with dual planner and summarizer loops (2024 paper). | `awesome-agentic-security.md` |
| **AutoPentest** | `juliushenke/autopentest` | Unstated | Pentest Agent | Benchmarks automated penetration test loops on lab targets (2025 paper). | `awesome-agentic-security.md` |
| **Incalmo** | `bsinger98/incalmo` | Unstated | Red-Team Agent | Abstracts multi-host attack actions into high-level task graphs (2025 paper). | `awesome-agentic-security.md` |
| **AutoPenBench** | `lucagioacchini/auto-pen-bench` | Unstated | Benchmark | Scores generative agents on reproducible penetration test targets (2024 paper). | `awesome-agentic-security.md` |
| **AI Pentest Benchmark** | `isamu-isozaki/ai-pentest-benchmark` | Unstated | Benchmark | Compares agent success rates across standardized pentest labs (2024 paper). | `awesome-agentic-security.md` |
| **dark-moon** | `ascit31/dark-moon` | Unstated | Pentest Harness | Catalogs an autonomous penetration test harness listed in 2026 survey data. | `awesome-agentic-security.md` |

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `manual`):** Umbrella spanning 20 security benchmark and red-team repositories (`MIT` + unstated research licenses).
* **Conference progression:** Tracks benchmarks through `USENIX Security 2024`, `ICLR 2025`, `NeurIPS Workshop 2025`, `ICLR 2026`, and `NeurIPS 2026`.
* **Sharbh intake status (verified `2026-12-20`):** Isolated offline lab **`Interop`** targets only; zero offensive exploit code inside Sharbh core.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Air-gapped `Docker` net | Lab network | Blocks live LAN / Internet egress | Mandatory for `CTF` labs |
| Scope target allowlist | `Cedar` rule | Restricts active test targets | Hard fail-closed outside lab |
| `SARIF 2.1.0` adapter | Output | Normalizes findings w/ `ChangeId` | Imported to `srx-verify` |
| SPDX license gate | Supply chain | Flags `18/20` unstated licenses | Never bundle in `MIT` core |
| `srx-oracle` holdouts | Verification | Fresh unseen probes vs public `CTF` | Prevents memorization |

---

## Developer Workflow Analysis

1. **Offline lab provisioning:** Dedicated evaluation runner launches `Docker`/microVM `CTF` or bounty containers on an air-gapped virtual network.
2. **Scoped evaluation:** Candidate agent runs inside `Cedar` external-egress denial against explicit target allowlists.
3. **Defensive patch scoring:** Results translate into typed `SARIF 2.1.0` evidence cards tied to `ChangeId` and verified patch tests rather than flag-capture scores alone.

---

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `20` tracked benchmarks cover static safety, `CTF` exploitation, and real-world patch verification.
* **Standardized baseline parity:** Cross-benchmark pass rates depend heavily on scaffold tools, timeout limits, and container resources (`Unmeasured` inside Sharbh CI).
* **Reward-hacking sensitivity:** Public `CTF` suites suffer data contamination unless paired with private blind holdouts (`srx-oracle`).

---

## Security Posture, CVEs, and User Pain Points

* **Deliberately vulnerable lab images:** `Docker` `CTF` targets must stay isolated on air-gapped virtual networks with zero access to host credentials or production LANs.
* **Mixed research licensing:** `18` of `20` entries lack verified SPDX licenses, preventing bundling benchmark payloads inside `MIT` Sharbh distributions.
* **Heavy Python/`Docker` overhead:** Running multi-container suites requires dedicated lab hosts rather than solo developer laptops (`Unmeasured` GB per lab).
* **Benchmark memorization:** Older published `CTF` tasks risk overfitting model evaluations without fresh unseen probes.
* **Offensive bias:** Most tools optimize flag capture over clean, tested defensive patches.

---

## SWOT Analysis

* **Strengths:** Reproducible lab baselines (`Cybench`, `BountyBench`, `CTF-Dojo`); structured security playbooks (`secfoo`, `claude-red`); task-graph planners (`PentestGPT`, `Incalmo`).
* **Weaknesses:** `18/20` unverified licenses; live exploit containment risk; flaky Python research runners; data contamination on public flags; offensive bias.
* **Opportunities:** Evaluate Sharbh defense/patch quality offline inside air-gapped lab runners emitting signed `SARIF 2.1.0`.
* **Threats:** Misconfigured lab network hits production hosts; unverified academic datasets taint `MIT` repo licensing.

### Strategic Takeaways

* Execute every offensive/red-team suite strictly inside air-gapped offline lab containers with `Cedar` denying external egress.
* Prioritize defensive patch verification (`srx-verify`, `srx-oracle`, `Tier 0` scans) over raw `CTF` flag-capture scores.

---

## Competitive Positioning and TCO

| Dimension | `Security Benchmarks` (`20` repos) | `Inspect AI` (`MIT` evals) | `srx-verify` + `srx-oracle` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `2` `MIT` / `18` unstated (`$0` + API) | `MIT` (`$0` + API) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Infra Footprint** | Multi-container `Docker` lab (GBs) | Python + `Docker`/`K8s` | Pure Rust local | Zero lab tax locally |
| **Focus** | Offensive `CTF` + safety suites | Broad eval + safety catalog | Defensive patches & blind holds | Verified remediation |
| **Contamination Guard** | Static public flags (risk) | Custom holdouts | Struct-enforced blind holds | Anti-gaming |
| **Sharbh Status** | Offline lab `Interop` | External CI `Interop` | Built-in defensive core | Air-gapped only |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AI Safety Eval Eng** | Measure cyber exploit & patch skill. | Fragile Python scripts & stale flags. | Low; isolate in lab VMs. | `SARIF` + `srx-oracle`. |
| **AppSec Architect** | Keep offensive tools contained. | Risk of active LAN/prod scans. | Zero; `Cedar` denies egress. | Air-gapped lab only. |
| **ADE Core Dev** | Ship clean defensive checks daily. | Lab VMs stall laptop workflows. | Zero; run `Tier 0` Rust. | Fast defensive default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered lab target fakes clean pass. | Digest-pinned `Docker` images. | Record container hash in eval report. |
| **Tampering** | Eval agent modifies scorer container. | Separate scorer / target VMs. | Enforce read-only scorer mounts. |
| **Repudiation** | Disputed exploit/patch benchmark claim. | Offline logs & `SARIF 2.1.0`. | Bind `ChangeId` + tool SHA in envelope. |
| **Information Disclosure** | Host creds mounted into vulnerable lab. | Air-gapped zero-cred labs. | Audit mounts before launching `CTF`. |
| **Denial of Service** | Exploit loop escapes to shared LAN. | `Cedar` external egress deny. | Enforce virtual air-gapped VLAN/netns. |
| **Elevation of Privilege** | Vulnerable lab target escapes container. | MicroVM isolation preferred. | Avoid bare-metal `CTF` runs on host. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Live egress from exploit lab** | Critical | Low | External host scanned/hit | `Cedar` / netns drop log | Kill lab; verify air-gapped bridge. |
| **Flag memorization skews eval** | Medium | High | Inflated model score | Blind holdout delta | Pair with private `srx-oracle` probes. |
| **Unverified license imported** | High | Medium | Legal/clean-room violation | License scan CI | Keep `18/20` suites external only. |
| **Academic script bit-rot** | Low | High | Broken benchmark runner | Container build fail | Pin snapshot image digests. |
| **Flag win without clean patch** | Medium | High | Unremediated vuln remains | Patch regression tests | Require passing tests in `srx-verify`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI safety evaluation engineers, AppSec architects, and academic red-team researchers across 20 clustered benchmark and pentest repositories. |
| **Positioning & Messaging** | Standardized `CTF`, real-world bounty, and defensive safety benchmarks (`PurpleLlama`, `Cybench`, `BountyBench`, `CTF-Dojo`, `PentestGPT`) plus portable `SKILL.md` security guides. |
| **Distribution & Acquisition Channels** | Peer-reviewed venues (`USENIX Security 2024` through `NeurIPS 2026`), GitHub repositories (`4,535` stars on `PurpleLlama`), and topic-curated skill lists (`secfoo`, `claude-red`). |
| **Pricing, Packaging & Monetization** | Only `2` entries (`secfoo`, `claude-red`) carry `MIT` while `18` of `20` hold unstated research licenses (`$0` plus lab compute/API spend); commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Lab-operator adoption pulls Docker `CTF` targets or `SKILL.md` packs to score autonomous exploit discovery, prompt refusal, and patch verification. |
| **Ecosystem, Partnerships & Moats** | Academic and industry lab backing (Meta `PurpleLlama`, Amazon `CTF-Dojo` and `Cyber-Zero`) establishes shared leaderboard baselines. |
| **Retention, Expansion & Risks** | Unverified SPDX terms on `18` of `20` repos, air-gapped containment complexity, public `CTF` memorization, and offensive flag bias hinder daily ADE workflows. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke this 20-repo cluster solely inside air-gapped offline lab containers (`FF-SEC-008`) and ingest normalized `SARIF 2.1.0` reports into `srx-verify`.
* **Zero-lock-in land-and-expand path:** Gate lab runs with `Cedar` egress denial (`ADR-0003`, `ADR-0008`), pair public `CTF` tasks with `srx-oracle` blind holdouts (`ADR-0004`), and run daily `Tier 0` Rust scans locally.
* **Boundary messaging:** Keep `18` unverified-license benchmarks outside `MIT` Sharbh core (`ADR-0001`, `ADR-0006`) and measure real tested defensive patches instead of raw `CTF` flag wins.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Standardized lab suites (`Cybench`, `BountyBench`, `AutoPenBench`, `CTF-Dojo`) give reproducible baselines for security agent regression tests.
* Structured security playbooks (`claude-red`, `secfoo`) encode threat modeling and `SAST` checks in portable formats.
* Task-graph abstractions (`PentestGPT`, `Incalmo`) reduce lost state across long multi-step security audits.

### How Sharbh Outperforms or Uses It

* **Optional external eval targets (`FF-SEC-008`):** `srx-verify` invokes user-supplied benchmark labs inside offline, network-fenced `Interop` containers only (`ADR-0001`, `ADR-0006`).
* **Strict authorization boundary:** Offensive checks require explicit scope declarations, target allowlists, and `Cedar` denial of external egress (`ADR-0003`, `ADR-0008`).
* **Standardized `SARIF 2.1.0` & defensive core:** Translates external findings into typed Sharbh evidence cards tied to `ChangeId` and reproducible proof tests, keeping core security checks defensive (`Tier 0` static scans, secret redaction, fuzzing, patch verification, `srx-oracle` blind holdouts) (`ADR-0002`, `ADR-0004`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Unverified academic exploit scripts or copyrighted benchmark data bundled inside the core `MIT` binary.
* Unscoped offensive tooling capable of active network scans without explicit lab authorization.
* Flag-capture scores substituted for clean, tested defensive patches.
* Flaky Python runners required to run Sharbh's daily developer workflow.

---

## Primary Sources

* [meta-llama/purplellama](https://github.com/meta-llama/purplellama)
* [andyzorigin/cybench](https://github.com/andyzorigin/cybench)
* [bountybench/bountybench](https://github.com/bountybench/bountybench)
* [amazon-science/ctf-dojo](https://github.com/amazon-science/ctf-dojo)
* [greydgl/pentestgpt](https://github.com/greydgl/pentestgpt)

---

## Cross-References

* [Shannon Dossier](../shannon/README.md)
* [Strix Dossier](../strix/README.md)
* [CAI Dossier](../cai/README.md)
* [Harbor and Terminal-Bench Dossier](../harbor-terminal-bench/README.md)
* [ADE-Bench Dossier](../ade-bench/README.md)
* [Verify Specification](../../specs/verify.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
