# kanban_tui v1再構築

Status: ready-for-agent

## Problem Statement

個人の開発作業をプロジェクトごとにローカル端末で管理したい。旧側には保存コアとCLIの一部があるが、一般利用者向けの実行バイナリ・TUI・配布経路は未完成であり、過去の記録を製品完成の証拠にできない。

## Solution

Rust・ratatui製の日本語Kanban TUIをLinux x86_64（WSL2を含む）向けに提供する。一度に一つのプロジェクトのボードを開き、固定3列のタスクをキーボードで操作し、確定操作をSQLiteへ自動保存する。

保存先は対象プロジェクト直下の`.kanban-tui/board.sqlite3`。通常は作業ディレクトリを対象にし、別の場所は明示的なproject指定で開く。親ディレクトリは自動探索せず、DBは既定でGit管理対象外とする。

旧側の製品契約と重要な判断のうち本仕様で採用したものを引き継ぐが、旧model・コード・テストは再利用しない。開発手順・分割・記録はインストール済みのMatt Pocock skillsを基準とし、旧文書階層は移植しない。新しい判断が必要な場合は選択肢と推奨案を提示し、利用者の承認後に実装する。

## User Stories

1. As a 個人利用者, I want プロジェクトごとの独立したボードを一つずつ開く, so that 別プロジェクトの作業が混ざらない。
2. As a 個人利用者, I want 作業ディレクトリまたは明示指定したプロジェクトを開く, so that 親探索による意図しないボード選択を避けられる。
3. As a 初回利用者, I want DB作成前に保存先を見て作成を確認または取消する, so that 意図せずデータを作らない。
4. As a 個人利用者, I want 存在しないプロジェクトや読めない既存DBで起動を停止する, so that 新規ボードへのすり替えを避けられる。
5. As a 個人利用者, I want 未着手・作業中・完了の固定3列を見る, so that 作業の進捗を把握できる。
6. As a 個人利用者, I want 必須タイトルを持つタスクを作成する, so that 作業を識別できる。
7. As a 個人利用者, I want 任意の複数行説明を入力する, so that 作業の詳細を残せる。
8. As a 個人利用者, I want 高・中・低の優先度を設定し初期値を中にする, so that 重要さを区別できる。
9. As a 個人利用者, I want 優先度変更で手動順序が変わらない, so that 自分の並び順を維持できる。
10. As a 個人利用者, I want カードのタイトル・優先度・チェック済み項目数を見る, so that ボード上で概要を確認できる。
11. As a 個人利用者, I want Enterとoのどちらでも同じタスクの専用画面を開く, so that 説明とチェックリストを確認できる。
12. As a 個人利用者, I want タスクを編集する, so that 内容の変更を保存できる。
13. As a 個人利用者, I want 削除前に確認する, so that 誤削除を避けられる。
14. As a 個人利用者, I want 任意の列へタスクを移動する, so that 状態遷移を強制されない。
15. As a 個人利用者, I want 列内のタスクを手動で並べ替える, so that 取り組む順を管理できる。
16. As a 個人利用者, I want 完了タスクが完了列に残る, so that 自分で削除するまで参照できる。
17. As a 個人利用者, I want 一階層のチェック項目を追加・文言編集・チェック切替・並替・削除する, so that タスク内の確認事項を管理できる。
18. As a 個人利用者, I want チェック状態とタスクの状態が独立する, so that 全チェックでも自動完了せず未チェックでも完了へ移せる。
19. As a 個人利用者, I want タイトルと説明の部分一致で検索する, so that 必要なタスクを見つけられる。
20. As a 個人利用者, I want 検索解除で元の一覧へ戻る, so that 保存内容と手動順序を維持できる。
21. As a 個人利用者, I want 絞込中の並替は禁止し詳細・編集・削除・列移動は使える, so that 検索中でも対象を操作できる。
22. As a 個人利用者, I want 編集後に検索条件に合わなくなったタスクが一覧から外れるだけである, so that 検索による削除を避けられる。
23. As a 個人利用者, I want 矢印キーとhjklで選択しa/e/dで作成・編集・削除する, so that キーボードだけで操作できる。
24. As a 個人利用者, I want mで移動先を選びJ/Kで列内の順序を変える, so that 状態と順序を別々に操作できる。
25. As a 個人利用者, I want /で検索し?で日本語ヘルプを開く, so that 操作を確認できる。
26. As a 個人利用者, I want Escで戻る・取消しボード上のqで終了する, so that 画面ごとの退出を操作できる。
27. As a 個人利用者, I want Tabでフォーム項目を移動しCtrl+sでまとめて保存する, so that 編集途中の値が保存されない。
28. As a 個人利用者, I want 未保存変更の取消時に破棄確認する, so that 入力を誤って失わない。
29. As a 日本語利用者, I want TUI内で日本語の入力・貼付け・改行・編集・表示を行う, so that 外部editorを必要としない。
30. As a 日本語利用者, I want 入力中のhjkl等を文字として扱い説明欄のEnterを改行に使う, so that 入力が操作として誤解されない。
31. As a 個人利用者, I want 日本語UIとhelpを使う, so that 操作や状態を理解できる。
32. As a 個人利用者, I want 80列×24行で利用できる, so that 標準的な端末で作業できる。
33. As a 個人利用者, I want 色以外の文字・記号でも状態を判別する, so that 色に依存せず利用できる。
34. As a 個人利用者, I want 小さすぎる端末では操作を止めドラフトを保持しサイズ回復後に再開する, so that resizeで入力を失わない。
35. As a 個人利用者, I want 終了・エラー時に端末状態が復元される, so that 終了後のshellを正常に使える。
36. As a 個人利用者, I want 確定操作と手動順序が再起動後も保持される, so that 保存を別途操作しなくてよい。
37. As a 個人利用者, I want 一操作の変更が一transactionで保存され失敗時に部分変更・成功表示・ドラフト消去をしない, so that 保存失敗を認識して既存データを守れる。
38. As a 個人利用者, I want 本ツールの二重起動を拒否する, so that 同じボードを複数の画面から操作しない。
39. As a 個人利用者, I want 読込に失敗したDBを空のボードに置換せず非対応の識別子・versionを拒否する, so that データを保持して対応版や将来の復旧手段を選べる。
40. As a 個人利用者, I want 保存中断後も整合したDBを再度開ける, so that 半端な操作が残らない。
41. **1.0後へ延期:** As a 個人利用者, I want 指定先へバックアップする, so that 自分でデータを保管できる。
42. **1.0後へ延期:** As a 個人利用者, I want TUIを閉じて形式・整合性検証済みのバックアップを復元する, so that 無効な復元元で既存DBを変更しない。
43. **1.0後へ延期:** As a 個人利用者, I want 復元前の現在DBを独立した場所へ退避し退避先を確認する, so that 復元前の状態を失わない。
44. **1.0後へ延期:** As a 個人利用者, I want 復元の失敗・中断でもデータと回復手段が保護される, so that 再開や調査ができる。
45. As a 導入利用者, I want Linux x86_64/WSL2でRust・DBサーバー・sqlite3コマンドなしに使う, so that 開発環境を構築しなくてよい。
46. As a 導入利用者, I want 公開GitHub Releasesからバージョン指定でbinaryとinstallerを取得する, so that 特定版を導入できる。
47. As a 導入利用者, I want curlで取得したinstallerを内容確認後に実行しsudoなしで~/.local/binへ導入する, so that 意図した範囲に配置できる。
48. As a 導入利用者, I want checksum不一致では導入せず既存binaryの置換は明示指定を必要とする, so that 破損と意図しない上書きを避けられる。
49. As a 導入利用者, I want checksumは整合性確認であって真正性保証ではないと理解する, so that 配布元への信頼を誤解しない。
50. As a 個人利用者, I want 1000タスク・各最大100チェック項目で応答を確認する, so that 実用性を実測で判断できる。
51. As a 個人利用者, I want 検証fixtureの件数を保存上限にしない, so that 未合意の件数制限を課されない。
52. As a 導入利用者, I want MITライセンスと実装に一致した説明・検証記録を参照する, so that 利用条件と実際の能力を確認できる。

## Implementation Decisions

- Rust・ratatuiを使い、正式対応はLinux x86_64とWSL2に限定する。TUI依存は利用者承認済みの `ratatui = { version = "=0.30.2", default-features = false, features = ["crossterm"] }` と `crossterm = "=0.29.0"`（既定feature）を使う。新たな依存は実装前にversion・featureを提示して承認を得る。旧checkoutのmanifest・lockをコピーしない。
- タイトル編集は `ratatui-textarea = "=0.9.2"`（既定のcrossterm feature）、CLIは `clap = "=4.6.7"`（既定feature、deriveなし）、エラー型の定型処理は `thiserror = "=2.0.21"`（既定feature）を採用する。ORM・UI framework・OSクリップボード連携は追加しない。`thiserror` はError/source/Fromの実装だけを生成し、日本語の共通接頭辞を入れ子でも一度だけ付ける手書きDisplayと既存の停止方針は維持する。
- 状態・優先度・チェックリスト・手動順序の不変条件はmodel、SQLite接続・schema・排他・transaction・snapshotは小さなstoreに閉じ込める。SQLをUIへ漏らさず、ORM・汎用Repository層・根拠のないworkerやcacheを追加しない。
- タイトルはCR/LFを含まない単一行、Rustの `char`（Unicodeスカラー値）で39個までを共通ルールとし、空文字・Unicode空白だけの値を拒否する。空白や結合文字もそれぞれ数え、byte数・書記素数・表示幅では数えない。有効な入力の前後の空白は除去せず保持する。既存DBに40個以上のタイトルがあれば通常loadでエラーとし、自動切詰め・移行はしない。説明は空欄・複数行を許可する。チェック項目の文言は複数行を許可し、空文字・Unicode空白だけの項目はフォームの確定時にエラーとする。エラーでは文言・チェック状態を含む入力全体を保持し、項目を黙って除外しない。チェックリスト自体が空であることは許可する。
- 1.0のCLIはproject選択とTUI起動、appは選択・検索・ドラフト・確認の状態遷移、UI/terminalは描画・イベント・サイズ・入力・端末復元を担当する。backup/restoreのCLI振分けは1.0後とし、実装済みの境界と未実装の境界を区別する。
- CLIはclap標準の `--project <path>` / `--project=<path>`（省略時はcwd）と `-h` / `--help` を使う。単一値の重複指定を拒否し、help・引数エラーの優先順位もclap標準に従う。helpは終了0、引数エラーは英語・stderr・終了2、アプリの実行時エラーは従来どおり日本語・終了1とする。アプリの説明文は日本語、PathBufは非UTF-8のpathも保持する。projectの親は探索せず既存directoryに限り、正規化した `.kanban-tui/board.sqlite3` の保存先を表示する。DB不在の場合だけ通常端末の行入力で確認し、`y` / `Y` だけ作成へ進み、それ以外とEOFは取消とする。stdinまたはstdoutが非端末の場合は初回作成を拒否する。既存DBのopen/load失敗から新規作成へ切り替えない。
- Git除外はCLIの初回作成時のみ `.kanban-tui/.gitignore` に `*` を新規作成する。既存ファイルは上書きせず除外の確認を促す。利用者は既存ボードへの自動補完を採用しなかったため、通常openでは除外ファイルが無くても作成・変更しない。project rootのignoreとGit indexは変更せず、既にtrackedなDBは自動で追跡解除されないと案内する。初回作成失敗後に残ったDB・directory等を自動削除しない。
- 現在の通常起動はStoreでloadした後にTUIへ接続し、件数だけの表示終了は廃止した。既存DBを含めstdin・stdoutの両方が通常端末の場合のみTUIを開始し、helpは非対話でも利用できる。3列・保存済みタスクのタイトル/優先度/チェック完了数、矢印/hjklでの選択とスクロール、日本語help、フォーム外のq/Ctrl-C終了を実装した。操作対象は二重枠、その列だけ選択タスクを `>` と反転で区別する。非操作列は通常表示とし、列ごとの選択位置・スクロール位置は保持する。選択記号の余白は全列で確保して列切替時の文字位置を揃え、長いタイトルは列幅で切り詰める。80列×24行未満では盤面選択/help切替とフォームの編集・保存を止め、広げると状態を保って再開する。フォームの移動・選択・コピー・Escと、フォーム外のq/Ctrl-C終了は使える。表示中はStoreの使用lockを保持する。
- タイトルのみの作成を接続した。`n` で選択列の作成フォームを開き、単一行の横スクロール、左右/Home/End移動、Shift併用の選択、Ctrl-A全選択、Backspace/Delete、Ctrl-Z/YのUndo/Redo、Enter保存、Esc取消に対応する。入力中のq/hjkl/?は文字とする。Ctrl-C/X/Vはアプリ内のコピー/切取/貼付でOSクリップボードとは連携しない。コピーは選択を保持し、選択なしでは何もしない。内部クリップボードはフォームを閉じても起動中は保持し、Undo履歴はフォーム単位で破棄する。フォーム中のCtrl-Cは終了せず、それ以外ではhelp表示中も終了する。新規タスクは列末尾、優先度「中」、説明空欄、チェック項目なし。commitと再読込の成功後に新規タスクを選択表示する。保存/再読込失敗では同じ入力・カーソル・履歴と詳細を保持し、その起動中のDB操作と編集/保存/Undo/Redoを停止する。移動・選択・コピーは可能で、Escで終了する。終了でドラフトと内部クリップボードが失われる旨を表示する。80列×24行未満も編集・保存を停止するが、移動・選択・コピー・Escは使える。説明・優先度・チェック項目の入力と既存タスクの編集・削除・検索は後続単位。
- タイトル入力中は39個を超える `char` も保持し、キー入力ごとの文字数検査・上限拒否は行わない。Enterで共通検証を行い、40個以上なら「タイトルは39文字まで」を表示して保存せず、入力・カーソル・履歴を保持する。空・空白だけのタイトルも同様に保存を拒否する。検証エラーではDB操作を停止せず、編集で警告を解除して次のEnterで再検証する。CR/LFを含むbracketed pasteイベントは全文を拒否し、入力・選択・履歴を変更しない。イベントとして区別できない端末の貼り付けは保証対象外とし、タイミングによる推測はしない。編集単位はライブラリのUnicodeスカラー値であり書記素単位ではなく、選択範囲の置換を戻すには削除と挿入の2回のUndoが必要となる。端末の字幅や結合文字・絵文字の表示差は保証しない。
- TUIの通常終了・初期化/描画/イベントエラー時に端末復元を試み、Ratatuiのpanic hookも利用する。空ボードの表示・選択・help・resize・終了・stty復元に続き、タイトル作成・空入力エラー・日本語入力・取消・終了/再起動後の保持も利用者の実端末ですべて成功したとの報告を受けた。各列の同時強調への指摘を受け、操作対象列だけの強調に修正し、24件の恒久テストと一時buffer smokeで検証した。この強調修正後の実端末表示、タスク入りボードの実スクロール、エラー/panic時の端末復元は未検証。利用者の実端末報告とagentのbuffer検証を区別し、既知のsandbox内PTY割当て拒否の再試行・daemon迂回・権限変更はしない。ticket全体のStatusは今回変更しない。詳細と検証限界はticket 01の最新記録を参照する。
- SQLiteはアプリ内に組み込む。Git可読なデータ差分よりtransaction整合性を優先する。
- タスクとチェックリストのフォーム編集を一つの保存単位とし、DB commit成功後に確定表示へ反映する。失敗時は成功表示・ドラフト消去・部分的な確定表示をしない。
- 本ツールの二重起動は非待機のボード使用lockで拒否する。他のtoolによるDB操作は対象外とし、外部commit・DB/lock/directoryの差替えを監視しない。使用中にDB・journal・保存directory・lockファイルを外部から編集・削除・置換した場合の整合性は保証しない。専用lockは非協調的な外部toolを排除するものではない。
- 旧DBの保存値・schemaとの互換性および旧DBからの移行は要件に含めない。新側の保存形式は独立して定義し、新しい判断に依存する実装の前に選択肢と推奨案を利用者へ提示して承認を得る。非対応のapplication_id/user_versionを拒否し、自動移行・既存schemaのDDL変更・破損DBの空ボードへの置換は行わない。同じ識別子・versionを残した外部schema変更の検出は保証しない。
- 既存DBはCREATEなしの単一読書き接続で開く。SQLite標準のhot journal rollbackを許可し、open時は識別子・version等を確認する。保存値・列内順序・チェック項目は通常load時に検証し、全データの事前読込を重ねない。DDL全文照合・未知オブジェクト列挙・sqlite_sequence事前点検・起動時integrity_check/foreign_key_checkは省く。標準復旧は形式判定より前にもDBとjournalを変更し得るため、全入力のbyte不変は保証しない。標準復旧・open・loadの失敗を空DBへの置換・journalの独自削除・自動修復で回避しない。
- 独自のDB復旧（原資料の保全、コピー側での修復・候補検証、適用、中断記録と明示再開）は1.0後へ延期する。以前の一段階適用・明示再開案はticket 01の履歴として保持し、将来実装前に再設計・検証する。1.0の通常保存に先行する `recovery.pending` guardは設けない。
- 通常保存のtransactionとrollback、SQLite標準の異常終了後rollbackは延期しない。バックアップ・検証済みバックアップの復元とその退避・中断保護（US41–44、AC08、ticket 10–12）はまとめて1.0後へ延期し、1.0の完了条件や統合確認の前提にしない。未実装機能のguardを通常保存へ先行追加しない。
- 新storeは旧storeを取り込まず新規実装する。タスクIDはボード内で `INTEGER PRIMARY KEY AUTOINCREMENT` により採番し、削除済みの確定IDを再利用しない。チェック項目には永続IDを設けず、タスクIDと一覧内の位置で保存し、フォーム確定時に当該一覧を同じtransaction内で置換する。列は `todo`・`in_progress`・`done`、優先度は `high`・`medium`・`low` の固定文字列を保存し、日本語表示とRust enumの宣言順には依存させない。未知の保存値は拒否する。列内の手動順序は優先度と独立した整数で保持する。
- 初期schemaは `tasks`（ID・タイトル・説明・所属列・優先度・列内位置）と `checklist_items`（タスクID・項目位置・文言・チェック状態）の2つの業務tableを `STRICT` で定義する。位置は所属列／タスクごとに0始まりの連続整数とし、DB制約で非負・重複不可、storeで連続性を検証する。必須値・固定文字列・チェック状態0/1を制約し、外部キーの `ON DELETE CASCADE` でタスク削除に項目削除を連動させる。Unicode空白などのmodel検証は保存時・読込時に適用し、SQLのtrimや読込時の自動補正で代用しない。具体DDLはticket 01の「初期schema・SQLite設定・依存と次の実装単位の承認」を正とする。
- 新規DBの識別子は `application_id=0x4B425455`（KBTU）、`user_version=1` とする。open時の識別子・version確認と通常読込時の保存値検証は、完全なschema・破損検査ではない。未知DBへ識別子やschemaを追記して対応形式に変換しない。
- SQLite設定は `journal_mode=DELETE`・`synchronous=EXTRA`・外部キー有効・busy待機0とし、設定の実効値を確認する。書込みは `BEGIN IMMEDIATE` を用い、操作・commit失敗時は必要なrollbackを明示実行する。SQL由来の失敗は元の `rusqlite::Error` を保持する `Sql` に統一し、BUSYや復旧関連の専用分類を作らない。使用lockの `Locked` と結果不明の `Uncertain` 等は診断用に残すが、BEGIN・操作・COMMITのどこで失敗しても当該Storeを停止し、同一Storeでの読込・保存・再試行を拒否する。呼出側は入力を保持し、保存結果を確認して明示的に開き直す。入力検証はフォーム内、それ以外は共通表示と元の詳細に揃え、原因別の復旧導線を設けない。ドラフトはメモリ内だけで保持し、自動退避ファイルや次回起動時の復元は追加しない。
- 通常保存コアは新規作成・既存DBの標準rollbackと識別子確認・読込・作成・編集・削除・列移動・並替・チェックリスト一括保存・二重起動防止を実装した。外部変更監視、読取専用事前検査とsnapshot引継ぎ、sidecar一律拒否、復旧marker検査、網羅的な起動時DB検査は削除した。schema/version変更や移行は不要。依存は `rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }` のまま。TUIはタイトルのみの作成まで接続済みで、その他の更新操作は後続単位。バックアップ・復元は1.0後であり、ticket全体は未完了。検証と限界はticket 01の最新記録を参照する。
- 1.0後のバックアップ・復元ではlive DBの単純コピーを実装の代用にせず、SQLite Backup API、復元元検査、排他、独立退避、失敗・中断時の保護を改めて設計・検証する。延期した機能を利用者に提供済みと説明しない。
- commit直後にprocessが停止し画面へ応答できない場合、再起動後の整合したDBを正とする。未commit操作の部分保存を防ぐが、画面へのexactly-once応答や破損storage自体の完全回復は保証しない。
- GitHub公開配布、MIT、名称候補kanban_tuiを維持する。所有者・認証・公開操作は公開準備で確定し、ローカル候補の検証を公開install成功と読み替えない。

## Testing Decisions

- 承認済みの主境界は、実CLI/TUIから一時projectの実SQLiteへ到達し、終了・再起動後の状態まで確認する境界。内部呼出回数や実装形ではなく利用者の行動・不変条件・失敗時のデータ保護を検証する。
- 新規実装したstoreを実SQLiteで検証する。フォーム一括保存の失敗時rollback、ID非再利用、手動順序・チェック状態、使用lock、非対応識別子/versionの拒否、通常読込時の不正値拒否、既存DBの非上書きを確認する。BEGIN・操作・COMMIT失敗後の停止と明示的な再openを確認する。網羅的なschema検査や外部操作の検出は検証要件にしない。別reader/writerによるBUSYは失敗のfault injectionとしてのみ使用し、外部tool利用の保証とはしない。
- 日本語入力・貼付け・改行・help・キーの文字入力との分離・80×24・非色表示・resizeドラフト保持・端末復元は、実TUI/PTYで観測する。保存文字列のテストだけで入力UIの保証としない。
- 保存の実process中断からhot journalを残し、Storeの通常open/loadで確定済み内容へ戻り、再保存・再openできることを確認する。容量不足/permission失敗や別processの排他について実施済みと未実施を区別する。全障害種別の網羅や原因別の復旧UIを1.0の前提にしない。
- backup/restoreと退避・中断保護の実CLI検証はticket 10–12とともに1.0後へ延期する。
- 1000タスク・各最大100項目で起動・検索・移動・編集・保存の所要時間を記録する。欠落とcrashを確認し、実用的な応答性は利用者が実測結果から判断する。未合意の閾値や保存上限は作らない。
- 公開installはクリーンな対応環境でRust/sqlite3/sudo不要、checksum拒否、上書きopt-in、起動・登録・状態変更・終了・再起動を確認する。実公開経路が未実施ならAC09は未完了。

## Out of Scope

- チーム同時編集、担当者、cloud同期、複数board横断一覧、アプリ内board切替。
- 列の追加・改名、保留列、WIP上限、強制状態遷移。
- 期限、tag、添付、タスク間依存、archive、一括操作、Undo/Redo、独立import/export。
- mouse、macOS・ARM64・Windows nativeの動作保証。
- 製品内のomp/nono連携、開発計画Markdownの読み書き、外部toolによるDB操作とその検出・自動merge。
- 定期/cloud backup、操作ごとの履歴保存、アプリ内updater、DB逆変換、絵文字・複雑な結合文字の全端末幅一致保証。
- regex検索、優先度専用filter、外部editor、key customization。
- 独自DB修復・原資料保全・修復候補の適用と明示再開、バックアップ・復元とその退避・中断保護、自動ドラフト退避・次回起動時復元（1.0後）。通常保存のtransaction・rollbackとSQLite標準rollbackは延期しない。

## Further Notes

### 受入条件と旧条件の対応

AC番号は移行元との対応識別子であり、新しい作業状態や承認制度ではない。AC01〜AC10は下表の現行範囲を正とし、AC07は外部変更検出と網羅的な起動検査を外し、SQLite標準復旧・失敗後停止へ絞った。AC08は1.0後へ延期した。AC11〜AC12の運用条件もskills中心方針への変更を明示する。以下は要求であり、達成済みの記録ではない。

| ID | 新側の受入条件 | 旧条件との関係 |
| --- | --- | --- |
| AC01 | 初回保存先を表示して作成/取消できる。取消ではboardを作らない。既存boardを開き、存在しないproject・読めないDBを新規boardにしない。 | 維持 |
| AC02 | 作成・詳細・編集・確認付き削除・任意の列移動・列内並替ができ、取消は保存されない。Enter/oは同じ詳細を開く。 | 維持 |
| AC03 | 優先度変更で順序を維持。チェック追加・編集・切替・並替・削除ができ、タスクの状態と独立する。 | 維持 |
| AC04 | タイトル/説明の部分一致検索と解除。保存内容/順序を変えず、絞込中の並替は禁止、編集/削除/列移動は可能。 | 維持 |
| AC05 | 日本語入力・貼付け・改行・編集・表示、全キー、helpが機能し、入力文字を操作にしない。 | 維持 |
| AC06 | 80×24で使え色なしで判別可能。縮小中は操作を止め入力を保持し回復後再開する。 | 維持 |
| AC07 | 操作/順序を再起動後保持。失敗/中断で部分変更や虚偽の成功表示を残さず入力を保持し、Store失敗後は操作を停止。二重起動と非対応識別子/versionを拒否し、DBを空に置換しない。SQLite標準rollbackで異常終了後に再開する。 | 変更：入力検証以外は共通表示と診断詳細。外部操作・網羅的な起動検査・独自修復は1.0対象外。標準復旧のbyte変更は許可 |
| AC08 | **1.0後へ延期。** 指定先backupとTUI終了後restore、形式/整合性検査、独立退避、失敗・中断保護を将来実装する。 | 変更：1.0の完了条件から除外。ticket 10–12も延期 |
| AC09 | クリーンな対応環境へ公開手順でRust/sqlite3/sudoなしにinstall。checksum不一致拒否・上書きopt-inと導入後の起動/登録/状態変更/再起動保持を実確認。 | 維持。公開操作は別途許可が必要 |
| AC10 | 1000×最大100項目で起動/検索/移動/編集/保存を計測し欠落/crashを確認。利用者が応答性を判断。 | 維持 |
| AC11 | 開発手順・記録をインストール済みskillsと設定trackerへ委ね、実施した検証と未検証を区別する。環境隔離を主張する場合は実tool/broker経路の許可/拒否を観測する。 | 変更：nono/omp・graphifyの一律必須化と固定図面成果物は引き継がない。必要な図・探索は関連skillで選択する |
| AC12 | 文書・検証記録が実装に整合し、実装skillのreviewを行う。製品の最終完了は利用者が明示的に確認する。 | 変更：tuicr指定と旧段階ごとの着手/結果承認制度を外す。人の最終製品判断は維持 |

### 運用の置換

- specは製品意図、ticket本文・受入条件・Commentsは作業と検証の記録を担う。旧plan/results/approvals階層、独自Work state、固定Authorization欄、各ticketの承認ゲートは作らない。
- to-specのテスト境界確認、to-ticketsの粒度/依存確認など、skill標準の確認は維持する。通常の実装ticketへwayfinder専用の状態を混ぜない。
- spec移行時の作業範囲は設定・用語/判断・specの文書作成とticket分割案の提示だった。具体的な分割案はto-tickets標準の確認後にpublishした。当時の範囲を後続作業への許可とせず、以降の採用方針と実施・承認は対象ticketのCommentsを参照する。
- ready-for-agentはskill標準の仕様準備状態であり、この文書作成から製品実装や環境権限変更への許可を推定しない。将来の委任範囲内では旧のticketごとの承認制度を復活させない。
- implementはcommitを含む。Git操作やinstall等は実装を委任する段階の範囲に従う。旧承認は新しい操作許可に転用しない。

### 歴史的記録：公開用と内部開発記録用のGit分離（2026-10-14採用後、下記の単一Git方針で置換）

以下の分離方針は未構築のまま superseded。承認履歴として保持し、現在の配置・公開・操作の指示には使わない。

- 公開用の製品リポジトリと、ローカル専用の内部開発記録リポジトリを分ける。内部記録を公開側のcommit履歴に含めない。公開GitHubへのpush・認証・release操作は別途扱う。
- 公開側は製品コード、Cargo構成・lock、ライセンス、利用文書、公開用build/release scriptを対象とする。内部側はspec・ticket・会話/承認/検証の記録、sandbox環境文書、agent運用設定、個人環境向けlauncherを対象とする。現状のdocs・scripts・GLOSSARY等はディレクトリ単位で一括公開せず、内容と用途で分類する。
- 内部側にはGitHub remoteを設定しない。ローカルGit管理をバックアップの代用とせず、内部記録のバックアップ先は別に扱う。
- 二つのrepoの具体配置、ファイルの割当、trackerの到達方法、参照path、sandbox境界、公開側からの除外方法を最初のcommit前に具体化する。移行までは既存の `.scratch/` と文書のpathを正本として維持する。今回は移動・Git初期化・commit・remote設定を行っていない。
- .gitignoreは未追跡ファイルの除外に使うもので、既存commitの非公開化には使えない。内部記録を含めたbaseline commitを公開側へ作る以前の案は、この分離方針へ置き換える。

#### 歴史的提案：具体配置（未適用、下記のroot維持方針で置換）

- 現rootをローカル専用の内部repo、`product/` を独立した公開用repoとする。二つの `.git` を分け、submoduleや共有Git metadataは使わない。rootを公開repoとして内部文書を移す案より、既存の正本・参照・launcherを維持できる。
- 内部側に既存の `.scratch/`、`docs/agents/`、`docs/adr/`、`GLOSSARY.md`、`AGENTS.md`、`scripts/omp-nono` を残す。現在ある文書は内部側で管理し、将来必要な利用文書・製品判断の説明は公開側用として内容を選定する。内部文書へのlinkや個人の絶対pathを公開側へ持ち込まない。
- 公開側の最初のRust構成は `product/Cargo.toml`、`product/Cargo.lock`、`product/src/main.rs`、`product/.gitignore`。旧A案のroot直下から配置を変更するだけで、workspaceや追加crateは導入しない。LICENSE・利用文書・公開用scriptは必要な区切りで公開側へ追加する。
- 内部rootのignore候補は `/product/`、`/.nono-tmp/`、`/.build-state/`、`/.kanban-tui/`。公開側のignore候補は `/target/`、`/.kanban-tui/`。project専用Cargo状態はrootの `.build-state/cargo/`、通常build出力は `product/target/` を候補とする。任意のbackupを隠すSQLite全般の除外は追加しない。
- ompは従来どおりrootで `./scripts/omp-nono` から起動し、ticket等の相対pathを維持する。build・公開側Git・tuicrは `product/` をcwdに指定し、root側Gitとは操作ごとに対象repoを明示して区別する。製品の実行cwdはbuild cwdと分け、初回起動等の動作確認は `.nono-tmp/` 内の専用利用者project fixtureからbuild済みbinaryを起動する。これにより、作業ディレクトリを既定の保存先とする製品仕様を変えず、開発repo内への意図しないDB作成を避ける。
- `product/` と `.build-state/` は既存の新project RW境界内に置くため、新たな兄弟ディレクトリへのRW拡大は不要と見込む。profileの実設定はこのchildから読めず、変更後の実境界・Git除外は適用段階で検証する。二つのrepoは公開履歴を分離する仕組みであり、同じsandbox内の製品processから内部記録を隠す仕組みではない。
- この配置は提案であり未作成。製品cwdがroot前提の過去提案は適用時に更新し、利用者が選ぶprojectのDB作成・Git除外という製品仕様は変更しない。

### 現行：root維持・単一Gitの公開方針（2026-10-14採用）

- 元のrepository rootと既存layoutを維持し、製品と選別した公開可能な開発情報を一つの公開履歴Gitリポジトリで管理する。AI中心の開発portfolioとして、人とAIの判断・review・検証をcurateして示す。内部Git、`product/` の別Git、並行layoutは作らない。上記の分離・配置・下記の旧初期化案を置き換える。
- 公開候補は製品source、Cargo構成・lock、利用文書、`.scratch/` のspec・ticket、`GLOSSARY.md`、ADRs、`AGENTS.md` とagent文書、選別した人/AIの判断・review・検証記録。候補は公開承認済みfileではない。公開履歴へ入れる前に内容分類・sanitization・参照確認を行い、秘密・個人情報・非公開参照を除去または公開用に整理して人がreviewする。既存Commentsも無条件で公開しない。
- 初回公開準備に限り、利用者が明示承認した範囲の既存Comments内の個人path・非公開linkは、歴史的な判断・承認・日付・成功/失敗/未検証の意味を変えずにsanitizationできる。原文のcopy/backup保存は行わず、その保存を前提条件にしない。この同意は公開承認、継続的な履歴改変、Git操作・環境変更への許可ではない。
- 明示的な非公開例外は、現形の `scripts/omp-nono` と `.scratch/kanban-v1/nono-environment.md` の原本。利用者はこの二つの一般化・公開案を採らなかった。原本は現pathで非公開のまま維持する。
- credentials、個人tool状態、生の会話・session・handoff、一時領域・cache・build出力・runtime DBを公開対象から除外する。root ignoreの候補は `/scripts/omp-nono`、`/.scratch/kanban-v1/nono-environment.md`、`/.nono-tmp/`、`/.build-state/`、`/target/`、`/.kanban-tui/`。他の非公開fileは内容分類で特定する。`.scratch/` 全体やSQLite全般をblanket除外せず、publishableなspec・ticketや任意backupを一括で隠さない。
- ignoreは未追跡fileの除外であり、公開履歴の秘密を消す手段ではない。選定fileと履歴を公開前にreviewする。非公開原本はこの一つのGitではversioning・backupされない。別のbackup/versioning方法は未解決であり、代わりの内部Gitは作らない。
- 上記の非公開launcher・環境文書原本のbackup/versioning未解決事項は、Comments sanitizationの原文保存とは別の問題であり、sanitizationの前提条件ではない。原文archiveや内部Gitを作らない。
- build cwdの候補はrepository root、出力はrootの `target/`、Cargo専用状態は `.build-state/cargo/`。実行対象はbuild cwdと分け、一時領域の専用利用者projectからbinaryを起動する案を維持する。Rust関連read-only拡大は採用済みだが未適用で、権限・launcher・製品仕様をこの方針更新で変更しない。
- 方針採用時は文書更新のみで、Git初期化・stage・commit・branch作成・remote・pushは行っていなかった。方針の採用だけをこれらの操作、profile変更、Rust実装・build・install・依存取得への許可とは扱わない。後続作業の実施結果はticket 01のCommentsに記録する。


### 作業単位のブランチと確認（2026-10-14採用）

- mainは確認済みの基準点とし、変更は作業・レビュー単位の短命な別ブランチで行う。単一repoで製品と公開候補文書を扱い、公開対象は上記の現行方針で選別する。
- ticket 01は独立ticket化せず、合意した確認区切りごとに対象差分・実動作の結果・未検証事項・次の範囲を提示して停止する。利用者の確認前に次の区切りの実作業へ進まない。
- 各区切りは対象差分をtuicrでレビューし、利用者の確認と当該Git操作の許可を得てからcommit・mainへの統合を行う。次のブランチは確認済みの基準点から作り、依存ブランチを積み上げない。文書baselineとRust初期構成は別のreview単位とし、大量の既存文書とコードを一つのtuicr batchにまとめない。
- branch・commit名とtuicrの比較基準は各作業の着手前に具体化する。branch分離を非公開の保証として扱わず、初回baselineも公開分類・sanitization・root ignore案のreview後に選定する。
- commit messageはConventional Commits 1.0.0を基準にし、`type`と任意の`scope`に続くdescriptionは日本語とする。文書baselineは `docs: 公開用の開発文書と除外設定を整備する` とする。以後も変更内容に対応するtypeを選び、日本語descriptionで記録する。

#### 歴史的提案：初期化と最初のレビュー（未適用、下記の現行review案で置換）

以下の二つのGitを初期化する案は superseded。実行手順や操作許可ではない。

1. 配置・ignore・Rust環境差分を確認する。外部profileを正規の管理経路で適用・検証し、launcherから新sessionを起動する。この段階では製品コードを入れず、Rustの実versionと既存toolchainの利用可否を確認する。
2. 内部rootは `work/repo-layout` を初期branchとしてGit初期化し、内部文書・launcher・内部ignoreを明示的に選ぶ。初回は既存記録を含むbaselineと今回の新しい差分を区別して提示し、公開repoのgitlink・製品fileがindexに入らないことを確認する。利用者の確認後に `chore: establish internal development repository` としてcommitし、その確認済みcommitからmainを作る。
3. 公開側はBで `ticket-01/bootstrap` を初期branchとしてGit初期化する。レビュー範囲は前述のRust初期構成4fileだけ。初回はHEADがないため、明示的にstageした対象の `git diff --cached --binary --no-ext-diff` をpatchとして一時領域へ保存し、tuicrの `--no-update-check --file <patch>` で確認する案とする。Cargo.lockの旧との差分も示す。実build・起動と利用者の確認後に `build: bootstrap Rust application` としてcommitし、そのcommitからmainを作る。
4. 以後はmainから `ticket-01/model`、`ticket-01/store` 等の合意した区切りに対応するbranchを作る。既存commitとの差分はmainを比較基準にし、内部記録は内部repoの対応する作業branchに記録する。remote・pushはこの初期化に含めない。

Git初期化・stage・commit・main作成・tuicr実レビューはいずれも未実施。初回patch方式は実際のGitとtuicrで適用時に検証する。Git identityが不足した場合は共有設定を変更せず、repo-local設定の値を確認してから扱う。

#### 現行の最初のreview flow（提案、確認待ち）

1. Aで公開候補の分類・sanitization・relative link確認とroot ignoreの具体案を提示し、Cargo構成・旧lock再利用方針とRust環境の成立条件を確認する。Rust read-only拡大は未適用。正規の管理経路による必要先確認・適用・新sessionでのversion/境界確認は別途権限が必要で、この文書更新では実行しない。Aの人の確認とRust環境確認をBの前提とする。
2. 公開用の文書baselineは選別・整理した既存23文書とroot `.gitignore` の24fileを一括stage・一つのbaseline commitとする。文書登録のための分割reviewは行わず、private原本や生の履歴は含めない。root ignoreはBまで遅らせず、文書baselineのcommit前に作成し、実Gitで除外対象・除外しない対象とindexの選定fileを検証する。文書baselineとBのRust reviewは混ぜず、実装コードは引き続き小さい確認区切りでreviewする。人の確認後にcommit・main作成へ進む。
3. Bの提案対象はrootの `Cargo.toml`、`Cargo.lock`、`src/main.rs` の3fileのみで、いずれも未作成。root `.gitignore` は文書baselineで先に作成・検証し、Bでは再導入しない。model/store/CLI/TUIを同時に取り込まない。build・起動・旧lockとの対応は許可を得たBの実作業で確認する。
4. 文書baselineのunborn HEADでは、明示stageしたfileを `tuicr --no-update-check --all-files` で全文reviewする。23文書での実表示は確認済みで、root ignore追加後の対象は24file。これはstage差分表示ではなくtracked fileの本文表示であり、review時はindexと作業fileの一致を確認する。`--file <patch>` はpatch自体のannotationとなり差分を解析しないため採らない。`--working-tree` はunborn HEADでも起動するが、ignore未作成時は未追跡の非公開fileも表示したため文書baselineでは `--all-files` を使う。commit・main作成は人の確認後。以後の実装差分のreview方式は各区切りで確認する。
5. 以後は確認済みmainから `ticket-01/bootstrap`、`ticket-01/model`、`ticket-01/store` 等の合意した単位で作業する。ticket 01の小さい人の確認区切りを維持し、確認前に次へ進まない。方針採用時の文書更新を、後続のinit・commit・pushを含むGit操作の許可とは扱わない。


### 実装状況・再利用候補・未検証

新側にはまだ製品コードとGit metadataがない。旧側はmodel・store・snapshot・CLI入口のlibraryで、一般利用者向けbinaryとTUIは未実装。manifestの1.0.0を公開済み製品の証拠にしない。

出典注記：以下の旧側の出典はローカルの非公開参照資料で、このrepositoryには含まれない。記載するpathは旧project内の相対名であり、公開先へのlinkではない。過去の承認・テスト結果はこのrepositoryの操作を許可せず、検証結果にもならない。

| 再利用候補 | 評価 |
| --- | --- |
| 旧model（旧projectの `src/model.rs`） | 再利用せず、新側の仕様に基づいて新規実装する。旧DB保存値との互換性は要求しない。 |
| 旧store（旧projectの `src/store/mod.rs`） | transaction・schema・順序・排他・外部変更保護を再利用優先。実TUIへの成功/失敗接続は未完成。 |
| 旧snapshot（旧projectの `src/store/snapshot.rs`） | backup・復元・独立退避・回復記録を再利用候補。実中断/容量/permissionの証拠が不足。 |
| 旧CLI（旧projectの `src/cli.rs`） | project引数・初回確認・backup/restore入口を部分再利用。TUIを起動する完成経路はない。 |
| 旧manifest・lock（旧projectの `Cargo.toml`・`Cargo.lock`） | 既存依存構成を候補にし、installや更新をこの移行文書作成に含めない。 |

旧resultsにはfmt/clippy/library tests 13成功とstorage/CLI smokeがあるが、混合した過去実行の記録であり、新側の成功でも各単位の独立再検証でもない。実TUI、ドラフト/成功表示、保存/復元の実process kill、実hot journal、退避時容量不足/permission、全別process排他、配布/公開が未検証で、旧AC01/07/08全体は未完了だった。

旧全体計画はblocked。保存結果、次の製品着手、公開、最終完成の人の承認は未取得だった。この歴史的状態は出典として保持するが、旧進行制度を新側へ再導入しない。

旧環境の最新記録は通常omp環境を再利用する方針で、限定された起動確認まで。過去のmodule resolution問題は解消済みだが、モデル通信・実tool制限・外部broker経路・複数omp・継続利用は未検証。旧profileや共有領域の権限を新側へコピーしない。

### References

- [新用語](../../GLOSSARY.md)
- [SQLite判断](../../docs/adr/0001-sqlite-storage.md)
- [fail-closed判断](../../docs/adr/0002-fail-closed-writes.md)
- [tracker設定](../../docs/agents/issue-tracker.md)
- 旧入口規則：旧projectの `AGENTS.md`。
- 旧開発運用（移植対象ではない）：旧projectの `docs/development.md`。
- 旧要求・AC：旧projectの `docs/changes/v1-release/plan.md`。
- 旧設計境界：旧projectの `docs/changes/v1-release/research/design.md`。
- 旧検証と未検証：旧projectの `docs/changes/v1-release/results.md`。
- 旧承認（歴史的証拠のみ）：旧projectの `docs/changes/v1-release/approvals.md`。
- 旧nono準備の最新記録：旧projectの `docs/changes/nono-session-preparation/results.md`。
