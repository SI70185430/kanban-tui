# 11: Restore with validation and independent safekeeping

**What to build:** After the TUI exits, restore a validated backup through the product CLI and allow inspecting the pre-restore DB at an independent safekeeping location. Do not reuse the legacy snapshot implementation. Covers the restore part of AC08 in [the spec](../spec.md).

**Blocked by:** 09: Protection against save failures, conflicts, and corruption; 10: Backups through the product CLI.

**Status:** ready-for-agent

**Scope:** Deferred until after 1.0 with user approval. This is not a 1.0 completion criterion or a prerequisite for integration verification, and is not in the current implementation scope.

## Requirements to consider after 1.0

- [ ] Use exclusive access to verify that the TUI is closed, and reject restoration to a board that is in use.
- [ ] Inspect the restore source's format, integrity, and supported schema. Do not change the existing DB when the source is invalid, corrupt, or has an unknown schema.
- [ ] Under exclusive access, preserve the existing DB in an independent location before restoring, and show that location to the user. Do not replace the DB without securing its preservation.
- [ ] When recovering a damaged target within the supported scope, do not lose the original data or related evidence. Do not reinterpret an unknown newer schema as corruption and replace it.
- [ ] Launch the TUI after restoration and verify the backup's tasks, attributes, and ordering. The independently preserved DB must retain the pre-restore state.
- [ ] Use the real product CLI to check a successful restore, an invalid source, an in-use DB, and an unknown schema. Compare the original DB, independently preserved DB, and restore result, and record the results in Comments.

## Comments

- バックアップと一体で延期し、復元だけを先行追加しない。検証・排他・独立退避などの保護を省いた復元を提供する承認ではない。機能は未実装であり、実装再開時に要件を再確認する。Statusと完了チェックは変更しない。
