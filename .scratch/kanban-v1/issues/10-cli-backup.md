# 10: 製品CLIからのバックアップ

**What to build:** 利用者が製品CLIで指定した保存先へ、ボードの整合したバックアップを作成できる。旧snapshot・CLIを再利用候補として評価する。[仕様](../spec.md)のAC08のbackup部分に対応する。

**Blocked by:** 01: 初回起動からタスク作成・再起動まで。

**Status:** ready-for-agent

- [ ] 製品CLIから対象projectと保存先を指定してbackupでき、成功・失敗と出力先を確認できる。
- [ ] SQLite Backup APIによる整合したsnapshotを作成し、live DBの単純ファイルコピーをしない。
- [ ] 既存backup先を黙って上書きせず、無効なproject・読めないDB・出力失敗で元DBを変更しない。
- [ ] backupを独立して検査し、タスク・列・順序と保存済みの属性が一致することを確認する。
- [ ] 実製品CLIを一時projectで実行し、成功・既存保存先の拒否・失敗後の元DB保護を観測してCommentsへ記録する。定期/cloud backupは追加しない。
