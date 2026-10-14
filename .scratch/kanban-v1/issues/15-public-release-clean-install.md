# 15: 公開配布経路とクリーンinstall

**What to build:** 別途許可された公開先・認証を使ってGitHub Releasesでversion指定配布し、クリーンな対応環境から公開手順で導入・利用できることを確認して、利用者の最終製品判断へ渡す。[仕様](../spec.md)のAC09、AC11・AC12に対応する。

**Blocked by:** 14: ローカルrelease候補とinstaller。

**Status:** ready-for-agent

- [ ] 公開操作に進む前に公開先の所有者・認証・操作許可を確定する。ticket分割承認や旧承認を認証・公開の許可へ転用しない。
- [ ] version指定でbinary・installer・checksum・MIT表記を公開GitHub Releasesから取得でき、実際の公開先と利用文書が一致する。
- [ ] クリーンなLinux x86_64/WSL2対応環境で、Rust・DBサーバー・sqlite3コマンド・sudoなしに公開手順で導入できる。installerはcurlで取得後に内容確認して実行できる。
- [ ] 公開配布物でchecksum不一致拒否、既存binaryの上書き拒否と明示opt-inを確認する。checksumを真正性保証と説明しない。
- [ ] 導入した製品で起動・タスク登録・状態変更・終了・再起動保持を実確認する。ローカル候補の検証だけでAC09を完了としない。
- [ ] 文書・全AC対応・実施/未実施の検証を整合させ、実装skillのreview結果と公開経路の証拠をCommentsへ記録する。
- [ ] 利用者へ最終確認を求め、明示的な製品完了判断をCommentsへ記録する。ticket作成承認を最終完成承認と扱わず、旧段階ごとの承認制度を復活させない。
