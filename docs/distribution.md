# Distribution and release maintenance

For installation, startup, updates, and removal, see the [installation guide](install.md).

## Release status and support

Version 1.0.0 is a local release candidate, not a published release. Local
verification is not proof of installation in a clean environment or from
public GitHub Releases. Final application completion requires human approval.

The binary targets Linux x86_64 with glibc, including compatible WSL2 Linux
distributions. It does not target native Windows, macOS, ARM64, or musl-based
distributions such as Alpine. SQLite is bundled; the installed application does
not require Rust, a database server, or the sqlite3 command. WSL2's Linux
distribution must satisfy the binary's runtime requirements; WSL2 alone does
not guarantee compatibility.

The locally verified candidate was built on Linux x86_64 with glibc 2.44.
ELF inspection found `/lib64/ld-linux-x86-64.so.2` as its interpreter and
`libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, and `ld-linux-x86-64.so.2` as required
shared libraries. Its highest required glibc symbol version is `GLIBC_2.39`;
the GCC runtime must provide symbol versions through `GCC_4.2.0`.
This is not a static binary. glibc 2.39 or newer and the listed libraries are
necessary requirements, not a tested compatibility guarantee for every matching
distribution. Recheck these requirements when rebuilding the release asset.

## Local candidate preparation and installation

Maintainers build with the toolchain in `mise.toml`. Use a new output directory;
the packaging command refuses an existing output directory. No tag, commit,
network upload, or GitHub Release is created.

```sh
sh scripts/package-release.sh target/release-assets-v1.0.0
```

The output contains:

- `kanban-tui-v1.0.0-linux-x86_64`
- `kanban-tui-v1.0.0-linux-x86_64.sha256`
- `install.sh`
- `LICENSE`

The installer verifies the downloaded binary's checksum, then installs it as `kb`.

The app is MIT-licensed; see [LICENSE](../LICENSE). Dependency licenses remain
applicable. Before publishing a binary, review the licenses/notices required by
its bundled dependencies as well as the selected files and release history.
Do not interpret the application's MIT license as relicensing dependencies.

The public installer only downloads from GitHub. Before publishing, maintainers
can verify the same checksum and placement code with local build assets in an
isolated run by substituting only the download step. This does not verify the
public URL. Check runtime compatibility against the actual built artifact;
a native build is not a promise of compatibility with older distributions.

## Publish the latest release and retire older assets

1. Publish the new stable release with its binary and matching `.sha256`, and
   mark it as Latest on GitHub.
2. Verify installation from the public URL and confirm `kb --version` reports
   the new version.
3. Remove older binaries and their matching `.sha256` files from GitHub
   Releases. Keep the release notes and tags as history.

If a serious vulnerability warrants stopping distribution before a fix is
ready, remove the affected binary and checksum without waiting. Explain the
withdrawal and the status of the fix in the release notes. Do not make an older
release Latest to restore downloads. The installer fails if the Latest assets
are unavailable; it does not fall back.

For a security fix, list the affected versions, the fixed version, and a link to
the [update instructions](install.md#最新版に更新する) in the release notes. Removing
assets does not update installed copies.

## Maintainer flow and local checks

`scripts/package-release.sh` reads the application version with Cargo, builds the
explicit GNU target using `mise exec`, checks the executable's `--version`, and
creates a new asset directory. It never publishes or replaces an existing asset
directory. `Cargo.toml` owns the application version; `mise.toml` owns tool versions.

`scripts/install.sh` resolves GitHub's Latest release once. It downloads both
assets from that exact tag, stages them inside the bin directory, and exposes
the executable only after verifying its SHA-256 checksum. The `.sha256` file
produced by `scripts/package-release.sh` contains exactly 64 hexadecimal digits
followed by one newline, with no filename. A same-filesystem hard link prevents
replacement even if another installer wins a race. Cleanup targets only this
invocation's staging directory. The bin directory and its parents must be trusted.
The matching checksum detects corruption; a checksum fetched from the same
distributor does not authenticate that distributor.

If the latest release cannot be resolved, the installer exits with status 1.
The error distinguishes a curl failure, HTTP 404, a response that lands on the
releases page rather than a tag, and other unexpected HTTP responses. A 404
does not by itself establish that no release has been published.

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
