# Firebase Studio

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Firebase Studio](https://firebase.studio)
* **Access & License:** **Proprietary** Google Cloud IDE service *(built on `Code - OSS` + Open VSX; sunset announced **March 19, 2026**; new workspaces disabled **June 22, 2026**; permanent shutdown & data deletion **March 22, 2027**)*
* **Language / Stack:** `Code - OSS` frontend, dedicated Google Cloud Linux VMs, **Nix** (`idx.nix`) declarative environments, Gemini multimodal agents, browser-streamed Android/web emulators
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Firebase Studio**

---

## Core Concepts & Technical Mechanisms

Firebase Studio (formerly Project IDX) delivered reproducible Nix-defined (`idx.nix`) full Linux cloud VMs inside a browser-hosted `Code - OSS` workbench with integrated web previews and cloud-streamed Android emulators.

---

## Architectural Trade-offs & Limitations

* **Confirmed sunset & data deletion (March 22, 2027):** Google disabled new workspace creation on June 22, 2026 and scheduled full service termination as features fold into Google AI Studio and Google Antigravity.
* **Cloud-VM only:** No local-first macOS/Linux desktop runtime or offline development parity.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* No longer viable for new workspaces; historically demonstrated clean Nix-pinned reproducible environment manifests paired with browser-streamed mobile/web previews.

### How Sharbh Outperforms or Uses It
* **Strictly `Disqualified`:** Excluded due to confirmed shutdown, disabled workspace creation, and proprietary cloud-only lifecycle.
* **Durable local-first replacement:** Sharbh pairs reproducible local environment definitions (`devcontainer.json`, Nix/flake interop where installed) with native `SandboxProvider` backends (`Firecracker`, `apple/containerization`, `Landlock`) and optional local emulator/preview bridges via `MCP`—under `MIT OR Apache-2.0` licensing immune to vendor sunsetting.

### Structural Weaknesses Sharbh Refuses to Inherit
* Dependency on sunsetting proprietary cloud IDEs facing permanent data deletion.
* Requiring remote Linux cloud VMs for routine editing and preview workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
