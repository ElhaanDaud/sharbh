# Security Policy

## Supported Versions

<!-- srx:sync:start:security_versions -->
Sharbh is at version `0.1.0-alpha.2`. Security reports apply to `0.1.0-alpha.2`, `main`, and active architecture specifications.

| Version | Supported |
| :--- | :--- |
| `main` (`0.1.0-alpha.2`) | Yes |
<!-- srx:sync:end:security_versions -->

## Report a Vulnerability

Do not open a public issue for a security vulnerability. Use one of these private channels:

* **GitHub Security Advisories:** Submit a private report at `https://github.com/sarvex/sharbh/security/advisories/new`.
* **Maintainer email:** Send encrypted or plain-text details to `sarvex.jatasra@gmail.com` with subject `[SECURITY] Sharbh`.

Include these details in your report:

* Affected file, specification, or component name.
* Steps that reproduce the issue or proof of concept.
* Security impact and suggested fix, if known.

## Response Timeline

* **Acknowledgment:** Within `48 hours` of receipt.
* **Initial triage:** Within `7 days` with severity and next steps.
* **Coordinated disclosure:** Within `90 days` after a fix lands, or earlier by mutual agreement.

## Security Scope

Reports on these boundaries receive top priority:

* `srxd` Unix-socket peer credentials and inherited capability tokens.
* `srx-sandbox` `Cedar` policy evaluation, `ScopedReverseProxy` / `OptInLocalCaMitm`, and SSRF guards.
* `srx-oracle` separate mount-namespace isolation and `srx-oracle.db` budget rules.
* `WASI 0.3` AOT sandbox escapes inside `srx-wasm`.
* `BEP 27` `private=1` swarm isolation and `Egress Tier` leak paths in `BlobSwarm`.
* Supply-chain or license violations against the Cargo allowlist in [AGENTS.md](./AGENTS.md).
* Plaintext credential leaks in SQLite tables, logs, or child process environments.
