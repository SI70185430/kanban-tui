# 14: Local release candidate and installer

**What to build:** Prepare a versioned binary, installer, checksum, and MIT license notice for Linux x86_64/WSL2, and verify the installation path in an isolated local destination before publication. Covers the local part of AC09, plus AC11 and AC12, in [the spec](../spec.md). Do not claim successful public release or public installation in this ticket.

**Blocked by:** 13: Integration, large datasets, and user documentation.

**Status:** ready-for-agent

- [ ] Build a binary for supported environments that does not require the user to have Rust, a DB server, or the sqlite3 command. Prepare distribution candidates consistent with the version, checksum, and MIT license.
- [ ] Allow the user to inspect the downloaded installer before executing it. Install to the per-user destination defined in the spec without sudo.
- [ ] On checksum mismatch, do not install or replace an existing binary. Require explicit opt-in to overwrite an existing binary.
- [ ] Document that checksums check integrity rather than guarantee authenticity, and explain officially supported environments, installation steps, and the pre-publication state.
- [ ] Launch the real binary from a temporary local installation destination and verify task creation, task-status changes, exit, and retention after restart. Also observe an invalid checksum, overwrite rejection, and opt-in.
- [ ] Distinguish local verification from the unperformed public path, and record review, installation results, and unverified items in Comments. Do not add sandbox changes, authentication, or publication to this ticket.
