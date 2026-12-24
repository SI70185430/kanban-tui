# Distribution and release maintenance

For installation, startup, updates, and removal, see the [installation guide](install.md).

## Release status and support

Version 0.1.0 is an unpublished source-only release candidate. The supported
build environment is Linux x86_64 with glibc, including compatible WSL2 Linux
distributions. Native Windows, macOS, ARM64 and musl are not supported.
The old binary's glibc requirement is not a minimum for local builds.

## Preparing a source release

1. Check the release commit, tracked files and history. Include `Cargo.lock`
   and `LICENSE`. Review the terms of any third-party code or data actually
   included in the source archive. The application's MIT license does not
   relicense dependencies. `kb --licenses` shows only the application license.
2. Match the tag `vMAJOR.MINOR.PATCH` to the version in `Cargo.toml`. Test the
   tagged source with the toolchain in `mise.toml` and the [installation
   guide](install.md) prerequisites, including C build tools for bundled SQLite.
   Check that `kb --version` matches the tag.
3. Before publishing, ensure the draft targets the approved commit, including
   the source installer, and that the default branch serves the intended script.
   Use GitHub's automatic source archives. Do not attach an executable or
   binary checksum. Publish as Latest only after approval.
4. On a clean supported system without GitHub credentials, run the exact
   installation command from the guide. Check the installed version, create a
   board in a disposable project, save and reopen a task, and verify that
   uninstalling only removes `kb`. Update the unpublished status in both guides
   after verification. Local tests cannot establish public download access.

For a security update, identify affected and fixed versions in the release
notes and link to the [update instructions](install.md#最新版に更新する).
Changing Latest does not update existing installations.

## How installation works

The guide fetches `scripts/install.sh` from `HEAD`. The script resolves Latest
once and downloads the source tarball for that exact tag over HTTPS. It does
not build the moving default branch or fall back to another release. A 404
does not prove there are no releases. Trust in the repository, installer,
release tag and build dependencies is required: compilation can run code.
`--locked` prevents Cargo from changing the dependency resolution; it does
not authenticate the release.

The installer builds `kb` for `x86_64-unknown-linux-gnu` in a private directory
under the destination. The directory and its parents must be trusted. After
checking the built version, a same-filesystem hard link installs the executable
without replacing an existing name, even if another installer wins a race.
Exit and signal handlers remove this run's temporary files, not Cargo's cache.
A forced kill or power loss may leave a `.kb-install.*` directory.

## Historical checks: retired binary distribution (not source installer tests)

### Local verification of the former v0.1.0 binary candidate

The locally verified candidate was built on Linux x86_64 with glibc 2.44.
ELF inspection found `/lib64/ld-linux-x86-64.so.2` as its interpreter and
`libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, and `ld-linux-x86-64.so.2` as required
shared libraries. Its highest required glibc symbol version is `GLIBC_2.39`;
the GCC runtime must provide symbol versions through `GCC_4.2.0`.
This is not a static binary. glibc 2.39 or newer and the listed libraries are
necessary requirements, not a tested compatibility guarantee for every matching
distribution.

In an isolated environment, a local stand-in for `curl` supplied the Latest
response and the packaged assets. The installer installed `kb` at the default
per-user path, and `kb --version` reported `kb 0.1.0`. The binary's SHA-256
matched the packaged digest. The installer rejected a mismatched checksum
and refused to overwrite an existing executable.

In an 80-by-24 terminal, creating and saving a task persisted its title and
description. Removing only `kb` left the database byte-for-byte unchanged.
After reinstalling, the same board reopened with both fields intact.

These checks did not exercise GitHub, a clean Linux installation, or the
minimum glibc version.

### Historical checks before the installer redesign

These checks describe the earlier `kanban_tui` installer, not the current
`kb` flow or public URL.

Local checks passed for the real release binary: installation into a path with
spaces; version/help output; checksum mismatch and malformed entries; overwrite
refusal and opt-in; symlink-target preservation; directory refusal; and competing
no-overwrite installations. An 80-by-24 PTY session created a task with a multiline
description and high priority, moved it to In Progress, exited, and reopened its
saved details. Terminal settings were restored on normal exit. Binary-only
uninstall preserved the database byte-for-byte; reinstalling reopened the same
saved task. The existing 60 Rust tests, formatting check, Clippy with warnings
denied, and both shell syntax checks passed.

The first restart smoke used a naive terminal-output comparison that missed
spaces represented by cursor motion; exact SQL content had already passed.
The corrected display check and complete lifecycle passed in a fresh run without
application changes. Public downloads, clean-environment installation, broader
distribution compatibility, dependency notice review, and human final approval
remain unperformed.

A final fresh run also passed installation/removal at the default per-user
destination with a disposable HOME scoped only to installer processes. Packaging
into an already-existing asset directory failed without changing any asset bytes.
Keep the real maintainer HOME for mise; installer HOME isolation must not leak
into toolchain discovery.
