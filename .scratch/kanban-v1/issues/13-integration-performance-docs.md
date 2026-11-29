# 13: Minimal existing-feature integration and documentation

**What to build:** Verify the existing lean 1.0 feature set together with minimal safeguards and accurate documentation. Covers active AC01–AC07 and AC11–AC12 in [the spec](../spec.md), excluding deferred checklist UI and search. AC08 and AC10 are deferred; public AC09 is separate.

**Blocked by:** 07: Japanese input, paste, all keys, and help; 08: Small terminals, resizing, and terminal restoration; 09: Protection against save failures, conflicts, and corruption.

**Status:** ready-for-agent

- [ ] Verify first launch, creation, title/multiline-description editing, priority, details, confirmed deletion, moves, manual order, and persistence through real CLI/TUI, SQLite, exit, and restart. Reuse scoped prior evidence; record unverified items. Check the common error display, retained input, and stopping on failure without an exhaustive failure matrix.
- [ ] Keep documentation consistent with implemented keys, cancellation, persistence safeguards, runtime requirements, and exclusions. Checklist UI, search, backup/restore, custom repair, and automatic draft restoration are unavailable in 1.0; public installation is unperformed until separately observed.
- [ ] Defer 1,000-task/up-to-100-item timing and large-fixture validation until after 1.0. Retain checklist storage support and impose no task/item count limits or invented timing thresholds.
- [ ] Keep the project-overview README outside this local milestone; prepare it later under separate scope. Do not make README creation or public verification a local-readiness blocker.
- [ ] Obtain explicit human final approval before declaring application v1.0 complete; local readiness does not automatically establish final completion or public AC09.
- [ ] Perform the implementation skill's review, and record performed checks, unverified items, and review results in Comments. Only if claiming environmental isolation, include evidence of allowed and denied operations through real tool/broker paths; do not make the entire legacy toolset mandatory.

## Comments

- 正常系優先の1.0整理によりticket 10–12のバックアップ・復元と退避・中断保護を延期し、統合確認の依存から外した。通常保存の原子性・使用lock・SQLite標準rollbackは維持し、原因別の復旧UIや全障害種別の網羅をこのticketへ移し替えない。Statusと完了チェックは変更しない。

### Approved lean 1.0 scope cutoff

- Restrict integration to the existing feature set and minimum safeguards. Checklist UI, search, large-data measurements, and the later project-overview README do not block local readiness. Public release checks remain in ticket 15. No runtime criteria or status are completed by this scope decision.
