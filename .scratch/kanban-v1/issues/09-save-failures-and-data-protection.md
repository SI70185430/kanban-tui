# 09: Protection against save failures, conflicts, and corruption

**What to build:** Verify the existing lean 1.0 operations through the real CLI/TUI and SQLite, retaining transactional saves, no false success, failure stop, usage lock, startup refusal, and standard rollback. Covers the protection-related part of AC01 and AC07 in [the spec](../spec.md). Add only minimal existing-feature safeguards; deferred checklist UI/search, backup/restore, custom recovery, and exhaustive failure matrices are not blockers.

**Blocked by:** 02: Task details, editing, and confirmed deletion; 03: Moving tasks between columns and manual ordering.

**Status:** ready-for-agent

- [ ] Save each operation in one transaction and update the confirmed display only after commit succeeds. On failure, do not partially confirm, falsely report success, or erase drafts. Keep input validation within the form; use the common display for other errors and retain the original diagnostic details.
- [ ] Reject a second instance of this tool in another process using a non-waiting usage lock. Do not monitor external-tool operations, commits, or DB/lock replacement. Explicitly exclude external editing, deletion, and replacement while the board is in use.
- [ ] Do not replace a DB that fails to load with an empty board, and reject unsupported identifiers and versions. Do not automatically migrate or apply DDL changes to an existing schema. Do not perform exhaustive schema or integrity prechecks; validate stored values during normal loading. External modification under the same identifier is out of scope. Allow byte changes from SQLite's standard rollback before format validation. Compatibility with or migration from the legacy DB is not required.
- [ ] On save failure, perform the required rollback and retain the original SQL error details and in-memory draft. Halt that Store on any failure in BEGIN, the operation, or COMMIT, not only when the outcome is uncertain. Do not automatically retry or continue using the same Store; explicitly reopen and check the saved outcome. Do not add automatic draft safekeeping, restoration on the next launch, or cause-specific recovery UI. Distinguish performed and unverified disk-full and permission-failure checks; do not assume coverage of every failure type.
- [ ] Check actual process termination during saving and normal opening from a hot journal, leaving no partial changes from uncommitted operations and allowing subsequent saves and opens. If termination occurs immediately after commit, treat the consistent DB as authoritative; do not guarantee an exactly-once response on screen.
- [ ] Observe rejection and resumption through the real CLI/TUI, separate processes, and real SQLite. Record the results in Comments, distinguishing them from earlier store verification. Defer custom repair, preservation, candidate application, and explicit resumption until after 1.0; do not confuse them with standard rollback.

## Comments

### 2026-10-17: 旧DB互換要件の撤去

- 利用者の承認により旧DBとの互換性・移行を要件から外した。判断経緯は[ticket 01](01-first-run-and-persistence.md)を参照する。新側の保存形式は別途承認を得て定義し、非対応DBの変更拒否・破損時のデータ保護は維持する。Statusと完了チェックは変更していない。

### 保存コア簡素化の採用

- 利用者の指示により、外部変更検出と独自DB復旧を1.0から外し、SQLite標準rollbackを通常openで許可する方針へ受入条件を更新した。SQLエラーは元のrusqliteエラーを保持する `Sql` に統一し、使用lock・明示rollback・結果不明時の停止は残す。
- storeの実装・15件のテストと実consumerの証拠は[ticket 01](01-first-run-and-persistence.md)の最新記録を参照する。実CLI/TUIへの接続、実filesystemの容量不足、permission失敗の今回の再検証は未実施であり、Statusと完了チェックは変更しない。

### 1.0の正常系優先・追加簡素化

- 利用者の承認により、失敗後停止を全Store操作へ揃え、網羅的な起動時検査と原因別の復旧導線を1.0から外した。使用lock・制約・transaction・rollback・保存値の通常読込時検証・SQLite標準rollbackは維持する。
- 16件のテストと実Store consumerでの停止・rollback・明示再openの証拠は[ticket 01](01-first-run-and-persistence.md)を参照する。TUI/CLI接続と実filesystemのENOSPC/permission試験を完了扱いにしない。Statusと完了チェックは変更しない。

### Approved lean 1.0 scope cutoff

- Apply the unchecked criteria to existing creation, editing, priority, deletion, moves, manual ordering, and persistence only. Reuse scoped prior evidence and record remaining observations without claiming every failure cause or environment is covered. This decision changes neither status nor verification checkboxes.
