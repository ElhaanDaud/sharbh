# Builder.io Fusion / Visual Copilot

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Builder.io](https://www.builder.io)
* **Access & License:** Fusion and Visual Copilot **Proprietary** commercial SaaS/plugins (exact pricing/tier limits unverified); `@builder.io/dev-tools` repo-wide license unverified (connects to proprietary Builder.io services; some sub-packages `MIT`); separate `@builder.io/mitosis` and `BuilderIO/agent-native` projects are **MIT**
* **Language / Stack:** Cloud SaaS visual IDE, TypeScript/Node.js CLI and build plugins (Vite/Webpack), local MCP bridge in dev-tools; Mitosis compiles a JSX-like IR to React, Vue, Solid, Svelte, Angular, and Qwik
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Builder.io Fusion / Visual Copilot**

---

## Core Concepts & Technical Mechanisms

Builder.io spans commercial cloud design-to-code products alongside permissive open-source compilation tools.

* **Visual Copilot:** Converts Figma designs into target framework code using proprietary AI pipelines trained/hosted in Builder.io's cloud.
* **Fusion:** A cloud visual IDE synchronized to Git repositories that lets designers and engineers edit UI visually and open pull requests.
* **Mitosis (`@builder.io/mitosis`):** An `MIT`-licensed AST compiler that parses a constrained JSX-like intermediate representation and emits idiomatic components for React, Vue, Solid, Svelte, Angular, and Qwik.
* **`@builder.io/dev-tools`:** TypeScript/Node.js CLI and Vite/Webpack integration exposing a local MCP bridge tied to Builder.io cloud projects.

---

## Architectural Trade-offs & Limitations

* **Cloud SaaS Lock-In:** Fusion and Visual Copilot require Builder.io accounts, hosted infrastructure, and proprietary AI backends, violating local-first offline autonomy and zero-egress security requirements.
* **Mixed Licensing Boundary:** Commercial SaaS surfaces and `@builder.io/dev-tools` server bindings are proprietary or partially unverified; only standalone open-source libraries such as Mitosis (`MIT`) provide clean permissive terms.
* **Heavy Node.js Build-Plugin Coupling:** Injecting bundler-specific plugins (Vite/Webpack) and Node.js runtimes complicates pure-Rust and polyglot repositories.
* **Unverified Pricing & Quotas:** Exact commercial tier quotas for Fusion and Visual Copilot are not independently verified in the December 2026 research record.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Bridges visual layout editing with repository pull-request workflows so UI changes produce real frontend code rather than static mockups.
* Demonstrates the value of a framework-neutral component IR (Mitosis) that compiles one canonical component definition across multiple web UI frameworks.
* Pairs design-to-code conversion with bundler-level dev-tools awareness for live inspection.

### How Sharbh Outperforms or Uses It
* **Local-first pure-Rust visual-to-code loop:** Sharbh clean-room implements visual component inspection, layout-tree extraction (`.fig`, `.pen`, Storybook manifests), and framework code generation inside its native Rust daemon and GPU preview surface — eliminating Builder.io cloud accounts and proprietary backends.
* **Multi-framework AST export:** Drawing from open AST compilation concepts exemplified by `MIT`-licensed Mitosis (evaluated strictly as a conceptual IR or optional external codegen tool), Sharbh can map structured design IRs to React, Vue, Svelte, Solid, or native targets using local `tree-sitter`/`oxc`-style AST pipelines without cloud round-trips.
* **Zero-egress & credential control:** Design-to-code prompts run through Sharbh's local model router or user-authorized BYO providers behind the host egress proxy, `Cedar` policies, and `VerificationEnvelope` build/test checks.
* **No SaaS IDE duplication:** Visual editing lives inside the same workspace, Git worktree DAG, and diff/review surface as agent code edits rather than synchronizing out to a separate browser IDE.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory cloud SaaS accounts, proprietary AI backends, and non-offline visual editing workflows.
* Mixed proprietary/open-source dev-tools bridges that obscure licensing boundaries and data egress paths.
* Duplicating repository synchronization and pull-request orchestration inside a separate commercial visual IDE.
* Sharbh keeps zero proprietary Builder.io SDKs or cloud connectors in its core `MIT OR Apache-2.0` codebase.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
