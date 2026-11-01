## Legacy reference

Any locally supplied legacy checkout is READ-ONLY; a public clone need not include it.
Its approvals and verification results are historical evidence only, not
authorization or verification for this repository.

## Sandbox

The environment record `.scratch/kanban-v1/nono-environment.md` and the required externally installed nono workflow profile extending `omp` and base profile extending `nolabs-ai/omp` are private local prerequisites, not included in a public clone; publication does not reproduce the private sandbox.
Before implementation OR sandbox permission changes, first ensure the record and both profiles exist and are readable. If any is missing or inaccessible, stop implementation/permission changes and report the missing local prerequisites; never generate, copy or download substitutes or use an unsandboxed fallback.
MUST read the environment record first; implementation MUST run in an OMP session started from the intended working directory. Outside Herdr, use `nono run --profile omp-agent-workflows --allow-cwd -- omp`. Inside Herdr, use the approved minimal host-shell exception `HERDR_AGENT=omp bash -c 'nono run --profile omp-agent-workflows --allow-cwd -- omp; exit $?'`; keep host bash for the Herdr hint, without `exec` optimization or a fixed cwd. Both forms use standard defaults; no custom launcher is required. These startup commands supersede the environment record's earlier `--profile omp` commands; its historical observations are not verification of the current profile.
An existing sandbox session MAY be reused while its profile, permissions and startup conditions remain unchanged. After changing any of these, start a new session with the applicable command above and reverify the affected boundaries before implementation. The record's boundary-check requirements remain mandatory.

## Tool versions

`mise.toml` is the sole source of tool versions and required Rust components. Keep version pins there; update them only when requested, without duplicating them in documentation or `rust-toolchain.toml`.
Run Rust development commands through `mise exec -- …` (build, test, fmt, clippy, and run); shell activation and mise tasks are not required.
Use `mise install` to provision the configured toolchain within the approved sandbox and task scope. Retain the existing rustup installation and global default.
If mise is unavailable or installation is blocked, report the missing prerequisite; do not silently fall back to system Rust.


## Repository-local verification

Before automated tests, smoke checks, or manual CLI/TUI verification, obtain
`AGENT_VERIFICATION_WORKFLOW` from the actual environment and read the file it
names. If unset, empty, or unreadable, stop verification and report the missing
prerequisite; do not substitute another copy.
Use repo-root `tmp/` as the verification root, distinct from existing `.nono-tmp/`
handoff/runtime data. The shared document owns the detailed verification rules.


## Agent skills

### Issue tracker

Issues and specs are tracked as local Markdown files under `.scratch/`. Before creating, fetching, or updating tickets, read `docs/agents/issue-tracker.md`.

### Triage labels

Triage uses the five canonical role strings. Before assigning a triage status, read `docs/agents/triage-labels.md`.

### Domain docs

Domain documentation uses a single-context layout: root `GLOSSARY.md` and `docs/adr/`. Before exploring domain concepts or proposing design changes, read `docs/agents/domain.md`.

### Human review workflow

When the user explicitly requests the human review workflow, obtain the
`AGENT_REVIEW_WORKFLOW` environment variable and read the file it names before
proceeding. Markdown does not expand environment variables automatically.
If the variable is unset, empty, or its target is unreadable, stop and report
before implementation; do not substitute an old workflow copy.
Agree on its scope and the current stage, including how to handle existing
changes. Follow it within that scope until the user explicitly agrees to
change or end it. Merely reading the workflow does not authorize implementation.
