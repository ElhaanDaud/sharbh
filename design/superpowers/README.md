# Superpowers (`obra/superpowers`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [obra/superpowers](https://github.com/obra/superpowers)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Agent-agnostic Markdown procedural skills + lightweight hook scripts
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Superpowers (`obra/superpowers`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `obra/superpowers` | SPDX `MIT` | release `v7.1.0` | stars `341,021` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Superpowers codifies senior engineering discipline into composable session-level skills and hooks that constrain how coding agents work from idea to merge:

* **Socratic design clarification:** Blocks immediate coding until ambiguities, edge cases, and acceptance criteria are questioned and agreed in writing.
* **Isolated git worktrees:** Moves feature work out of the primary branch checkout into dedicated per-task worktrees.
* **Strict Red-Green-Refactor TDD:** Requires writing a failing test first, capturing the expected failure (`Red`), writing the minimal implementation to pass (`Green`), and refactoring only under green tests (`Refactor`).
* **Multi-stage review gates:** Separates spec-compliance review from code-quality review before allowing merge completion.

---

## Architectural Trade-offs & Limitations

* **Prompt-compliance ceiling:** Because behavior is delivered mostly as Markdown skills and lightweight shell hooks, stressed or smaller models can skip the failing-test step, write vacuous assertions, or merge directly into the main worktree.
* **No cryptographic failure attestation:** The harness cannot prove that the `Red` test genuinely failed for the intended reason before implementation began, or that the agent didn't weaken the test to go `Green`.
* **Hook portability & safety:** Shell hook scripts vary across macOS/Linux environments and run with host user privileges unless wrapped in a sandbox.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Distills repeatable engineering habits (clarify -> worktree -> Red-Green-Refactor -> staged review) into short, agent-agnostic MIT skill packs.
* Prevents premature code generation and sloppy big-bang commits across arbitrary coding agents.

### How Sharbh Outperforms or Uses It
* **Deterministic kernel-enforced TDD & worktree gates inside `srx-kernel` + Refinery:**
  1. **Worktree isolation by invariant:** `srx-kernel` forbids agents from mutating the primary checkout directly; every mutating task receives an isolated CoW worktree (`APFS clonefile` / Linux `FICLONE`) registered with a lease in `srx-kernel.db`.
  2. **Cryptographically attested `Red -> Green` state machine:** Task transitions require an `srx-oracle` receipt proving the new test executed and failed with an expected fault class *prior* to implementation patch application, followed by a `Green` receipt with the locked test hash unchanged.
  3. **Two-stage automated review in Refinery merge queue:** Runs `spec-compliance` (fresh-context Goldfish / `srx-oracle` holdouts) and `code-quality` (`ast-grep-core` Tier 0 + adversarial `srx-verify` review) sequentially before allowing fast-forward merge.
  4. **Native skill compatibility:** Loads MIT `obra/superpowers` Markdown definitions as optional workflow presets via Sharbh's CAS-pinned `SKILL.md` loader, upgrading advisory prose into hard Rust state transitions.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never treats "please do TDD" Markdown text as an enforceable verification gate.
* Never runs unverified shell hook scripts outside `srx-sandbox`.
* Never lets an implementation agent mutate the same test assertions that grade its `Green` transition.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
