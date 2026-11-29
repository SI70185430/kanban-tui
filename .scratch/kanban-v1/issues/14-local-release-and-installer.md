# 14: Local release candidate and installer

**What to build:** Prepare a versioned binary, installer, checksum, and MIT license notice for Linux x86_64/WSL2, and verify the installation path in an isolated local destination before publication. Covers the local part of AC09, plus AC11 and AC12, in [the spec](../spec.md). Do not claim successful public release or public installation in this ticket.

**Blocked by:** 13: Minimal existing-feature integration and documentation, scoped to current features/minimal safeguards. Deferred checklist UI, search, large-data measurements, README, and ticket 15 public verification are not local-readiness prerequisites.

**Status:** ready-for-agent

- [x] Build a versioned Linux x86_64 GNU binary with bundled SQLite, checksum, installer, and MIT license. Users need no Rust, DB server, or sqlite3 command. Document the exact observed host runtime requirements; bundled SQLite does not imply static glibc or a broad clean-environment guarantee.
- [x] Install to the per-user destination defined in the spec without sudo. Resolve only GitHub's Latest stable release, without accepting an installer version override or falling back.
- [x] On checksum mismatch, do not install or replace an existing binary. Refuse to overwrite an existing `kb`; update by removing the executable and reinstalling.
- [x] Document that checksums check integrity rather than guarantee authenticity, and explain officially supported environments, installation steps, and the pre-publication state.
- [x] Document binary-only uninstall: remove only the installed `kb` executable from the selected bin directory. Preserve every project's `.kanban-tui` directory and database; do not remove project data, edit PATH/shell configuration, or require sudo.
- [x] Launch the real binary from a temporary local installation destination and verify task creation, task-status changes, exit, and retention after restart. Also observe invalid-checksum and existing-destination refusal. See Comments for which outcomes were verified at each checkpoint.
- [x] Distinguish local verification from the unperformed public path, and record review, installation results, and unverified items in Comments. Do not add sandbox changes, authentication, or publication to this ticket.

## Comments

### Approved lean 1.0 scope cutoff

- This milestone prepares local distribution assets and an inspectable explicit-version installer, not a published release. Local/offline verification cannot complete public AC09. All acceptance checkboxes remain unchecked pending observed evidence; no checks were performed by this scope update.
- Final application v1.0 completion requires explicit human final approval and is never inferred from packaging or local readiness.

### Local preparation and blocked release build

- Prepared `scripts/install.sh`, `scripts/package-release.sh`, `docs/distribution.md`, and the application's MIT `LICENSE`; set the package and lockfile application version to 1.0.0 and added CLI version reporting. These changes are not a verified release or a human-approved completion.
- Observed current-session sandbox guards before implementation: intended cwd, `NoNewPrivs=1`, `Seccomp=2`, required record/profile/skill readability, anonymous repository write access, and expected profile/legacy/review write denials. `nono why --self` also confirmed installed-package write denial. Profiles and permissions were not changed.
- Both shell scripts passed `sh -n`; the real installer's `--help` exited successfully. No installation, replacement, uninstall, or installed-binary TUI behavior has been verified yet.
- The actual `mise exec -- cargo build --release --locked --target x86_64-unknown-linux-gnu` failed while compiling bundled SQLite: `/usr/include/stdc-predef.h` was denied. `nono why --self --path /usr/include/stdc-predef.h --op read` confirmed `DENIED / path_not_granted`. No permission bypass, cached-binary substitution, or unsandboxed retry was used.
- Retained the failed run at repo-relative `tmp/release-local.sMjw0L3H/`. The release artifact, exact ELF runtime requirements, local install/error-path/uninstall checks, and actual installed-app restart smoke remain blocked pending an approved sandbox restart with the required compiler-header read access and fresh boundary checks. Public distribution and README remain outside this milestone.

### Include-enabled restart and local verification checkpoint

- After the user's profile-maintenance restart, fresh local guards passed: required workflows/profile/environment record readable, intended cwd, `NoNewPrivs=1`, `Seccomp=2`, anonymous repository temporary write, protected profile/workflow/legacy/review write refusal, installed-package write refusal, and bidirectional PTY transfers. `/usr/include/stdc-predef.h` was readable; capability diagnosis confirmed `/usr/include` read allowed and write denied. This implementation session did not edit profiles, permissions, or the private sandbox workflow.
- Real release packaging completed through `mise exec -- cargo build --release --locked --target x86_64-unknown-linux-gnu`. It produced the 1.0.0 executable, SHA-256 entry, inspectable installer, and application MIT license without publication. ELF inspection on a glibc 2.44 host found a GNU loader, libc/libm/libgcc runtime dependencies, required glibc symbols through 2.39, and GCC runtime symbols through 4.2.0. `docs/distribution.md` records these limits, not a clean-host compatibility guarantee.
- Local installation into a path with spaces verified the actual executable's version/help and executable permissions. Observed checksum mismatch on both fresh install and forced replacement, malformed checksum filenames/extra entries, existing-destination refusal, explicit replacement, symlink replacement without changing its target, directory refusal, invalid version refusal, and a competing no-overwrite pair with exactly one winner. Rejected checksums preserved the existing executable; staging directories were removed.
- The installed release executable ran in a real 80-by-24 PTY: create `Release task`, enter a two-line description, select High priority, save, move to In Progress with `m`, `l`, `m`, and exit. Exact SQL content and `PRAGMA integrity_check` passed. Restart displayed the saved task and both description lines. Normal exits restored terminal settings. Binary-only removal preserved the database bytes; reinstall and another startup retained the task.
- `mise exec -- cargo fmt --check`, `mise exec -- cargo clippy --locked --all-targets -- -D warnings`, all 60 existing Rust tests, and `sh -n` for both scripts passed. No permanent wiring/source-text tests were added.
- Retained `tmp/release-restart.Q72FCiJz/`: its smoke comparator failed to recognize a title whose blank was represented by terminal cursor motion, after exact SQL assertions had passed. A corrected comparator and complete lifecycle passed in a fresh run without application changes. Retained `tmp/release-confirm.zLjjG6I9/`: the lifecycle passed, but an auxiliary packaging-refusal probe timed out after accidentally passing its disposable HOME to mise. HOME isolation belongs only to the installer probe; a final fresh run scopes it accordingly.
- Acceptance checkmarks record local implementation/observations, not human review or final application approval. Human review has not begun and remains pending. Public URL installation, clean-environment verification, wider Linux compatibility, dependency license/notice review before publication, README, commits, and publication remain outside this checkpoint or explicitly unperformed.
- The final fresh run completed the full packaging/installer/real-PTY lifecycle and additionally passed default per-user installation/removal under an installer-only disposable HOME. An attempted package into the existing output directory failed while every asset's bytes remained unchanged. All final child processes exited, and only the successful owned `tmp/release-final.aEpfya0h/` run was removed; failed runs above and the earlier header-denied run were preserved. No commit, publication, or README generation was performed.

### Latest-only installer checkpoint

- The current installer supersedes the historical explicit-version and overwrite-opt-in behavior above. It installs as `kb`, accepts neither an installer version override nor overwrite opt-in, and fails without falling back if Latest or either required asset is unavailable. `kb --version` still reports the installed version.
- `sh -n scripts/install.sh` and `sh scripts/package-release.sh` (with an isolated output directory) passed. A local `curl` fixture served the generated binary and checksum. The installer selected Latest, installed `kb`, and the installed executable reported `kb 1.0.0`. The installer refused to replace the existing executable and rejected `--version` before making a request.
- The fixture's request log confirmed no older-release requests when there was no published release, when the Latest binary was unavailable, or when its checksum was unavailable. No executable was installed in those cases. Removing and reinstalling only `kb` at a custom `--bin-dir` left an isolated project database byte-for-byte unchanged.
- This checkpoint did not rerun the full TUI lifecycle or inject an invalid checksum. No GitHub release operations or public URL verification were performed. Public verification stays in ticket 15.

### Installer documentation scope

- The user approved removing the requirement to inspect the downloaded installer before execution. The standard `curl ... | sh` guide and installer behavior are unchanged. The earlier checkpoints remain historical records; no new runtime verification or publication was performed for this specification change.

### Hash-only release checksum

- The user approved changing the `.sha256` format to exactly 64 hexadecimal digits and one newline, with no filename. Packaging and installation now use only this format; older locally generated assets need to be regenerated. No release was published or changed.
- Offline packaging generated the expected checksum for the real release executable. An isolated run substituting only the download step installed with the generated checksum and its uppercase equivalent, and rejected a filename suffix, a missing newline, an extra line, an embedded NUL byte, a short digest, and a digest mismatch. Successful verification data was removed; no public URL was tested.
