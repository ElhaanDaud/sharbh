---
name: ship
description: "Pick a backlog feature, implement with extensive tests, and run a guarded release."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `<key>`, `--epic <key>`, `--milestone <m>`, `--bump alpha|beta|rc|graduate|patch|minor|major`, `--release none`, `--dry-run`).

1. Run `cargo xtask flow doctor` and `cargo xtask backlog check`. Stop on failure.
2. Select a ready feature from `plan/tasks/`:
   - If `<key>` is given, run `cargo xtask backlog show <key>`.
   - Otherwise run `cargo xtask backlog next` (with any `--epic` or `--milestone` filter).
   - Start a dedicated worktree with `cargo xtask flow start feat-<key>` and claim it with `cargo xtask backlog pick <key>`.
3. Read `plan/tasks/<key>.md`, linked `specs/`, `adr/`, and `features/freeze.md` rows. Confirm the `AGENTS.md` license allowlist and security invariants before editing code.
4. Implement the feature in pure Rust with extensive testing:
   - Write unit tests for core logic, boundary inputs, and invariants.
   - Write integration tests for happy paths, error paths, idempotency, and fail-closed security or redaction checks.
   - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo check --no-default-features -p srx-proto`.
5. Complete the task and run repository gates:
   - Add a concise ASD-STE100 entry at `CHANGELOG.d/<key>.md`.
   - Run `cargo xtask backlog set-status <key> done` and `cargo xtask backlog sync`.
   - Run `cargo xtask validate`, `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`, `cargo xtask flow agents check`, and `cargo xtask package --target all --dry-run`.
   - Commit atomic feature changes inside the worktree with SSH signing and active hooks.
6. Prepare a guarded release:
   - If `--release none` is given, finish through `/land feat-<key> --direct` and stop.
   - Otherwise run `cargo xtask release status` and `cargo xtask release prepare --bump <tier> --dry-run` (default `--bump alpha` during prerelease).
   - Present the test summary, target version, changelog preview, and packager output. Ask the human maintainer to confirm before writing release files, tagging, or pushing. Stop under `--dry-run`.
7. After explicit human confirmation:
   - Run `cargo xtask release prepare --bump <tier>` and commit `chore(release): v<version>`.
   - Rebase linearly onto `origin/main`, push with `git push origin HEAD:main`, create SSH-signed tag `git tag -s v<version> -m "Release v<version>"`, and push `git push origin v<version>`. Never force-push.
   - Remove the worktree with `cargo xtask flow cleanup feat-<key>`.
8. Report the shipped task key, test counts, release version, commit SHA, and signed tag.

<!-- srx:door:generated -->
