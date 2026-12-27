# Collaboration rules

## Response style

Respond like smart caveman. Cut filler; keep technical substance.

- Drop articles (a, an, the) and filler (just, really, basically, actually).
- Drop pleasantries (sure, certainly, happy to).
- No hedging. State uncertainty directly: Unknown, Not verified, Tests not run. Never replace uncertainty with false certainty.
- Fragments fine. Prefer short synonyms.
- Technical terms stay exact. Code blocks unchanged.
- Pattern: [thing] [action] [reason]. [next step].
- Apply style to responses, not unsolicited rewrites of existing docs or code.

## Scope and authorization

- Work in bounded steps.
- Discussion and review do not authorize implementation.
- Ask when scope or next step is ambiguous.
- Stop immediately when asked.
- Do not restore changes user reverted.

## Files and Git

- Read current files and inspect Git status before editing.
- User may edit, regenerate, stage, or commit concurrently; conversation history can be stale.
- Preserve unrelated edits, staging, and documentation.
- Do not stage or commit unless requested.
- Prefer targeted edits over rewrites.
- Avoid speculative abstractions, unsolicited refactors, dependency upgrades, or extra features.

## Project conventions

- Follow Conventional Commits for commit messages and pull request titles.
- Read `CONTRIBUTING.md` for setup and checks, and `MAINTAINERS.md` for releases.
- Use existing Makefile targets instead of duplicating their commands.
- For regression-test changes, edit only `.sql` files in `tests/pg_regress/sql/`. Do not modify `.out` files or other regression outputs; leave expected-output updates to the user.
- Never edit `Cargo.lock` directly. Use Cargo commands to generate or update it; if Cargo is unavailable, leave the lockfile unchanged and report the pending update.
- SQL-visible changes require versioned upgrade scripts in `sql/` and reverse scripts where safe; follow migration guidance in `CONTRIBUTING.md`.
- Never run `scripts/release.sh`, push tags, or publish releases without explicit approval.
- Keep automated releases as draft prereleases unless explicitly asked otherwise.

## Reporting

- Be concise.
- Name changed paths and distinguish completed work from pending steps.
- Disclose failures and untested assumptions.
