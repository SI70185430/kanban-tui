# 01: 初回起動からタスク作成・再起動まで

**What to build:** 作業ディレクトリまたは明示指定したプロジェクトのボードを開き、初回確認からタスク作成・終了・再起動まで利用できる最小の実CLI/TUIを提供する。旧model・store・CLI・依存固定・既存テストを評価して必要な経路を再利用し、再構築だけを理由に廃棄しない。[仕様](../spec.md)のAC01、AC02・AC07の基礎部分に対応する。

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [ ] 作業ディレクトリまたは明示projectを対象にし、親を自動探索せず、別projectのボードを混ぜない。
- [ ] 初回は仕様の保存先を表示して作成または取消でき、取消ではボードを作らない。DBは既定でGit管理対象外とする。
- [ ] 既存ボードを開ける。存在しないproject・読めない既存DBを空ボードへすり替えない。
- [ ] 未着手・作業中・完了の固定3列を表示し、必須タイトルのタスクを作成できる。取消では保存しない。
- [ ] 確定した作成を実SQLiteへ保存し、製品を終了・再起動して同じタスクを確認できる。
- [ ] 実CLI/TUIから一時projectへ到達する経路を観測し、再利用の判断、検証結果、未検証事項をCommentsへ記録する。旧側の成功記録を新側の成功としない。

## Comments

- 利用者は15件の粒度・依存関係を承認済み。今回の作業はticket作成までであり、製品実装・install・sandbox変更・認証・公開・旧側の変更は含まない。全ticketのready-for-agentは仕様準備状態であり、今回の文書作成を実装等への許可と解釈しない。旧側は参照専用とし、過去の承認を新操作に流用しない。
- 今回、利用者はnonoでの実装作業を希望し、提示した選択肢で「通常omp状態を再利用」「既存認証で実tool検証まで」を選択した。新側専用profile/launcher/管理状態/一時領域の作成と環境検証を実施した。製品実装・install・新規login・秘密の表示/コピー・公開・旧側の変更は今回の許可に含めない。
- sandbox検証: strict validation、直接childの新側RW/旧側read、許可外read/write/TCPと未許可domainの拒否、既存認証によるモデル応答、実read/write/edit/grep/globが成功。実bashのnull fileエラーは`/dev/null`単体RWで解消し、bash childのNoNewPrivs=1/Seccomp=2と許可外write/TCPのEACCESを確認した。設定・起動・判断・検証詳細はローカルの非公開環境検証記録を参照。製品受入条件は未検証のまま。
- 実task/sonicでもbash childの許可外write/TCP拒否を確認し、親がwaitで結果を受け取る経路は終了0。初期probeの親timeoutと誤commandは環境記録へ残した。検証用script/fixtureは削除した。実装は新sessionを`./scripts/omp-nono`で起動して行う。Rust/build・依存取得・PTY対話・保存/resume・外部ACP/daemon経路は今回の検証外であり、必要時に対象境界を確認する。

### 2026-10-14: 確認・コードレビュー区切りの承認

- 利用者は、独立ticket化せずticket 01内で確認・コードレビューを小さく区切る提案を承認した。製品の受入条件とStatusは変更しない。この承認は進め方の承認であり、未確認の構成案、Git操作、依存install、sandbox権限変更、認証、公開、旧側の変更への包括的な許可として扱わない。
- 最初の停止点A「初期構成のすり合わせ」では、実装前にcrate/binary名、Rust edition・toolchain方針、旧依存・Cargo.lockの再利用方針、Git初期化・commitの扱い、管理対象と.gitignoreの具体案を提示して確認を待つ。開発リポジトリの除外設定と、利用者projectで製品DB・関連ファイルをGit管理対象外にする仕組みを区別する。
- Aの確認後の停止点B「Rustとしての最小起動」では、合意したCargo構成と最小実行入口を作り、新側で実build・起動を確認する。初期構成の差分をレビュー対象とし、製品TUI完成とは区別する。必要な実行経路が拒否された場合は権限を自動拡大しない。
- B以降のコードレビュー単位は、modelの再利用、storeの再利用、project選択と初回確認、空ボードのTUI、タスク作成と保存の順を目安とする。各単位で対象差分・実行結果・未検証事項・次の範囲を提示し、利用者の確認まで次の単位の実作業へ進まない。tuicrでは原則としてその区切りの差分を対象とし、毎回全差分の再読を要求しない。
- 旧コードの取り込み前に対象ファイル・規模・保護処理の結び付き・自然な分割境界を提示する。旧コードやコピー部分もレビュー対象とし、大きい場合は取り込み前に単位を再調整する。行数削減のためにtransactionや整合性保護を分断したり、仮実装へ置き換えたりしない。
- 動作確認は実際の経路がつながった時点で、初回作成/取消と空ボード、タスク作成/取消と保存・再起動、対象projectの分離と起動拒否・Git除外を確認する。保護処理は対象経路の実装時に組み込み、最後まで後回しにしない。各区切りのレビュー確認とticket全体の受入完了を区別し、最後に全受入条件との対応を確認する。
- 今回は承認された進め方の記録のみ。Rust構成・製品コード・.gitignoreの作成、Git操作、依存install、製品buildには着手しておらず、受入条件の検証成功も記録していない。

### 2026-10-14: A 初期構成の提案（確認待ち）

利用者の「次の作業」の指示に従い、Aの調査と具体案の提示を実施した。以下は提案であり、構成の作成やBへの着手はまだ行っていない。

#### 確認した根拠

- 新側rootにはCargo.toml、Cargo.lock、src、.gitignore、Git metadataがまだない。
- 旧Cargo.tomlはpackage `kanban_tui`、version `1.0.0`、edition `2024`、MIT。library入口はcli/model/storeを公開し、binary入口はまだない。
- 旧依存はratatui `=0.30.2`（default-features=false、crossterm）、crossterm `=0.29.0`、rusqlite `=0.40.2`（bundled、backup）、clap `=4.6.7`（derive）、ratatui-textarea `=0.9.3`（default-features=false、crossterm）。旧Cargo.lockはformat 4で、rootの名前・version・直接依存はmanifestと対応している。
- 旧.gitignoreは /target/、/.kanban-tui/、/.dev-state/、/graphify-out/。旧専用環境・graphify出力の除外は新側へ機械的に移さない。旧rootのrust-toolchain*と.cargo設定は検索で見つからなかった。
- 現sessionでcommand -vは /usr/bin/rustc、cargo、rustup、git、tuicrを返した。しかし `rustc --version && cargo --version` は開発者home内のRustup settings fileのreadがPermission deniedとなり終了1。cargo側は未実行で、Rust/Cargoのversion・build可能性は未確認。
- `tuicr --help`は成功し、--working-tree、--revisions、--file（VCS不要）、--no-update-checkの存在を確認した。実TUI操作・review exportは未検証。

#### 提案する構成

- 単一packageとし、package/binary名を `kanban_tui`、editionを2024、licenseをMITにする。workspaceや追加crateは作らない。
- 初期package versionは旧と同じ1.0.0を維持し、公開済み・完成済みの意味にはしない。release versionの決定は配布ticketで扱う。
- BではCargo.toml、旧Cargo.lock、src/main.rs、.gitignoreだけをRust初期構成のレビュー対象とする。src/lib.rsとmodel/store/cliはそれぞれのレビュー区切りで導入し、空moduleや仮storeを先に作らない。
- 直接依存の正確なversionとfeatureは旧構成を維持し、Cargo.lockはアプリの管理対象とする。更新・再解決を目的としたcargo updateは行わない。Bのbuildは --locked --offline を第一候補とし、cache不足であれば依存取得や通信許可へ自動的に進まない。
- toolchainは既存の適合する導入済みtoolchainの再利用を優先し、自動install/updateしない。現在はversionを観測できないためrust-toolchain.tomlやrust-versionに推測値を記載しない。具体versionと最小限のsandbox許可先は、Bのbuildに先立つ未解決事項として提示する。旧profileの許可は新側の操作許可に転用しない。

#### Gitと除外の提案

- Git初期化はBで、構成案の確認後に行う。branchはmain、remote追加・pushは行わない。既存文書・spec/ticket・launcherを明示的に選んだbaseline commitと、各レビュー区切りの実装commitを分ける。
- 新しい各実装差分は対象ファイルを明示してstageし、tuicr --no-update-check --working-treeで確認する。利用者のレビュー確認前にその差分をcommitしない。必要なGit identityが未設定なら共有設定を勝手に変更しない。
- 管理対象はCargo.toml、Cargo.lock、製品src、既存AGENTS/GLOSSARY、docs、scripts、.scratchのspec/ticket/環境記録、.gitignore。.scratchを丸ごと除外しない。
- 開発repoの.gitignore案は次の3行。新たなRust cache用一時領域が必要になった場合は配置先と除外を別途具体化し、現段階で仮のディレクトリを追加しない。

```gitignore
/target/
/.nono-tmp/
/.kanban-tui/
```

- `/.kanban-tui/`はこのrepoで製品を起動した場合のDB・journal・WAL等をディレクトリ単位で除外する。一般的な *.sqlite3 の除外は行わず、任意のbackup出力を自動的に隠さない。
- 利用者projectのDB除外は別の製品動作として扱う。初回作成時に保存ディレクトリ内へ `.kanban-tui/.gitignore`（内容 `*`）を設ける案を推奨する。利用者projectのroot .gitignoreを編集せず、SQLite関連ファイルをまとめて除外する。初回取消ではディレクトリ・DB・除外ファイルを作らない。既存boardの除外対応と既にtrackedなDBは、当該経路の実装前に具体化し、Git indexの自動変更は行わない。

#### 次の確認と未検証

- 利用者へ上記の構成・Git・ignore案を提示して停止する。Rust権限不足は観測済みだが、外部profile・権限・toolchainを変更していない。Bのbuild実行にはこの境界の解決が必要であり、構成案の承認を権限変更や依存installの許可へ拡張しない。
- Bの最初のコードレビュー対象は初期構成のみ。model/store/CLI/TUIをまとめて取り込まない。旧Cargo.lockは取り込み部分も対象とし、旧とのbyte一致とmanifestとの対応を確認材料にする。
- 今回の変更はこのCommentsの追記のみ。Git操作、製品実装、依存取得、build、tuicrの実TUIレビューは未実施。ticketの受入条件とStatusは変更していない。

### 2026-10-14: Rust read-only・Git分離・作業ブランチの採用

- 利用者は、Rust関連のread-only権限拡大、公開用と内部開発記録用の別Gitリポジトリ、作業単位ごとのブランチを採用し、必要な文書修正を先に行うよう指示した。
- Rustの採用方針・未適用状態・次の環境検証はローカルの非公開環境検証記録、repo分離・公開区分・ブランチ運用は [spec](../spec.md)、移行前のticket到達方法は [tracker規則](../../../docs/agents/issue-tracker.md)を正本とする。
- Aで提示した「既存文書・spec/ticket・launcherを公開側のbaselineへ一括で含める」「main上で実装を進める」解釈は採らない。前の提案と承認の履歴は保持し、今回の採用方針で置き換える。Cargo構成案の残りを一括承認されたものとは扱わない。
- 次の停止点は、必要なRust read許可先・正規のprofile変更経路と、二つのrepoの具体配置・ファイル割当・参照更新・ignore・sandboxへの影響を調査して提示するところ。今回の文書修正から移動、Git初期化、権限の実変更、Bの実装へ自動的に進まない。
- 今回は環境文書・spec・tracker規則・このCommentsを更新したのみ。profile/launcher、ファイル配置、Git metadata、製品コードは変更していない。Rust read許可の適用・実build・Git分離・作業ブランチ・tuicr実レビューは未実施で、受入条件とStatusも変更していない。

### 2026-10-14: 環境・repo配置・初回レビューの具体案（確認待ち）

- 利用者の次作業指示に従い、設定適用前の調査と具体案の記録を行った。配置・ignore・初期branch・初回reviewの詳細は [spec](../spec.md)、Rust許可先の候補・外部profileの管理経路・未確認事項はローカルの非公開環境検証記録を参照する。具体案は未承認・未適用。
- 推奨配置は現rootを内部repo、`product/` を独立公開repoとするもの。内部記録のpathとlauncherは維持し、AのRust初期構成4fileだけを公開側へ置く。初期branch候補は内部 `work/repo-layout`、公開 `ticket-01/bootstrap`。初回はmainが未作成の状態から始め、レビュー確認済みの最初のcommitでmainを作る。
- build cwdと製品の実行対象projectを分ける。製品動作は一時領域の専用projectからbuild済みbinaryを起動して確認し、`product/` でのCargo実行を利用者project選択の仕様変更とは扱わない。
- 実binaryの `nono profile guide`・`nono profile validate --help`・`git init -h` は成功。Rust commandのshim解決と必要な環境変数・bash childのsandbox状態を観測した。外部profileやRust settingsの既知の拒否を確認目的で再実行しておらず、実設定と導入versionは未確認。外部公式Git文書のURL readはproxy 403で取得できず、通信許可を追加していない。
- 初回の公開コードレビューは4fileのstage差分patchをtuicrの `--file` で読む案とし、HEADがない状態で `--working-tree` が成立すると仮定しない。このGit/tuicr実経路は適用時の検証対象。
- 今回変更したのはspec・環境文書・このCommentsのみ。profile・launcherの変更、directory作成や移動、Git初期化・stage・commit・remote・push、依存取得・Rust build・製品実装・tuicr実TUIレビューは行っていない。受入条件とStatusは変更していない。

### 2026-10-14: root維持・単一公開Git方針の採用と文書更新

- 利用者は元のroot/layoutを維持し、製品とcurateした公開可能な開発情報を一つの公開履歴Gitで管理するAI中心portfolio方針を採用した。旧の別Git・内部root/`product/`・初期化案は未適用のまま置換する。上記のCommentsは歴史的記録として保持する。現行の正本は [spec](../spec.md)。
- 公開候補はsource/Cargo/lock/利用文書、spec・ticket、GLOSSARY・ADRs・AGENTS/agent文書、選別した人/AIの判断・review・検証。公開前の分類・sanitization・reviewを前提とする。現形のlauncherとローカルの非公開環境検証記録原本は非公開で、利用者は一般化・公開を採らなかった。原本の別backup/versioningは未解決で、内部Gitは作らない。credentials・個人tool状態・生の会話/session/handoff・一時/cache/build/runtime DBは除外し、`.scratch/` やSQLite全体は除外しない。
- 実施結果はspec・tracker規則・環境記録・このticketの文書更新のみ。環境記録のbuild cwd候補をroot、出力候補をrootの `target/` に更新した。Rust read-only拡大は採用済み・未適用のまま。Status・AC・旧Commentsは変更していない。
- 新しいsandbox検証として実bashで `mktemp /tmp/kanban-policy-boundary.XXXXXXXX` を実行し、`Permission denied (os error 13)`、終了1を観測した。probeは作成されていない。既知のprofile/Rust settings拒否は再試行せず、ACP/外部daemonへ迂回していない。
- 次の停止点Aは公開候補の分類・sanitization・root ignore案とRust環境成立条件の確認。文書baselineはBと別reviewとし、大きなtuicr batchにまとめない。Bのroot 4file（Cargo.toml/Cargo.lock/src/main.rs/.gitignore）は提案・未作成で、Aの人の確認とRust環境確認前に着手しない。unborn HEADのstage差分patch/tuicr方式は未検証。
- 採用方針を将来の操作許可とは扱わない。今回Git操作、profile/launcher変更、Rust実装・build、install・依存取得、旧側変更は行っていない。init・stage・commit・pushと環境適用は別途許可が必要。
- 文書検証: bounded read/grepで現行の単一Git・非公開原本・公開前review・Rust未適用・小さい確認区切りと、ticketのStatus/未完了ACを確認した。shellの `test -f` で4文書中のrelative Markdown link先（spec、環境原本、tracker、GLOSSARY、二つのADR）とtrackerのtriage参照先が存在し、`RELATIVE_LINK_TARGETS_OK` を得た。`test ! -e` でrootのCargo.toml/Cargo.lock/src/main.rs/.gitignore/.gitとproductが存在せず、`ROOT_RUST_FILES_IGNORE_GIT_PRODUCT_ABSENT` を得た。Git command・network調査・build/test/lint/formatterは実行していない。

### 2026-10-14: 初回公開準備のComments sanitization（限定承認）

- 利用者は、通常のappend-onlyの例外として、このticketの既存Comments内の個人home pathと非公開環境文書へのlinkを初回公開準備のためにsanitizationすることを明示承認した。歴史的な判断・承認・日付・成功/失敗/未検証の意味は維持する。原文の別copy/backupは依頼されず、作成していない。この同意は公開承認や継続的な履歴改変、Git・環境変更の許可ではない。
- 実施したのは、観測済みRustup settings fileを開発者home内のfileという正確な意味の記述へ置換し、非公開環境文書への全Markdown linkをローカルの非公開環境検証記録という非link記述へ置換する変更と、spec・trackerの最小限の方針整合のみ。公開用spec/trackerの相対link、launcherの実command証拠、旧Git/layout提案は保持した。ticketのStatus・AC・Comments前の本文は変更対象外とした。
- 編集前の実bash `mktemp /tmp/kanban-comments-boundary.XXXXXXXX` は `Permission denied (os error 13)`、終了1。probeは作成されていない。既知のprofile/Rust拒否は再試行せず、ACP/外部daemonへ迂回していない。
- 全fileの公開安全性は主張しない。他文書の分類・sanitization（specの旧絶対linkを含む）、ignore案、Git操作、Rust環境適用・実装は次の確認区切りに残す。今回、Git command・network・install・build/test/lint/formatter、原本copy/backup、profile/launcher変更は行っていない。
- 文書検証: メモリ内の編集前snapshotとのbyte比較でComments前の本文（title・Status・ACを含む）の一致を確認した。Commentsに個人home pathと非公開環境文書へのMarkdown linkがないこと、Rust version commandのread拒否・終了1、cargo未実行・version/build未確認、launcher command証拠の保持を確認した。変更した3文書のMarkdown link先23件（未変更のspec旧絶対linkを含む）とtrackerのtriage参照先は実fileとして存在した。repository inventoryの比較（一時runtime領域 `.nono-tmp/` を除く）で追加・削除fileなし、変更fileはこのticket・spec・trackerのみ。rootのCargo.toml/Cargo.lock/src/.gitignore/.git/product/.build-state/targetの不在を確認し、scaffoldingは作成していない。snapshotはメモリ内のみで、原文の保存fileは作成していない。

### 2026-10-14: AGENTS・agent文書の公開用cleanup確認区切り

- root AGENTSの個人絶対pathを除去し、任意のローカル旧checkoutはREAD-ONLY、旧承認・結果は歴史的根拠のみ、公開cloneには不要と明記した。非公開の環境記録・launcherはinline-codeの条件付き参照とし、実装または権限変更前の存在・可読性・実行可能性確認、不足時の停止・報告、代替物の自動生成/copy/downloadや非sandbox fallbackの禁止、存在時の記録読込とNEW launcher-started session、記録のprofile/boundary要件を維持した。公開からprivate sandboxを再現できるとは主張しない。
- trackerのGit非許可を公開方針・sanitization許可に対する継続的な規則へ変更した。Local Markdown、通常append-onlyとspecの限定例外pointer、status/lifecycle規則、rootの三つのAgent skills pointerは保持。domain.md・triage-labels.mdは適切なため変更していない。
- 編集前の実bash `mktemp /tmp/kanban-agent-docs-boundary.XXXXXXXX` は `Permission denied (os error 13)`、終了1で、probe作成なし。process ancestryでomp-nono/nonoを確認し、このNEW launcher-started session内だけで編集した。既知のprofile/Rust拒否再試行、ACP/daemon迂回、権限拡大は行っていない。
- bounded read/grepとshell・メモリ内検証で、AGENTS/docs/agentsに個人home path・private Markdown link targetがないこと、公開参照先の存在、ここでの環境記録の可読性とlauncherの可読性・実行可能性を確認した。未作成の不存在probe pathを用いたメモリ内availability判定は不足2件と実装/権限変更のSTOP・報告を返した。これは文書のavailability/stop-condition確認であり、LLMの遵守やsandbox再現の証明ではない。setup・実prerequisiteの変更/削除は行っていない。
- このcheckpointでStatus・AC・過去Commentsは変更せず、結果だけ追記。メモリ内snapshot比較で追記前のticket全byte一致を確認し、metadata inventory比較（.nono-tmp除外）で追加/削除なし、変更はAGENTS・tracker・このticketだけと確認する。snapshot保存file・原文別copy/backupは作成しない。
- 次の人review単位はGLOSSARY/ADRs。この区切りでは読込・変更せず、自動的に次phaseへ進まない。specの旧参照・他ticket、launcher/環境/profile、Git/Rust scaffoldingは対象外。Git command・network・install・build/test/lint/formatter・製品実装・公開は行っていない。

### 2026-10-14: specの個人絶対link・非公開参照の訂正

- 直前のAGENTS・agent文書cleanupはspecの旧参照を対象外としており、specのlink整理は完了していなかった。利用者が報告した残存箇所を今回その場で訂正した。対象はspecとこの結果追記のみで、GLOSSARY/ADRsのreviewへは進んでいない。
- 編集前のメモリ内snapshotで置換対象を13 link target（再利用候補表6件、References 7件）と数え、すべて旧project内の相対名を添えた非linkの出典説明へ置換した。旧入口規則・非移植の開発運用・要求/AC・設計境界・結果/未検証・歴史的承認・最新sandbox準備の用途を保持。旧資料はローカル非公開でrepositoryに含まれず、過去の承認/テストは新側の許可/検証ではない旨の出典注記を一つ追加した。
- このlauncher-started sessionで編集前の実bash `mktemp /tmp/kanban-spec-links-boundary.XXXXXXXX` は `Permission denied (os error 13)`、終了1で拒否され、probe作成なし。既知のprofile/Rust拒否の再試行、ACP/daemon迂回、権限・profile・launcher変更は行っていない。
- メモリ内byte比較でspecのFurther Notes前の全prefixと、AC・公開/Comments例外・branch・Rust権限規則を含む置換対象外の全行の不変を確認した。非公開launcher/環境原本のinline-code除外識別子と公開除外の保障は維持。specに個人home絶対pathの文字列も非公開/個人絶対Markdown targetも残らず、残る4 linkは従来の公開候補repository内のGLOSSARY・二つのADR・trackerへの相対参照で、すべて実fileの存在を確認した。参照先本文の公開安全性をこの存在確認から推定しない。
- この追記前のticket全byteは編集前snapshotと一致。追記後は元の全prefix一致と、metadata inventory（`.nono-tmp/` 除外）の比較で変更が許可された2fileだけ・追加/削除なしであることを検証する。snapshotはメモリ内のみで、backup・archive・新規文書は作成しない。
- 他文書・ticket・履歴の公開分類/sanitization、GLOSSARY/ADRs review、root ignore案と選定対象の人reviewは別途残る。全repoの秘密不在や公開準備完了は主張しない。Git command、network/install/build/test/lint/formatter、Rust/.gitignore変更、製品実装・公開は行っていない。

### sandbox session継続条件とRust観測時点の明確化

- 利用者が承認した再確認結果の2点を修正した。AGENTSと非公開の環境記録で、launcher起動済みのsandbox sessionはprofile・権限・起動条件が変わらない限り継続利用でき、作業単位ごとの新規起動は不要と明確化した。変更時はlauncherから新しいsessionを起動し、実装前に変更した境界を再検証する。前提不足時の停止・報告と非sandbox fallback禁止は維持する。
- 環境記録のRust read拒否を「2026-10-14の確認時のsession」の観測と明記した。過去の拒否・cargo未実行・version/build未確認の意味は維持し、今回のsessionで再観測したとは扱わない。
- 編集前に現toolのprocess ancestryでnono配下を確認し、環境記録の可読性とlauncherの可読性・実行可能性を確認した。実bashの `mktemp /tmp/kanban-session-wording-boundary.XXXXXXXX` はPermission denied、終了1で拒否され、probe作成なし。このsessionを継続利用して編集し、別のomp sessionは起動していない。
- メモリ内比較でAGENTSはsession条件の1行、環境記録は起動・再検証条件とRust観測時点の3行のみ変更したことを確認した。追記前のticket全byteとlauncherのhashは不変。公開候補23文書のMarkdown link 24件はすべてrepository内の実fileへ到達し、個人home path・非公開targetなしを確認した。この結果は公開承認や実装・build検証ではない。
- 既存Comments・Status・受入条件は変更せず、この結果のみ追記する。spec・他ticket・製品code・Git/.gitignore・profile・launcher・権限は変更せず、Rust拒否の再試行、install・build・公開、原本copy/backupは行っていない。

### A: 公開候補の分類とroot ignore案の人review（確認待ち）

- 前回の全文再確認はAGENTS・GLOSSARY・agent文書3件・ADR2件・spec・ticket15件の公開候補23文書を対象とした。個人path・非公開Markdown linkの残存修正は完了し、session継続条件とRust観測時点の修正も完了した。この調査結果を今回の候補整理に使い、既存Commentsに残る「次はGLOSSARY/ADRs」の予定を現在の未実施状態とは扱わない。domain設計・受入条件の変更や実装検証を意味しない。
- 文書baselineの選定候補は `AGENTS.md`、`GLOSSARY.md`、`docs/agents/` の既存3文書、`docs/adr/` の既存2文書、`.scratch/kanban-v1/spec.md`、`.scratch/kanban-v1/issues/` の既存15文書。今回は候補23fileの存在と非公開原本を含まないことを実fileで確認した。directoryの一括stageを指示するものではなく、実stage時もfileを明示する。公開承認・秘密不在の保証ではない。
- 現形のlauncher・環境記録原本はローカルのみ。生の会話/session/handoff、一時/cache/build出力、製品runtime DBも対象外。非公開原本の別保存は今回作らず、その未解決事項を公開候補の整理の前提にしない。
- root `.gitignore` の確認案は `/scripts/omp-nono`、`/.scratch/kanban-v1/nono-environment.md`、`/.nono-tmp/`、`/.build-state/`、`/target/`、`/.kanban-tui/` の6行で、specの現行案を変更しない。`.scratch/`、`docs/`、`scripts/` 全体や `*.db`・`*.sqlite3` は除外しない。利用者projectでの保存先除外は別の製品動作であり、このroot案で代替しない。ignoreはまだ作成しておらず、実Gitによる除外動作も未検証。
- 文書baselineはRust初期構成と別reviewとし、人の負荷を抑える提示単位は「AGENTSとagent文書4file」「GLOSSARYとADR3file」「specとticket 01の2file」「ticket 02–08の7file」「ticket 09–15の7file」を推奨する。これは同一baseline内のreview区切りで、独立ticketを増やさない。初期branch候補は `work/docs-baseline`、commit候補は `docs: establish reviewed development baseline`。未作成で、init・stage・commitの許可ではない。
- 次は利用者による候補とignore案の確認。Rust初期構成案の未承認部分とRust read-only適用・導入済みtoolchainのversion確認は別途残り、Bへ自動着手しない。文書baselineにCargo・lock・sourceを混ぜない。今回rootのCargo.toml/Cargo.lock/src/.gitignore/.git/product/.build-state/targetは不在と確認した。
- 今回はlauncher起動済みnono配下と前提fileの可読性・実行可能性を確認した上で、このCommentsのみ追記する。既存Comments・Status・受入条件・他文書は維持する。Git command、Rust拒否の再試行、profile/launcher/権限変更、install・build・製品実装・公開は行っていない。検証snapshotはメモリ内のみで保存fileを作らない。

### 文書baselineの一括登録承認と登録準備

- 利用者は、前のreview分割が実装ではなく文書のGit登録を指すことを確認し、文書登録は一括でよいと承認した。前の5分割案は採らず、選定済み23文書を一括stage・一つのbaseline commitとする方針をspecへ反映した。実装の小さいreview区切りと文書/Rust reviewの分離は維持する。
- 続く「次の作業」の指示により、今回の範囲は `work/docs-baseline` でのGit初期化、明示した23文書のstage、unborn HEADのstage差分patchによるtuicr表示までとする。commit・main作成は人のreview確認後に行う。remote・push・Rust実装・依存取得・権限変更は今回行わない。
- 編集前にlauncher前提の可読性・実行可能性とnono配下を確認し、Git metadataが未作成でgit/tuicrが利用可能であることを確認した。非公開原本は対象外。root ignoreはBで作成する現行案を維持し、今回はdirectory一括stageや `git add .` を使わず選定fileを列挙する。実行結果はこの節へ追記する。
- 実行結果: `git init --initial-branch=work/docs-baseline` と選定23fileを列挙した `git add -- ...` が成功した。stage差分のfile名を候補と照合し、23fileすべて新規文書で、非公開原本を含まないことを確認した。commit・main作成・remote・pushは未実施。
- tuicrの実PTYで従来案の誤りを確認した。`--file <patch>` はpatch自体の1file表示で、Git差分として解析されなかった。`--working-tree` はunborn HEADでも起動したが、未追跡の非公開原本・一時fileも含む37file表示となった。`--all-files` はtracked本文の23file表示に成功し、AGENTSの本文と対象一覧を観測した。今回はこの方式で人reviewする。stage差分として表示されたとは扱わず、人のreview完了も代行しない。
- specのreview方式と状態見出しを実観測に合わせて訂正した。indexは非公開原本を含まず、それらの内容hashは編集前と同じ。root `.gitignore` はまだ存在しないため、未追跡の非公開fileの混入を防ぐため引き続き対象fileを明示してstageする。review用に作った一時patchは削除し、記録更新後のspec/ticketを再stageする。

### root ignoreの先行作成・検証と文書baseline確定準備

- 利用者は文書内容を確認し、root `.gitignore` を作成・検証してからcommitする順序で次作業を指示した。Bまでignore作成を遅らせる旧案を取り下げ、specの現行flowを24fileのbaselineへ更新した。BのRust新規対象はCargo.toml/Cargo.lock/src/main.rsの3fileとなり、ignoreはbaselineから引き継ぐ。
- root ignoreを合意済みの6行で作成した。実Gitの `check-ignore --no-index --stdin -z` で非公開原本2件、handoff、Cargo状態、target、runtime DB/WALの7pathが除外されることを確認した。既存23文書、ignore自身、任意のDB backup、将来の公開script/doc/記録、root以外のtargetを含む31pathは除外されなかった。存在しない確認用pathはstdinへ渡しただけで、probe fileは作成していない。
- このsessionのnono配下とlauncher前提の可読性・実行可能性を確認した。commit前提の `git var GIT_AUTHOR_IDENT` は「Author identity unknown」で終了128となった。既存のauthor identityを利用できず、名前・メールを推測したり共有設定を変更したりしていない。commit・main作成は利用者がrepo-localの名前・メールを指定するまで待つ。
- 登録対象は選定済み23文書とroot ignoreの24fileのみ。記録更新後のspec/ticketとignoreを明示してstageし、indexと本文の一致・非公開原本の不変を検証する。製品受入条件・Status・既存Commentsは維持する。Rust実装・権限/profile/launcher変更・install・remote・pushは行わない。
- 検証結果: stageされたfileは選定24件と完全一致し、全件のindex blobと作業fileのbyteが一致した。ticketの追記前prefixと非公開原本2件のhashは不変。実PTYの `tuicr --no-update-check --all-files` で24fileの一覧とroot ignoreの6行を観測し、確認用processを停止した。commit・mainは未作成。必要な名前・メールが指定されたら、このrepoだけへ設定して一括commit・main作成を再開する。

### 文書baselineのcommit再開と日本語description方針

- 利用者が指定したGitの名前・noreplyメールを、このrepositoryのlocal設定に反映した。共有設定は変更していない。identity不足の待ち状態を解消し、承認済みの文書baselineの一括commitとmain作成を再開する。
- commit messageはConventional Commits 1.0.0を基準とし、descriptionを日本語にする指示をspecのブランチ運用節へ記録した。今回のmessageは `docs: 公開用の開発文書と除外設定を整備する`。指定公式URLのreadはsandboxのdomain allowlistによる403で取得できず、通信許可は拡大していない。
- 前のignore・index・tuicr検証結果を維持し、この追記とspec更新を含む24fileだけを明示stageしてcommitする。成功したcommitを指すmainを新規作成し、作業branchは保持する。Gitのcommit/branch実行結果は利用者へ提示する。Rustの実装・build・権限変更・remote・pushは対象外。
