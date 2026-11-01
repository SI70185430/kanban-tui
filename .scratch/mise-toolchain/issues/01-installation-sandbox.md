# mise installation: temporary archive read blocked

Status: ready-for-human

## Scope

Adopt mise for tool versions only: pin Rust and require rustfmt/Clippy in mise.toml, retain rustup and its global default, use explicit mise exec, and document the execution contract in root AGENTS.md. No shell activation or mise tasks.

## Blocker

The restarted OMP session has the approved PTY profile and one-off grants for ~/.local/bin, ~/.local/share/mise, ~/.config/mise and ~/.local/state/mise. Actual Bash guards passed for cwd, readable prerequisites, NoNewPrivs=1, Seccomp=2, writable installation directories and expected write denials for the installed profile, legacy checkout and review store.

The official https://mise.run installer selected mise 2026.10.22 and downloaded an archive into a mktemp directory. Checksum verification then failed because the archive could not be read. `nono why --self --path /tmp --op read` reported DENIED / insufficient_access: /tmp has write-only access from group:system_write_linux. The installer uses mktemp for both download and extraction; its checksum-mismatch message followed a read-permission failure, not evidence of a mismatched digest.

## Required decision

A new session with explicitly approved temporary-file read access is required before retrying the installer. Do not bypass the denial by moving the blocked operation to a different path, disabling checksums, editing installed profiles/packages, or using an unsandboxed fallback. Options are a one-off restart granting /tmp read access, or a user-reviewed profile draft promoted outside the sandbox. /tmp read access exposes other readable temporary files and must be an explicit decision.

## Comments

- User confirmed restarting with Option A. Verified process ancestry included all four mise-related grants and the approved Herdr bash wrapper.
- Installation command: `env MISE_INSTALL_HELP=0 sh .nono-tmp/mise-install.sh && mise --version`.
- Output: `shasum: ./mise-v2026.10.22-linux-x64.tar.zst: Permission denied`; installer stopped before installing the executable.
- A native glob of /tmp was also denied. No retry of the installation or checksum verification through a different location was attempted.
- Product code, mise.toml, AGENTS.md, shell startup files and installed sandbox profiles remain unchanged. Rust configuration, build/tests/fmt/Clippy and live-TUI smoke are still pending.
- Resolution: user restarted with the four mise grants and explicit `/tmp` read access. Verified current process ancestry, cwd, readable local prerequisites, NoNewPrivs=1, Seccomp=2, installation/temp access, and preserved write denials for installed profiles, legacy checkout and review store.
- The official installer completed with checksum verification enabled. Installed mise 2026.10.22 at `~/.local/bin/mise`; no shell startup files or installed sandbox profiles were changed.
- Added root mise.toml as the sole version source, selecting the minimal Rust toolchain with rustfmt and Clippy. Added root AGENTS.md rules for explicit mise exec, provisioning and reporting unavailable prerequisites without silent fallback.
- Verified selected rustc/cargo and required components through mise. The selected toolchain is overridden by RUSTUP_TOOLCHAIN inside mise; the rustup global default remains stable outside mise.
- Passed `mise exec -- cargo build --locked`, `mise exec -- cargo test --locked` (37 tests), `mise exec -- cargo fmt --all -- --check`, and `mise exec -- cargo clippy --locked --all-targets -- -D warnings`.
- Live PTY smoke: `mise exec -- cargo run --locked -- --project <disposable project>`, confirmed creation with y, observed all three board columns and the created SQLite database, quit with q, observed exit 0 and restored terminal attributes. The initial smoke matcher timed out because ANSI cursor positioning separated Japanese characters; normalizing control sequences fixed the harness without product changes. Disposable projects were removed.
- Implementation and verification are complete; the installation blocker and its human restart requirement above are historical and resolved. No mise tasks, shell activation, tool-version duplicates or permanent test scaffolds were added.
