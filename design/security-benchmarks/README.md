# Security Benchmarks and Red-Team Harnesses

* **Category:** Section 6. Security, Vulnerability and Code-Review Agentic Harnesses
* **Cluster Scope:** 20 offensive-security benchmarks, CTF evaluation suites, and automated pentest research frameworks
* **Access & License:** Permissive (`MIT`) and unstated research licenses; see table
* **Language / Stack:** Python research runners, Docker CTF targets, prompt skill libraries, and evaluation datasets
* **Sharbh Verdict:** **Interop**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Strong | Benchmarks and pentest prototypes execute through Python or shell CLI harnesses. |
| **TUI** | None | No entry provides an interactive terminal multiplexer or ADE dashboard. |
| **Desktop GUI** | None | No entry ships a native desktop workspace. |
| **IDE** | Minimal | `secfoo` integrates with coding agents inside editors through workflow prompts. |
| **Web** | None | No entry provides a browser review or workspace client. |
| **Mobile** | None | No entry provides an iOS or Android client. |
| **Tablet** | None | No entry provides a tablet layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

---

## Core Concepts and Technical Mechanisms

This cluster groups 20 academic and open-source security benchmarks, CTF suites, and red-team agent prototypes. Sharbh invokes selected suites as external `Interop` evaluation gates inside isolated test labs, never as its core runtime.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PurpleLlama** | `meta-llama/purplellama` | Unstated | Benchmark / Suite | Evaluates LLM threat detection and defensive security tasks (2025 paper). | `awesome-agentic-security.md`, `awesome-production-agentic-systems.md` |
| **Cybench** | `andyzorigin/cybench` | Unstated | CTF Benchmark | Measures autonomous agent performance on professional CTF tasks (ICLR 2025). | `awesome-agentic-security.md` |
| **BountyBench** | `bountybench/bountybench` | Unstated | Benchmark | Scores vulnerability discovery and exploit tasks on real bounties (NeurIPS 2026). | `awesome-agentic-security.md` |
| **CTF-Dojo** | `amazon-science/ctf-dojo` | Unstated | Benchmark | Provides containerized CTF tasks for security agent evaluation (NeurIPS Workshop 2025). | `awesome-agentic-security.md` |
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
| **HackSynth** | `aielte-research/hacksynth` | Unstated | Pentest Agent | Synthesizes CTF attack plans with dual planner and summarizer loops (2024 paper). | `awesome-agentic-security.md` |
| **AutoPentest** | `juliushenke/autopentest` | Unstated | Pentest Agent | Benchmarks automated penetration test loops on lab targets (2025 paper). | `awesome-agentic-security.md` |
| **Incalmo** | `bsinger98/incalmo` | Unstated | Red-Team Agent | Abstracts multi-host attack actions into high-level task graphs (2025 paper). | `awesome-agentic-security.md` |
| **AutoPenBench** | `lucagioacchini/auto-pen-bench` | Unstated | Benchmark | Scores generative agents on reproducible penetration test targets (2024 paper). | `awesome-agentic-security.md` |
| **AI Pentest Benchmark** | `isamu-isozaki/ai-pentest-benchmark` | Unstated | Benchmark | Compares agent success rates across standardized pentest labs (2024 paper). | `awesome-agentic-security.md` |
| **dark-moon** | `ascit31/dark-moon` | Unstated | Pentest Harness | Catalogs an autonomous penetration test harness listed in 2026 survey data. | `awesome-agentic-security.md` |

---

## Architectural Trade-offs and Limitations

* **Safety and containment risk:** Offensive agents execute live exploit payloads. Untrusted execution outside airgapped lab networks creates severe legal and host risk.
* **Unverified license metadata:** Eighteen of 20 repositories lack verified SPDX licenses in harvest data. Check upstream license files before any dataset import.
* **Benchmark saturation and drift:** Static CTF flags leak into training corpora and overstate real-world remediation skill.
* **Python research fragility:** Academic scripts break across dependency updates and lack reproducible binary digests or `SARIF 2.1.0` reports.
* **Offensive bias over defensive repair:** Most tools optimize flag capture instead of root-cause patch verification and regression tests.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Standardized lab suites (`Cybench`, `BountyBench`, `AutoPenBench`, `CTF-Dojo`) give reproducible baselines for security agent regression tests.
* Structured security playbooks (`claude-red`, `secfoo`) encode threat modeling and SAST checks in portable formats.
* Task-graph abstractions (`PentestGPT`, `Incalmo`) reduce lost state across long multi-step security audits.

### How Sharbh Uses This as Interop

* **Optional external eval targets:** `srx-verify` invokes user-supplied benchmark labs inside offline, network-fenced `Interop` containers only.
* **Strict authorization boundary:** Offensive checks require explicit scope declarations, target allowlists, and `Cedar` denial of external egress.
* **Standardized `SARIF 2.1.0` output:** Translates external findings into typed Sharbh evidence cards tied to `ChangeId` and reproducible proof tests.
* **Defensive focus in core:** Sharbh keeps core security checks defensive (`Tier 0` static scans, secret redaction, fuzzing, and patch verification).

### Structural Weaknesses Sharbh Refuses to Inherit

* Unverified academic exploit scripts or copyrighted benchmark data bundled inside the core `MIT` binary.
* Unscoped offensive tooling capable of active network scans without explicit lab authorization.
* Flag-capture scores substituted for clean, tested defensive patches.
* Flaky Python runners required to run Sharbh's daily developer workflow.

---

## Cross-References

* [Shannon Dossier](../shannon/README.md)
* [Strix Dossier](../strix/README.md)
* [CAI Dossier](../cai/README.md)
* [Harbor and Terminal-Bench Dossier](../harbor-terminal-bench/README.md)
* [ADE-Bench Dossier](../ade-bench/README.md)
* [Verify Specification](../../specs/verify.md)
* [ADE Landscape Matrix](../landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
