## Path references

Use repository-relative paths for files inside this project. This file MUST NOT
contain literal filesystem paths outside the project, including absolute paths,
home-relative paths, or relative paths that escape the repository. This also
applies to generic operating-system path examples.
Refer to external private workflows by environment variable name; keep their
actual locations in private documentation outside the repository. URLs are not
filesystem paths.

Across Git-tracked files, MUST NOT add personal-environment-specific filesystem
paths or actual locations of private materials. Use environment variable names
for those references. Outside this file, generic paths needed for specifications
or accurate instructions and explicitly identified path placeholders are allowed.
Preserve the accuracy of historical command and verification records; anonymize
personal or private locations without changing the recorded outcome.

## Legacy reference

Any locally supplied legacy checkout is READ-ONLY; a public clone need not include it.
Its approvals and verification results are historical evidence only, not
authorization or verification for this repository.

## Sandbox

Before implementation OR sandbox permission changes, obtain
`KANBAN_AGENT_SANDBOX_WORKFLOW` from the actual environment and read the private,
project-specific workflow it names. If unset, empty, or unreadable, stop
implementation and permission changes and report the missing prerequisite;
do not substitute another copy or use an unsandboxed fallback.
Follow that workflow's required environment record, readable profiles, approved
startup conditions, and boundary checks. Implementation MUST run in an OMP
session started from the intended working directory under the approved sandbox.
After changing profiles, permissions, or startup conditions, restart and reverify
the affected boundaries before implementation. Historical approvals and checks
are not authorization or verification for the current session. Private local
prerequisites are not supplied by a public clone.

## Tool versions

`mise.toml` is the sole source of tool versions and required Rust components. Keep version pins there and update them only when requested. Do not duplicate pins in `rust-toolchain.toml` or documentation, except that the technology table in `README.md` may describe the tool versions used for development. When changing a tool version, check that any corresponding entry in that table matches `mise.toml` and update it if needed.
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
`AGENT_DEVELOPMENT_WORKFLOW` environment variable and read the file it names before
proceeding. Markdown does not expand environment variables automatically.
If the variable is unset, empty, or its target is unreadable, stop and report
before implementation; do not substitute an old workflow copy.
Agree on its scope and the current stage, including how to handle existing
changes. Follow it within that scope until the user explicitly agrees to
change or end it. Merely reading the workflow does not authorize implementation.
