# 09: 保存失敗・競合・破損からの保護

**What to build:** 実TUIの確定操作を原子的に保存し、保存失敗・process中断・競合・非対応DBで既存データを保護する。旧storeとテストの安全性を実CLI/TUI経路へ接続する。[仕様](../spec.md)のAC01の保護部分、AC07に対応する。

**Blocked by:** 02: 詳細・編集・確認付き削除、03: 列移動と手動並べ替え。

**Status:** ready-for-agent

- [ ] 一操作を一transactionで保存し、commit成功後だけ確定表示へ反映する。失敗時は部分確定・虚偽の成功表示・ドラフト消去をしない。
- [ ] 別processの二重起動・lock競合を拒否し、外部commitやDB差替えの検出後は書込を停止する。自動mergeや競合基準の自動更新をしない。
- [ ] 破損DBを空ボードへ置換せず、未知の新schemaを変更せず拒否する。既存schemaと保存値の互換性を維持する。
- [ ] 実際の容量不足・permission失敗で保存済みデータとドラフトを保護し、失敗理由を利用者へ示す。
- [ ] 保存中の実process停止とhot journalからの再起動を確認し、未commit操作の部分変更を残さない。commit直後の停止では整合したDBを正とし、画面へのexactly-once応答を保証しない。
- [ ] 実CLI/TUI・別process・実SQLiteで拒否と回復を観測し、再利用テストの実行結果と区別してCommentsへ記録する。回復記録の手動配置を実process中断の代用としない。
