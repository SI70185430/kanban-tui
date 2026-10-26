# 12: Recovery from interrupted restores and safekeeping failures

**What to build:** Protect the original DB, independently preserved DB, and evidence needed for recovery when restoration or safekeeping fails or the real process is interrupted, and allow safe resumption through the product CLI. Covers the failure and interruption part of AC08 in [the spec](../spec.md).

**Blocked by:** 11: Restore with validation and independent safekeeping.

**Status:** ready-for-agent

**Scope:** Deferred until after 1.0 with additional user approval. This is a future requirement coupled with backup and restore, not a 1.0 completion criterion or a prerequisite for integration verification.

## Requirements to consider after 1.0

- [ ] Protect existing data during actual disk-full and permission failures while preserving the DB independently; do not replace the original DB first.
- [ ] Actually terminate the product process at the boundaries of safekeeping, replacement, and completion notification. Check the states of the original DB, independently preserved DB, and recovery evidence, and check resumption behavior.
- [ ] On startup after failure or interruption, do not report an inconsistent state as success. Retain the necessary recovery information and show it to the user.
- [ ] Resumption must not silently overwrite the protected original DB or independently preserved DB, and must reach a validated, consistent board. Do not guarantee complete recovery of damaged storage itself.
- [ ] Record interruption, failure, resumption, and DB contents observed through the real CLI in Comments. Distinguish existing tests that manually place recovery records from evidence of actual interruption.

## Comments

### 通常保存の簡素化との境界

- 独自のDB修復・保全・修復候補適用・明示再開は1.0後へ延期する。一方、このticketは検証済みバックアップを復元する操作の退避・中断保護であり、AC08とともに要件を維持する。通常保存へ復元用markerを先行実装せず、この経路の実装時に必要な保護を設計・検証する。Statusと完了チェックは変更しない。

### 1.0の追加簡素化による延期

- 上の「AC08とともに維持」は以前の範囲の記録。現在はバックアップ・復元・退避・中断保護をすべて1.0後へ延期し、ticket 13の前提から外す。通常保存のtransaction・rollbackとSQLite標準rollbackは維持する。将来の復元で保護を省略する承認ではなく、再開前に設計・検証する。Statusと完了チェックは変更しない。
