<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4cd8-7fd7-b148-e7211a0b374f"
key = "t-v02-forges-trackers"
kind = "task"
title = "Add GitLab, Bitbucket, Azure DevOps, Gitea, and bidirectional tracker providers"
status = "todo"
priority = "p1"
epic = "e-v02-platform"
depends_on = ["t-v02-schema-v2-loop"]
labels = ["v0.2.0", "forges", "sandbox"]

[ext]
checkpoint = "2A"
crates = ["srx-agent", "srx-sandbox", "srx-store"]
freeze = ["FF-012", "FF-030", "FF-031", "FF-037", "FF-081", "FF-083", "FF-084", "FF-085", "FF-086", "FF-087", "FF-130"]
milestone = "v0.2.0"
spec = "specs/agent.md"
```

# Add GitLab, Bitbucket, Azure DevOps, Gitea, and bidirectional tracker providers

## Scope

Expand forge, tracker, broker credential, quota, and CLI updater support for `v0.2.0`.

* Add GitLab (`GITLAB_HOST` origin-pinned), Bitbucket Cloud, Azure DevOps (`7.1 -> 6.1 -> 5.1`), and Gitea providers (`FF-083..086`).
* Add GitHub Projects v2 and Stacks "Merge through" support (`FF-081`).
* Add bidirectional Linear GraphQL and Jira (`ADF <-> Markdown`) APIs plus one-way `plan/` import (`FF-087`, `FF-130`).
* Add `aws`/`op` broker env refs (`FF-012`), extended multi-account API keys (`FF-030`), `13`-provider quotas (`FF-031`), and age-gated CLI updater (`FF-037`).

## Acceptance Criteria

* Keep all tokens strictly inside `srx-proxy --broker` with zero plaintext secrets in SQLite or `srx-agent`.
* Reject cross-origin auth redirects on GitLab and Gitea and block updater downloads in `AirgapLocal`.
* Require user approval for issue mutations, merges, force pushes, and CLI updates.

## Extensive Verification Plan

* Add unit tests for origin pinning, Azure version fallback, `ADF <-> Markdown`, and release-age checks.
* Add integration tests for mocked forge HTTP responses, `SecretMatcher` log redaction, and `ApprovalReceipt` gates.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
