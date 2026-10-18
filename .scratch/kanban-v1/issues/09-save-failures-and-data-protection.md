# 09: 保存失敗・競合・破損からの保護

**What to build:** 実TUIの確定操作を原子的に保存し、保存失敗・process中断・二重起動・非対応DBで既存データを保護する。新規実装したstoreを実CLI/TUI経路へ接続する。[仕様](../spec.md)のAC01の保護部分、AC07に対応する。

**Blocked by:** 02: 詳細・編集・確認付き削除、03: 列移動と手動並べ替え。

**Status:** ready-for-agent

- [ ] 一操作を一transactionで保存し、commit成功後だけ確定表示へ反映する。失敗時は部分確定・虚偽の成功表示・ドラフト消去をしない。入力検証はフォーム内、それ以外は共通表示と元の診断詳細に揃える。
- [ ] 別processの本ツールの二重起動を非待機の使用lockで拒否する。外部toolの操作・commit・DB/lock差替えの監視は行わず、使用中の外部編集・削除・置換を対象外と明示する。
- [ ] 読込に失敗したDBを空ボードへ置換せず、非対応の識別子・versionを拒否する。自動移行と既存schemaのDDL変更を行わない。網羅的なschema/整合性事前検査は行わず、保存値は通常読込時に検証する。同一識別子の外部改変は対象外。形式確認前のSQLite標準rollbackによるbyte変更は許可し、旧DBとの互換性・移行は要求しない。
- [ ] 保存失敗時は必要なrollbackを実行し、SQLエラーの元の詳細とメモリ内ドラフトを保持する。結果不明の場合に限らず、BEGIN・操作・COMMITのどの失敗でも当該Storeを停止し、自動再試行・同一Storeでの続行をしない。明示的に開き直して保存結果を確認する。自動ドラフト退避・次回起動時復元や原因別の復旧UIは追加しない。容量不足・permission失敗は実施済みと未検証を区別し、全障害種別の網羅を前提にしない。
- [ ] 保存中の実process停止とhot journalからの通常openを確認し、未commit操作の部分変更を残さず、再保存・再openできる。commit直後の停止では整合したDBを正とし、画面へのexactly-once応答を保証しない。
- [ ] 実CLI/TUI・別process・実SQLiteで拒否と再開を観測し、先行storeの検証と区別してCommentsへ記録する。独自修復・保全・候補適用・明示再開は1.0後へ延期し、標準rollbackと混同しない。

## Comments

### 2026-10-17: 旧DB互換要件の撤去

- 利用者の承認により旧DBとの互換性・移行を要件から外した。判断経緯は[ticket 01](01-first-run-and-persistence.md)を参照する。新側の保存形式は別途承認を得て定義し、非対応DBの変更拒否・破損時のデータ保護は維持する。Statusと完了チェックは変更していない。

### 保存コア簡素化の採用

- 利用者の指示により、外部変更検出と独自DB復旧を1.0から外し、SQLite標準rollbackを通常openで許可する方針へ受入条件を更新した。SQLエラーは元のrusqliteエラーを保持する `Sql` に統一し、使用lock・明示rollback・結果不明時の停止は残す。
- storeの実装・15件のテストと実consumerの証拠は[ticket 01](01-first-run-and-persistence.md)の最新記録を参照する。実CLI/TUIへの接続、実filesystemの容量不足、permission失敗の今回の再検証は未実施であり、Statusと完了チェックは変更しない。

### 1.0の正常系優先・追加簡素化

- 利用者の承認により、失敗後停止を全Store操作へ揃え、網羅的な起動時検査と原因別の復旧導線を1.0から外した。使用lock・制約・transaction・rollback・保存値の通常読込時検証・SQLite標準rollbackは維持する。
- 16件のテストと実Store consumerでの停止・rollback・明示再openの証拠は[ticket 01](01-first-run-and-persistence.md)を参照する。TUI/CLI接続と実filesystemのENOSPC/permission試験を完了扱いにしない。Statusと完了チェックは変更しない。
