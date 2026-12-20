# Changelog Fragments

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

Parallel workers must not edit `CHANGELOG.md` directly. Add one flat fragment file at `CHANGELOG.d/<slug>.md` for each task.

## Fragment Format

Use an optional first header line to select the Keep a Changelog section:

```markdown
section: Added
* Add one concise ASD-STE100 sentence that describes the change.
```

Allowed sections are `Added`, `Changed`, `Fixed`, `Removed`, and `Security`. If you omit `section:`, `srx-flow` uses `Added`.

## Rules

* Write one or more bullet lines that start with `* ` or `- `.
* Do not add merge conflict markers.
* Run `./scripts/flow.sh fold-changelog --dry-run` to preview your fragment.
* The Refinery queue folds all fragments into `CHANGELOG.md` under `## [Unreleased]` and deletes folded files once per batch.
