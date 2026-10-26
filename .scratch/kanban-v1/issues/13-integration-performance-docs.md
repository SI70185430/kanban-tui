# 13: Integration, large datasets, and user documentation

**What to build:** Verify everyday product operations together, and provide measured large-board results and user documentation that matches the implementation. Covers AC01–AC07 and AC10–AC12 in [the spec](../spec.md). Backup/restore (AC08) is deferred until after 1.0 and is not a prerequisite for this ticket.

**Blocked by:** 07: Japanese input, paste, all keys, and help; 08: Small terminals, resizing, and terminal restoration; 09: Protection against save failures, conflicts, and corruption.

**Status:** ready-for-agent

- [ ] Verify AC01–AC07 together through the real CLI/TUI, real SQLite, exit, and restart, distinguishing earlier tickets' evidence from unverified items. Focus on successful paths, and check the common error display, input retention, and halting on failure. Do not treat unmet criteria as complete or make deferred AC08 mandatory.
- [ ] Use a fixture with 1000 tasks and up to 100 checklist items per task to exercise startup, search, moves, editing, and saving, and record elapsed times.
- [ ] Check the same fixture for missing or duplicated data, ordering, or checked states, and for crashes. Compare again after restart. Do not introduce unagreed time thresholds or storage-count limits.
- [ ] Present responsiveness so the user can judge it from measured results. Do not confuse the user's judgment with measured values.
- [ ] Keep Japanese user documentation about first launch, keys, cancellation, save protection, supported environments, and exclusions consistent with the implementation. Explicitly state that backup, restore, custom repair, and automatic draft restoration are unavailable in 1.0, and that public installation remains incomplete if not performed.
- [ ] Perform the implementation skill's review, and record performed checks, unverified items, and review results in Comments. Only if claiming environmental isolation, include evidence of allowed and denied operations through real tool/broker paths; do not make the entire legacy toolset mandatory.

## Comments

- 正常系優先の1.0整理によりticket 10–12のバックアップ・復元と退避・中断保護を延期し、統合確認の依存から外した。通常保存の原子性・使用lock・SQLite標準rollbackは維持し、原因別の復旧UIや全障害種別の網羅をこのticketへ移し替えない。Statusと完了チェックは変更しない。
