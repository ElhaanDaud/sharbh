---
name: report
description: "Draft and file a sanitized Sharbh bug report or feature enhancement request."
disable-model-invocation: true
---

Arguments: `<argument>` (short description, optional `bug` or `feature`, optional `--offline-out <dir>`).

1. Confirm whether this is a `bug` report or a `feature` enhancement. Ask the user if unclear.
   Route security vulnerabilities privately to `SECURITY.md` instead of public issues.
2. Scaffold a JSON draft with safe host metadata:
   `./scripts/flow.sh report prepare <bug|feature> --surface <surface> --crate <crate>`
   Run `./scripts/flow.sh report schema <bug|feature>` if you need enum values or field limits.
3. Replace every `TODO:` field with verified facts, reproduction steps, or acceptance criteria.
   Never include tokens, private keys, raw prompts, or private emails.
4. Validate, redact local paths, and compute the preview digest:
   `./scripts/flow.sh report validate --file <draft.json> --dry-run --json`
5. Show the rendered Markdown title, body, redaction count, warnings, and `body_sha256` to the user.
   Wait for explicit confirmation before filing.
6. File the confirmed report:
   - Online: `./scripts/flow.sh report file --file <draft.json> --confirm-body-sha256 <64-hex>`
   - Offline (`AirgapLocal` or no `gh`): add `--offline-out <dir>` to write sanitized `.md` and `.json` files.
7. Delete any temporary draft file you created and report the issue URL or offline bundle path plus `body_sha256`.

<!-- srx:door:generated -->
