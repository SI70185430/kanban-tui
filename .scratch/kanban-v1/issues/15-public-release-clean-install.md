# 15: Public distribution and clean installation

**What to build:** Distribute a specified version through GitHub Releases using separately authorized publication destinations and authentication. Verify installation and use through the public procedure from a clean supported environment, then hand the result to the user for the final product judgment. Covers AC09, AC11, and AC12 in [the spec](../spec.md).

**Blocked by:** 14: Local release candidate and installer.

**Status:** ready-for-agent

- [ ] Before publication, establish the publication destination's owner, authentication, and operation permissions. Do not repurpose approval of ticket decomposition or historical approvals as permission for authentication or publication.
- [ ] Allow downloading the specified version's binary, installer, checksum, and MIT license notice from public GitHub Releases. Keep the actual publication destination and user documentation consistent.
- [ ] Install through the public procedure in a clean supported Linux x86_64/WSL2 environment without Rust, a DB server, the sqlite3 command, or sudo. Allow downloading the installer with curl, inspecting its contents, and then running it.
- [ ] With the public artifacts, verify rejection of checksum mismatches, rejection of overwriting an existing binary, and explicit opt-in. Do not describe checksums as guaranteeing authenticity.
- [ ] Actually verify startup, task creation, task-status changes, exit, and retention after restart with the installed product. Do not complete AC09 based only on local-candidate verification.
- [ ] Reconcile documentation, coverage of all ACs, and performed versus unperformed checks. Record the implementation skill's review results and evidence of the public path in Comments.
- [ ] Ask the user for final confirmation and record an explicit product-completion judgment in Comments. Do not treat approval of ticket creation as approval of final completion, or revive the old per-stage approval system.
