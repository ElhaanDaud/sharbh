# Governance

## Governance Model

Sharbh operates under a lead maintainer model during Full Vision Induction. As pure-Rust workspace crates mature, governance expands into a Core Maintainers team.

## Roles

* **Lead Maintainer:** Sets architecture direction, approves ADRs, enforces clean-room license boundaries, and stewards the Sharbh brand.
* **Contributors:** Submit documentation, dossiers, ADRs, specifications, tests, and code through pull requests.
* **Cold Reviewers:** Perform fresh-context EGM reviews for architectural decisions and security-sensitive changes.

## Decision Process

* **Minor changes (typos, links, wording):** Approve via lazy consensus and passing verification checks.
* **Subsystem specs and dossiers:** Require review against [AGENTS.md](./AGENTS.md), license rules, and ASD-STE100 Issue 9 standards.
* **Architecture or security changes:** Require an ADR in [adr/README.md](./adr/README.md), a cold EGM review, and Lead Maintainer approval.
* **Releases:** Releases follow SemVer (`MAJOR.MINOR.BUGFIX`) with SSH-signed `vMAJOR.MINOR.BUGFIX` tags.

## Brand and Clean-Room Stewardship

All brand assets and visual rules follow [design/ICONOGRAPHY.md](./design/ICONOGRAPHY.md). All core source code remains licensed under `MIT` (`LICENSE`).

## Contact

Direct governance questions or maintainer nominations to `sarvex.jatasra@gmail.com`.
