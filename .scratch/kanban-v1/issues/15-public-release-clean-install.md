# 15: Public distribution and clean installation

**What to build:** Under separate explicit permission, distribute the latest stable release through GitHub Releases using authorized destinations and authentication, then actually verify the public install path in a clean supported environment. Covers public AC09, AC11, and AC12 in [the spec](../spec.md). This unperformed public milestone is not a prerequisite for local implementation/distribution readiness. Final application v1.0 completion requires explicit human approval, never automatic completion.

**Blocked by:** 14: Local release candidate and installer.

**Status:** ready-for-agent

- [ ] Before publication, establish the publication destination's owner, authentication, and operation permissions. Do not repurpose approval of ticket decomposition or historical approvals as permission for authentication or publication.
- [ ] Make the latest stable release's binary, installer, checksum, and MIT license notice available through public GitHub Releases. Keep the publication destination and user documentation consistent. Follow the [release asset withdrawal policy](../../../docs/distribution.md) for older or affected binaries and checksums.
- [ ] Install through the documented `curl ... | sh` procedure in a clean supported Linux x86_64/WSL2 environment without Rust, a DB server, the sqlite3 command, or sudo.
- [ ] Confirm that the public installer selects the latest stable release and never falls back when it is unavailable. With the public artifacts, verify rejection of checksum mismatches and refusal to overwrite an existing `kb`. Do not describe checksums as guaranteeing authenticity.
- [ ] Actually verify startup, task creation, task-status changes, exit, and retention after restart with the installed product. Do not complete AC09 based only on local-candidate verification.
- [ ] Reconcile documentation, coverage of all ACs, and performed versus unperformed checks. Record the implementation skill's review results and evidence of the public path in Comments.
- [ ] Ask the user for final confirmation and record an explicit product-completion judgment in Comments. Do not treat approval of ticket creation as approval of final completion, or revive the old per-stage approval system.

## Comments

### Approved lean 1.0 scope cutoff

- Publication, authentication, and public clean-install verification remain separately authorized and unperformed. Keep every public acceptance criterion unchecked until its own observations exist; local installer tests are not public-path evidence.
- Reconcile only active lean 1.0 acceptance criteria for this release, with checklist UI, search, backup/restore, and large-data measurements explicitly deferred. Human final application approval and successful public verification are distinct judgments; neither can be inferred from local readiness.
