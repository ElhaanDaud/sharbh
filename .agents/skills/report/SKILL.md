---
name: report
description: "Draft, audit via cold EGM, redact, and file a bug report or feature request."
disable-model-invocation: true
---

Arguments: `<argument>` (short description, optional `bug` or `feature`, optional `--offline-out <dir>`).

1. Confirm whether this is a `bug` report or a `feature` enhancement. Ask the user if unclear.
   Route security vulnerabilities privately to `SECURITY.md` instead of public issues.
2. Scaffold a JSON draft with safe host metadata:
   `cargo xtask flow report prepare <bug|feature> --surface <surface> --crate <crate>`
   Run `cargo xtask flow report schema <bug|feature>` if you need enum values or field limits.
3. Replace every `TODO:` field with verified facts, reproduction steps, or acceptance criteria.
   Never include tokens, private keys, raw prompts, or private emails.
4. Validate, redact local paths, and compute the preview digest:
   `cargo xtask flow report validate --file <draft.json> --dry-run --json`
5. Run a cold EGM draft audit in parallel (`egm-comprehension`, `egm-codebase-details`, `egm-style`):
   - Strip internal jargon and check ASD-STE100 clarity.
   - Verify concrete reproduction facts, license impact, and invariant references.
   - Catch any residual secret, email, or raw host-path leak.
   Log `AirgapLocal` `AvailabilityHold` explicitly if subagents are unavailable offline.
   Re-run `validate` after any draft edit so `body_sha256` stays exact.
6. Show the rendered Markdown title, body, redaction count, warnings, EGM status, and `body_sha256` to the user. Wait for explicit confirmation before filing.
7. File the confirmed report:
   - Online: `cargo xtask flow report file --file <draft.json> --confirm-body-sha256 <64-hex>`
   - Offline (`AirgapLocal` or no `gh`): add `--offline-out <dir>` to write sanitized `.md` and `.json` files.
8. Delete any temporary draft file and report the issue URL or offline bundle path plus `body_sha256`.

<!-- srx:door:generated -->
