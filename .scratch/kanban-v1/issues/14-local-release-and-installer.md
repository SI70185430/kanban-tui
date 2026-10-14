# 14: ローカルrelease候補とinstaller

**What to build:** Linux x86_64/WSL2向けのversion付きbinary・installer・checksum・MIT表記を揃え、公開前にローカルの隔離された導入先で導入経路を検証する。[仕様](../spec.md)のAC09のローカル部分、AC11・AC12に対応する。公開releaseや公開installの成功はこのticketで主張しない。

**Blocked by:** 13: 統合・大規模データ・利用文書。

**Status:** ready-for-agent

- [ ] RustやDBサーバー・sqlite3コマンドを利用者に要求しない対応環境向けbinaryを作成し、version・checksum・MITライセンスと一致する配布候補を揃える。
- [ ] installerは取得内容を利用者が確認してから実行でき、sudoなしで仕様のユーザー導入先へ配置する。
- [ ] checksum不一致では導入・既存binary置換をせず、既存binaryの上書きは明示opt-inを必要とする。
- [ ] checksumは整合性確認であり真正性保証ではないこと、正式対応環境、導入手順と公開前の状態を文書で説明する。
- [ ] ローカルの一時導入先から実binaryを起動し、登録・状態変更・終了・再起動保持を確認する。不正checksum・上書き拒否・opt-inも観測する。
- [ ] ローカル検証と未実施の公開経路を区別し、review・導入結果・未検証事項をCommentsへ記録する。sandbox変更・認証・公開はこのticketへ追加しない。
