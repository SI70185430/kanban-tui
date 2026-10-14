## Legacy reference

Any locally supplied legacy checkout is READ-ONLY; a public clone need not include it.
Its approvals and verification results are historical evidence only, not
authorization or verification for this repository.

## Sandbox

The environment record `.scratch/kanban-v1/nono-environment.md` and launcher `./scripts/omp-nono` are private local prerequisites, not included in a public clone; publication does not reproduce the private sandbox.
Before implementation OR sandbox permission changes, first ensure the record exists and is readable and the launcher exists, is readable and executable. If either is missing or inaccessible, stop implementation/permission changes and report the missing local prerequisites; never generate, copy or download substitutes or use an unsandboxed fallback.
When present, MUST read the environment record first; implementation MUST run in an omp session started through the launcher. An existing launcher-started session MAY be reused while its sandbox profile, permissions and startup conditions remain unchanged. After changing any of these, start a new session through the launcher and reverify the affected boundaries before implementation. The record's profile and boundary-check requirements remain mandatory.

## Agent skills

### Issue tracker

Issues and specs are tracked as local Markdown files under `.scratch/`. Before creating, fetching, or updating tickets, read `docs/agents/issue-tracker.md`.

### Triage labels

Triage uses the five canonical role strings. Before assigning a triage status, read `docs/agents/triage-labels.md`.

### Domain docs

Domain documentation uses a single-context layout: root `GLOSSARY.md` and `docs/adr/`. Before exploring domain concepts or proposing design changes, read `docs/agents/domain.md`.
