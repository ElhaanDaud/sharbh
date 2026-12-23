# age

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [FiloSottile/age](https://github.com/FiloSottile/age) *(`age-encryption.org`)*
* **Access & License:** Open-source, **BSD-3-Clause** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.25.0`, toolchain `go1.27.0`) modern file encryption CLI and library (`edwards25519`, `hpke`, `nistec`, `x/crypto`, `pq.go`, `x25519.go`, `scrypt.go`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **age** (`FiloSottile/age`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FiloSottile/age` | SPDX `BSD-3-Clause` | release `v1.4.0` | stars `25,036` | pushed `2026-12-01` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `age` and `age-keygen` single Go binaries across Linux, macOS, and Windows (incl. `windows/arm64` since `v1.3.2`). |
| **TUI** | None | Pipe-oriented UNIX CLI; interactive passphrase prompt only. |
| **Desktop GUI** | None | Headless CLI and Go library. |
| **IDE** | None | Invoked externally or via `sops` (`filippo.io/age v1.4.0`). |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Post-quantum default (`v1.4.0`):** `age-keygen` defaults to post-quantum hybrid keys and `age` warns whenever legacy non-PQ X25519 keys are used (`age-encryption.org/pq-warning`).
* **Hardware plugin stanzas (`v1.4.0`):** Adds `p256tagv2` and `mlkem76...` stanzas for `age1tag1...` and `age1tagpq1...` hardware plugin recipients (`plugin/`, `tag/`).
* **Input hardening (`v1.3.2`):** Rejects headers over `2 MiB` or `1,024` recipients, malformed SSH keys in recipient files, and non-UTF-8 plaintext written to a terminal (override with `-o -`).
* **Sigsum provenance:** Root repo documents binary verification in `SIGSUM.md`.

---

## Core Concepts and Technical Mechanisms

* **Zero-config explicit recipients:** Eliminates GPG keyrings, web-of-trust databases, and config files in favor of explicit public-key recipient strings (`age1...`), SSH keys (`agessh/`), or passphrases (`scrypt.go`).
* **Post-quantum hybrid transition (`v1.4.0`):** Implements PQ recipients in `pq.go` alongside legacy `x25519.go` to mitigate harvest-now-decrypt-later quantum risk.
* **ASCII armor & plugin extensibility:** Supports PEM-style armor (`armor/`) and external hardware/KMS recipient plugins (`plugin/`), making `age` the default modern backend for `sops` (`v3.13.3`).
* **Minimal Go crypto graph (`go.mod`):** Relies directly on `filippo.io/edwards25519` (`v1.2.0`), `filippo.io/hpke` (`v0.4.0`), `filippo.io/nistec` (`v0.0.4`), and `golang.org/x/crypto` (`v0.55.0`).
* **Strict header/DoS bounds (`v1.3.2`):** Caps header size (`2 MiB`) and recipient count (`1,024`) to prevent memory exhaustion on untrusted ciphertexts.
* **Why Sharbh uses it as Interop:** Sharbh keeps core cryptography pure Rust (avoiding Go binaries inside `srx` core) while supporting optional out-of-process `age` CLI / compatible format `Interop` for repos storing `age`-encrypted artifacts or `sops` secrets.

```mermaid
flowchart LR
    Repo["Encrypted Repo Asset (.age)"] --> Gate["srx-sandbox Key Policy Gate"]
    Gate -.->|"Optional Interop (BSD-3-Clause)"| Age["age v1.4.0 (PQ Default)"]
    Age --> Plain["Bounded In-Memory Plaintext Only"]
```

---

## Release Notes and Feature Evolution

* **`v1.4.0` (`2026-12-01`, pushed `2026-12-01`, `25,035` stars, `BSD-3-Clause`):** Switches `age-keygen` default to post-quantum keys, warns on legacy non-PQ keys, and adds `p256tagv2` / `mlkem76...` stanzas for `age1tag1...` / `age1tagpq1...`.
* **`v1.3.2` (`2026-08-29`):** Caps headers at `2 MiB` and `1,024` recipients, rejects malformed SSH keys, blocks non-UTF-8 plaintext on TTYs unless `-o -`, and expands Windows ARM64 builds.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module filippo.io/age`, `go 1.25.0`, `toolchain go1.27.0`, `LICENSE` (`BSD-3-Clause`).
* **Intentional zero-config design:** Accepts no global config file; callers pass explicit `-r`, `-R`, `-i`, `-p`, `-a`, `-d`, and `-o` flags.
* **Verification metadata:** Publishes `SIGSUM.md` alongside GitHub releases.

---

## Developer Workflow Analysis

1. **Warn on legacy non-PQ keys:** Surface `v1.4.0` warnings when workspace recipes decrypt legacy X25519-only `.age` files.
2. **Keep identity files outside repos:** Refuse decrypting with identity files stored inside untrusted Git checkouts.
3. **Never dump plaintext to TTY blindly:** Preserve `v1.3.2` protection blocking raw binary plaintext onto terminals unless explicitly piped.
4. **Use pure-Rust crypto inside Sharbh core:** Keep `age` strictly an optional out-of-process CLI target for compatibility.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `25,035` stars and `718` forks on `FiloSottile/age` (`BSD-3-Clause`), release `v1.4.0`.
* **Encryption throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Post-quantum migration urgency (`v1.4.0`):** Upstream warns that legacy X25519-only `.age` archives face retroactive quantum decryption risk and urges re-encryption with PQ keys.
* **Unverified plugin binary execution:** External `age-plugin-*` executables resolve from `PATH`, creating supply-chain risk if untrusted directories sit on `PATH`.
* **Private key mishandling:** Committing identity keys (`AGE-SECRET-KEY-...`) into Git exposes all encrypted files permanently.
* **User pain points:** Deliberately omits keyrings and revocation lists, leaving rotation and team offboarding to external tools such as `sops`.

---

## SWOT Analysis

* **Strengths:** Gold-standard simple encryption UX (`25,035` stars, `BSD-3-Clause`), proactive post-quantum default (`v1.4.0`), `SIGSUM.md` transparency, strict input limits (`v1.3.2`), and minimal Go deps.
* **Weaknesses:** Go runtime separate from Rust ADE core; no built-in key rotation/revocation; external `age-plugin-*` binaries rely on `PATH` trust.
* **Opportunities:** Clean `BSD-3-Clause` format and CLI `Interop` target for Sharbh projects migrating off GPG.
* **Threats:** None direct; `age` anchors modern simple encryption alongside pure-Rust compatible implementations.

---

## Competitive Positioning and TCO

| Dimension | age (`v1.4.0`) | Sharbh Secret Handling (`MIT` Core) |
| --- | --- | --- |
| Primary license | `BSD-3-Clause` | Clean-room `MIT` core |
| Runtime | Go (`go 1.25.0` / `1.27.0`) | Pure Rust (`Edition 2024`) |
| Key model | Explicit PQ/X25519 keys | OS keychain + scoped session caps |
| Config surface | Zero config files | Fail-closed `.srx/` policy |
| Plugin trust | `PATH` binary lookup | Pinned sandboxed capabilities |
| Role in Sharbh | Optional file-encryption `Interop` | Native workstation secret guard |

* **Operational TCO:** Avoids bundling GPG or Go runtimes in Sharbh core while staying compatible with teams encrypting repo artifacts via `age`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **DevOps engineer:** Wants simple, auditable file encryption for backups and `sops` workflows without GPG complexity.
* **Security team:** Wants post-quantum defaults (`v1.4.0`), bounded ciphertext headers (`v1.3.2`), and zero committed private keys.
* **Platform operator:** Wants Sigsum-verifiable binaries and clean cross-OS ARM64 support.
* **Switching costs:** Low; `age` uses a small public format spec with explicit key files and zero vendor lock-in.

---

## STRIDE Threat Model

| Category | Risk in age (`v1.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed `age-plugin-*` on untrusted `PATH` | Resolve binaries strictly from trusted paths |
| **Tampering** | Malformed SSH recipient entry | Require `v1.3.2+` validation + review |
| **Repudiation** | Anonymous file decryption lacks log | Log decrypt events (not values) in `srx-audit.db` |
| **Information Disclosure** | Legacy X25519 harvest-now-decrypt-later | Surface `v1.4.0` PQ warning + block key leaks |
| **Denial of Service** | Giant header / >`1,024` recipients | Require `v1.3.2+` `2 MiB` / `1,024` caps |
| **Elevation of Privilege** | Agent reads user `~/.config/age/keys.txt` | Deny ambient private-key reads in sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGE-SECRET-KEY-` committed to repo | Permanent leak | Critical | Secret scan | Block commit + rotate immediately |
| Legacy non-PQ key used for archives | Future quantum risk | Medium | `v1.4.0` warning | Migrate to PQ keys + re-encrypt |
| Untrusted `age-plugin-*` on `PATH` | Arbitrary code run | High | Path check | Allowlist plugin dirs inside sandbox |
| Binary plaintext dumped to TTY | Broken terminal state | Low | `v1.3.2` guard | Require `-o` file or pipe target |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious engineers, DevOps operators, and open-source maintainers replacing GPG for file and secret encryption. |
| **Positioning & Messaging** | Markets "a simple, modern and secure encryption tool with small explicit keys, no config options, and UNIX-style composability" (`age-encryption.org`, `v1.4.0`) under `BSD-3-Clause`. |
| **Distribution & Acquisition Channels** | Distributed via `FiloSottile/age` (`25,035` stars), Homebrew, Linux distros, `go install`, Windows ARM64 binaries, and `sops` integration. |
| **Pricing, Packaging & Monetization** | Free `BSD-3-Clause` CLI and Go library (`$0`); no commercial SaaS tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up security PLG adoption driven by GPG frustration, `sops` pairing, and clear cryptographic leadership (`v1.4.0` PQ default). |
| **Ecosystem, Partnerships & Moats** | Minimalist public spec, multi-language re-implementations, `SIGSUM.md` supply-chain proofs, and first-mover PQ default UX. |
| **Retention, Expansion & Risks** | Zero lock-in; wide ecosystem format adoption supports longevity while legacy X25519 migrations create short-term operator work. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external `age` (`BSD-3-Clause`) as optional file-encryption `Interop` while keeping Sharbh's core crypto stack pure Rust.
* **Zero-lock-in land-and-expand path:** Let DevOps teams keep `age`-encrypted repo secrets untouched while Sharbh blocks ambient key reads and scans commits for `AGE-SECRET-KEY-`.
* **Boundary messaging:** Enforce `v1.4.0` PQ defaults, `v1.3.2+` header caps, trusted plugin paths, and audit-logged decryption boundaries (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes age Effective Today

* Combines `BSD-3-Clause` clarity (`25,035` stars, `v1.4.0`), zero-config UX, proactive post-quantum default keys, `SIGSUM.md` proofs, and strict input caps (`v1.3.2`).

### How Sharbh Outperforms or Uses It

* **Optional `Interop` target:** Supports teams using `age` files and `sops` workflows out-of-process with zero Go linkage in Sharbh core.
* **Secret-safe agent boundary:** Blocks coding agents from reading ambient `age` identity files or leaking decrypted plaintext into logs.
* **Proactive hygiene:** Flags `AGE-SECRET-KEY-` leaks and legacy X25519 warnings automatically.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing arbitrary `age-plugin-*` binaries resolved from untrusted `PATH` directories.
* Allowing agents ambient read access to developer private identity files.
* Leaving long-lived archives on legacy non-PQ keys without warnings.

---

## Primary Sources

* [FiloSottile/age Repository (BSD-3-Clause)](https://github.com/FiloSottile/age)
* [age Official Website](https://age-encryption.org)
* [age `v1.4.0` Release Notes](https://github.com/FiloSottile/age/releases/tag/v1.4.0)
* [age `v1.3.2` Release Notes](https://github.com/FiloSottile/age/releases/tag/v1.3.2)

---

## Cross-References

* [SOPS Dossier](../sops/README.md)
* [OpenBao Dossier](../openbao/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
