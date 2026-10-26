# 10: Backups through the product CLI

**What to build:** Let the user create a consistent board backup at a destination specified through the product CLI. Design and implement this from scratch without reusing the legacy snapshot or CLI. Covers the backup part of AC08 in [the spec](../spec.md).

**Blocked by:** 01: First launch, task creation, and restart.

**Status:** ready-for-agent

**Scope:** Deferred until after 1.0 with user approval. This is not a 1.0 completion criterion or a prerequisite for integration verification, and is not in the current implementation scope.

## Requirements to consider after 1.0

- [ ] Back up a specified project to a specified destination through the product CLI, and report success or failure and the output location.
- [ ] Create a consistent snapshot using the SQLite Backup API, rather than making a simple file copy of the live DB.
- [ ] Do not silently overwrite an existing backup destination. Invalid projects, unreadable DBs, and output failures must not change the source DB.
- [ ] Independently inspect the backup and verify that tasks, columns, ordering, and saved attributes match.
- [ ] Run the real product CLI with a temporary project and observe success, rejection of an existing destination, and source-DB protection after failure. Record the results in Comments. Do not add scheduled or cloud backups.

## Comments

- 正常系を早期に成立させるため、バックアップ・復元・退避・中断保護（ticket 10–12）をまとめて1.0後へ延期した。以下の安全要件を不要としたのではなく、実装再開前に改めて設計・検証する。バックアップ機能は未実装であり、Statusと完了チェックは変更しない。
