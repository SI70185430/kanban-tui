# 01: First launch, task creation, and restart

**What to build:** Provide a minimal real CLI/TUI that opens the board for the working directory or an explicitly specified project and supports initial confirmation, task creation, exit, and restart. Implement the model, store, and CLI from scratch; do not reuse legacy code or tests. Compatibility with or migration from the legacy DB is not required. Use the dependencies and pinned versions approved in the spec, without copying the legacy manifest or lockfile. Covers AC01 and the foundational parts of AC02 and AC07 in [the spec](../spec.md).

**Blocked by:** None (can start immediately).

**Status:** ready-for-agent

- [x] Target the working directory or the explicitly specified project, without automatically searching parent directories or mixing in another project's board.
- [x] On first launch, display the storage location defined in the spec and allow creation or cancellation. Cancellation must not create a board. Exclude the DB from Git tracking by default.
- [x] Open an existing board. Do not substitute an empty board for a nonexistent project or an unreadable existing DB.
- [x] Display the three fixed columns, Not Started, In Progress, and Done, and allow task creation with a required title. Do not save on cancellation.
- [x] Persist confirmed task creation to real SQLite, exit and restart the product, and verify that the same task is present.
- [x] Observe the real CLI/TUI path to a temporary project, and record reuse decisions, verification results, and unverified items in Comments. Do not treat successful legacy checks as successful checks of the new product.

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

### 2026-10-15: Rust RO適用・境界確認とproxy version検証のblock

- 利用者はRust設定fileと選択済みstable toolchain directoryのRO追加2件、`RUSTUP_HOME`・`RUSTUP_TOOLCHAIN`・`RUSTUP_AUTO_INSTALL=0`・project専用 `CARGO_HOME`・project内 `CARGO_TARGET_DIR`・`CARGO_NET_OFFLINE=true` の6変数と検証だけを明示承認した。host側で適用済み。具体値と詳細証拠はローカルの非公開環境検証記録に保持する。これは製品実装や追加権限の承認ではない。
- 親のhost側証拠: launcherのHOME/XDG条件で実nonoのstrict JSON validationは終了0、`valid=true errors=[] warnings=[] deprecated_keys=0`。メモリ内の完全差分比較で追加は2RO・6変数のみ、network・groups・RW・launcherは不変。pathのcanonical化と祖先Cargo config不在も確認した。静的validationはruntime成立を証明しない。
- 親が以前の新規launcher sessionの実local bashで観測したruntime証拠: 6変数の `ENV_OK`、`NoNewPrivs=1`・`Seccomp=2`、settingsとtoolchainのrustc/cargo実fileの `READ_OK`。3fileの `O_WRONLY`・`O_RDWR` openはすべてerrno13で拒否し、truncate/create・byte書込みなし。repository内の匿名 `O_TMPFILE|O_RDWR` positive controlは成功して即close、toolchain directory内の同操作はerrno13拒否で、`RUST_RO_BOUNDARY_OK` を得た。rename/unlink全範囲の証明ではない。
- `/usr/bin/rustup --version` は終了0で `rustup 1.29.1 (2026-09-01)` を表示したが、内部current rustc version queryがI/O Errorで失敗し、cleanな成功とは扱わない。最初の `/usr/bin/rustc --version` は `I/O Error: Permission denied (os error 13)`、終了1で停止しcargo未実行。その後の限定trace診断ではrustc/cargoの両proxyが `read metadata version: 12` の後に終了1。Cargo versionは不明。選択toolchainの直接rustcは終了0で `rustc 1.98.1 (48a229cea 2026-09-01)` を表示したが、診断のみでfallback採用・proxy成功ではない。
- 拒否の根本原因・path・operation、read/writeの別は未特定。backtrace/traceはunknown stack framesのみ、hostにstraceはなく、sandbox内の既存GDBもprocess memoryのinspectがPermission denied13で失敗し、対象の拒否syscall/pathを捕捉できなかった。debugger権限を含む追加許可はしていない。必要RO先や特定のsystem設定を原因と推定しない。
- 今回の新規launcher-started記録sessionでは、実local bashでローカル前提fileの可読性とlauncherの実行可能性、`/proc/self/status` の `NoNewPrivs=1`・`Seccomp=2` のみを新たに確認した。上記のRust失敗や境界probeは再試行していない。親が承認した失敗記録として環境記録とこのCommentsだけを更新し、Status・AC・過去Commentsは維持する。
- 現設定は適用済みだがproxy version検証は未完了、Bはblocked・未着手。共有cache許可やRW拡大、profile/launcher/権限変更は行わず、共有cacheの充足性・offline build・rename/unlink全範囲も未検証。build・install/update・依存取得・Git操作・製品作業、原文copy/backup・新規file作成は行っていない。
- 2026-10-15 later parent-directory diagnosis: 新規launcher-started sessionの実local bashを1回だけ使い、前提fileの可読性・launcherの実行可能性と `NoNewPrivs=1`・`Seccomp=2` を確認した。inline Pythonの `os.open(path, os.O_RDONLY | os.O_CLOEXEC)` で `$RUSTUP_HOME/toolchains` は `errno=13 (Permission denied)`、選択child `$RUSTUP_HOME/toolchains/stable-x86_64-unknown-linux-gnu` は成功し直ちにcloseした。directory内容のread・列挙（read_dir/readdir/getdents/listdir）・write・chmodはしていない。提示された公式Rustup 1.29.1の [Toolchain::exists](https://github.com/rust-lang/rustup/blob/1.29.1/src/toolchain.rs#L119-L152) は選択pathの親directoryを `open_dir_following_links` で先にopenし、そのPermissionDeniedを伝播する。[Unix実装](https://github.com/rust-lang/rustup/blob/1.29.1/src/utils/raw.rs#L51-L57) は `OpenOptions.read(true).open(parent)` で、列挙ではなくread-open。Pythonの親read-open拒否は実観測だが、それがRustup失敗を説明するのは [INFERENCE]。導入binaryのdistro source patchは不明、Rustupの拒否syscall/pathは未traceでproxy成功は未検証。Rust/proxy/debuggerは再実行していない。親directory許可候補は未適用で、選択childの `filesystem.read` を `$RUSTUP_HOME/toolchains` directoryのROに置換すると全導入済み・将来のtoolchainを再帰的に含み、承認済み範囲より広いため既定では適用しない。共有RWは追加せず、schema根拠のない `read_file(directory)` の推奨やnonoのdirectory object限定grantの可否の断定はしない。`/etc/rustup` はfallbackがPermissionDenied/NotFoundを処理するため追加grantの根拠はない。環境記録とこの追記以外は変更せず、権限/profile/launcher/network設定・Status・AC・過去Commentsは維持し、Bはblocked・未着手。製品作業・Git・install/build/fetch・credential access・原文copy/backup・新規file作成は行っていない。

### 2026-10-15: 再帰RO承認・適用後のversion確認成立

- 利用者は、現在および将来の全toolchainを再帰的に含むRO拡大を明示承認した。host適用の唯一の差分は `filesystem.read` の選択child `$RUSTUP_HOME/toolchains/stable-x86_64-unknown-linux-gnu` を親 `$RUSTUP_HOME/toolchains` に置換したこと。Rustup home全体の許可でも共有RWでもない。settings単一file ROと既存6変数（`RUSTUP_HOME`・`RUSTUP_TOOLCHAIN`・`RUSTUP_AUTO_INSTALL=0`・project専用 `CARGO_HOME`・project内 `CARGO_TARGET_DIR`・`CARGO_NET_OFFLINE=true`）は不変。追加のcache read・network・共有RW等は承認されていない。
- host側の静的証拠: launcherと同一の親HOME/XDG条件でnono 0.79.0のstrict JSON validationは終了0、`valid=true errors=[] warnings=[] deprecated_keys=0`。メモリ内のoriginal/applied JSON完全比較とresolved profile比較で1path置換のみと確認し、environment・network・groups・security・RW・launcherは不変。groupにRW grantはなく、canonical RW pathとtoolchainsの祖先・子孫に重複なし。親・選択childのcanonical pathはliteralと同一。静的validationとruntime証拠を区別する。
- 本taskの直前の新規launcher-started sessionの実local bash smoke証拠: 前提file・cwd・`NoNewPrivs=1`・`Seccomp=2`・6変数を確認し、wrapper/override変数はunsetまたは空。親と選択childのread-open、およびsettings・選択toolchainのrustc/cargoの各1byte readが成功（内容非表示）。既存3fileの `O_WRONLY`・`O_RDWR` は全件errno13拒否で、create/truncate/byte書込みなし。repository内の匿名 `O_TMPFILE|O_RDWR` positive controlは成功後closeし、親・選択child内はともにerrno13拒否。`RECURSIVE_RUST_RO_BOUNDARY_OK` を観測した。
- 通常のsystem Rustup proxyで `/usr/bin/rustup --version` は終了0、stdout `rustup 1.29.1 (2026-09-01)`。`/usr/bin/rustc --version` は終了0、stdout `rustc 1.98.1 (48a229cea 2026-09-01)`。`/usr/bin/cargo --version` は終了0、stdout `cargo 1.98.1 (797e8a9bc 2026-08-05)`。rustc/cargoのstderrは空で、rustupはmanagerとcompilerの区別および現在のrustc versionを示すinfo行のみ、errorなし。`RUST_PROXY_VERSIONS_OK`。直接compiler fallbackなしで以前のproxy version blockerはこのsmoke範囲について解消した。
- 今回の文書記録sessionは実local bashで前提fileの可読性・launcher実行可能性・cwd・`NoNewPrivs=1`・`Seccomp=2` を確認し、settingsの `O_WRONLY` openがerrno13で拒否される追加guardのみ実施した（create/truncate/writeなし）。上記versionと全境界smokeは再実行していない。詳細はローカルの非公開環境検証記録に保持する。
- offline build・cache充足性・linker・依存関係・toolchain components・rename/unlink全範囲は未検証。B・製品実装は未着手で今回も承認されていない。profile/launcher/権限変更、install/update・依存fetch・build・test・formatter・Git操作は行わず、環境文書とこのCommentsだけを更新した。Status・AC・過去Commentsは変更しない。

### 2026-10-17: 旧model非再利用・旧DB互換要件の撤去

- 利用者は旧modelを再利用しない方針を指定し、続いて旧DB互換性を要件から外すことを明示承認した。modelは新側の仕様から新規実装し、旧DBのschema・保存値の再現や旧DBからの移行を必須としない。過去Commentsの再利用・互換維持方針は履歴として保持し、この決定で置き換える。
- 新しいschema・保存値など判断が必要な事項は、その都度、選択肢・推奨案・影響を提示し、利用者の承認後に当該実装へ進む。今回、具体的な保存形式は決めていない。旧store・CLI・依存・lock・テストの扱いを一括で非再利用とする承認ではない。
- 破損DBを空ボードに置換しないこと、非対応DB・未知の新schemaを変更せず拒否すること、transaction・排他・競合検出の保護要件は維持する。specとticket 09の現行要件を整合させ、Statusと完了チェックは変更しない。製品実装・build・依存取得・Git操作・旧側変更は今回の対象外。

### Rust初期構成B: 依存なし構成の承認と実行確認

- 利用者は、rootの単一package/binary `kanban_tui`、version `0.1.0`、edition `2024`、MIT、外部依存なしでの開始を承認した。初期構成は `Cargo.toml`・`Cargo.lock`・`src/main.rs` の3file。過去の初期version `1.0.0`・旧依存とlockの取込み案は、この初回構成について置き換える。後続の依存は当該実装前にversion・featureを提示して承認を得る。
- 編集前の実local Bashでroot cwd、環境記録・launcherの可読性とlauncherの実行可能性、nono ancestry、`NoNewPrivs=1`・`Seccomp=2` を確認した。外部profileのread-openと旧projectの匿名 `O_TMPFILE|O_RDWR` はEACCES、repo内の同openは成功後close。probeで既存fileのcreate/truncate/byte書込みは行っていない。
- `cargo generate-lockfile --offline` と `cargo build --locked --offline` は終了0。生成lockのpackageは `kanban_tui 0.1.0` の1件のみ。実binary `./target/debug/kanban_tui` は `kanban_tui: 起動確認（TUIは未実装）` と改行をstdoutへ出力し、stderr空・終了0を確認した（`BOOTSTRAP_SMOKE_OK`）。これは最小binaryのbuild・起動の証拠であり、TUI・DB・依存crateのbuildやticketの受入条件達成を示さない。
- model/store/CLI引数/TUIは追加していない。旧model・旧lockのcopy、既存 `.gitignore` の変更、依存取得、toolchain install/update、profile/launcher/権限変更、Git操作は行っていない。今回のbuild成果物は `target/` に生成された。Status・受入条件・過去Commentsは維持する。
- 次はこの初期構成の人review。確認後に、旧modelを使わない新modelの具体案を別の確認区切りで提示する。後続実装・依存追加へ自動的には進まない。

### 新model: 列・優先度・タイトルの入力規則

- 利用者は質問への回答で「タイトルだけ単一行・空白だけ不可、チェック項目は別途決める」と「有効な入力を前後の空白を含め入力どおり保持」を選択した。チェック項目の規則とそれに依存する実装は保留する。説明は既存仕様どおり空欄・複数行を許可する。
- 今回は `src/lib.rs` と `src/model.rs` を新規作成し、列 `Column`、優先度 `Priority`、検証済みタイトル `Title`、判別可能なエラー `TitleError` を実装した。タイトルの所有済みStringをコピーせず受け取り、CR/LFを含む値を `LineBreak`、空文字・Unicode空白だけの値を `Blank` として拒否する。有効な文字列は変換せず保持し、内部値は呼出側から変更できない。優先度の初期値は中。enumにDB保存値・並替順序は定義していない。
- タスク全体・ドラフト・チェック項目の型、保存形式・ID採番・順序操作は今回の対象外。チェック項目の入力規則の確認後に、フォーム全体の検証と保存単位を具体化する。旧modelの参照・copy、外部依存追加、CLI/TUIへの接続、DB・Git操作は行っていない。
- 編集前に実local Bashでroot cwd、環境記録・launcherの可読性と実行可能性、nono ancestry、`NoNewPrivs=1`・`Seccomp=2` を確認した。外部profileのread-openと旧projectの匿名openはEACCES、repoの匿名openは成功後close（`MODEL_PREREQUISITES_OK`）。権限・launcher・profileは変更していない。
- `cargo fmt`、`cargo test --locked --offline`（3テスト成功）、`cargo build --locked --offline` は終了0。テストは空文字・全角等の空白だけの入力、CR/LF/CRLFと端の改行の拒否、日本語と前後空白の保持を検証した。実libraryを使う一時consumerをrustcでコンパイル・実行し、日本語タイトルの保持・空白だけ/CRLFの拒否・列/優先度の利用を確認した（`MODEL_SMOKE_OK`）。一時実行fileは削除済み。既存binaryの起動確認メッセージも正常に出力された。TUI入力・DB保存の証拠ではなく、Status・受入条件の完了扱いは変更しない。

### 新model: 複数行チェック項目とフォーム全体の検証

- 利用者は次の作業への移行を指示し、チェック項目について「複数行を許可」「空・Unicode空白だけの項目はエラーにして入力を残す」を選択した。前回保留した入力規則をこの決定で確定し、有効な入力の前後の空白を保持する決定も維持する。specとticket 05へ反映した。
- `ChecklistItemDraft`・`TaskDraft` と、フォーム全体の検証 `TaskDraft::validate` を追加した。成功時は読み取り専用の `TaskContent`、失敗時は元のドラフト全体と `TaskValidationError` を返す。空のチェック項目は0始まりのindexで特定でき、チェック状態にかかわらず拒否する。説明・項目の改行、前後空白、項目順序・チェック状態を変更せず保持する。項目0件と説明の空欄は許可する。成功・失敗とも検証用の文字列・一覧のcopy/再割当はしない。検証済み内容を編集に戻す場合は再検証が必要になる。
- `TaskContent` は保存前のフォーム内容であり、DB commit成功や保存済みタスクを表さない。ID採番・所属列・DB保存形式・順序操作・TUIへの接続は今回の対象外。旧modelの参照・copy、外部依存追加、Git操作、profile/launcher/権限変更は行っていない。変更のないlauncher-started sessionを継続し、編集前にcwd・記録/launcherの可読性・実行可能性・NoNewPrivs/Seccompを確認した。
- `cargo fmt`、`cargo test --locked --offline`（既存3件を含む7テスト成功）、`cargo build --locked --offline` は終了0。複数行の保持、空項目の拒否とドラフト全体の保持、修正後の再検証、無効タイトル時の入力保持、項目0件・説明空欄を検証した。実libraryの一時consumerで空項目の拒否→ドラフト回収→複数行への修正→確定を実行し `CHECKLIST_SMOKE_OK` を確認した。一時実行fileは削除済み。既存binaryも正常起動した。TUI・DB保存の保証ではなく、Status・既存受入条件の完了扱いは変更しない。次は今回のmodel差分の人reviewとし、保存設計へ自動的には進まない。

### 保存設計: 新store・識別子・保存値の決定

- model差分は利用者の指示により `9b368dd`（`feat: タスクフォームとチェック項目の入力検証を追加する`）へcommit済み。branchは `ticket-01/model` のままとし、main統合・branch変更は行っていない。
- 続く保存設計の質問で、利用者は「storeは新規実装」「タスクIDはDB内で整数を自動採番」「チェック項目に永続IDを持たせない」「列・優先度は意味が分かる固定文字列」を選択した。タスクIDは `INTEGER PRIMARY KEY AUTOINCREMENT`、項目はタスクIDと位置による保存・一フォーム一transactionでの一覧置換、列は `todo/in_progress/done`、優先度は `high/medium/low`、手動順序は独立した整数とする。specへ反映した。旧model不使用・旧DB互換性/移行なしは維持する。
- 初期schema案（未承認）は `tasks` と `checklist_items` の2table。タスクの列内位置と項目の一覧内位置は0始まりの連続整数とし、所属先内で一意とする。チェック状態は0/1、項目はタスクへの外部キーを持つ。初期schema versionは `PRAGMA user_version=1`、製品識別子は `PRAGMA application_id=0x4B425455`（KBTU）とする案。未知の識別子・version・schema・保存値・model不変条件違反では既存DBを空へ置き換えず拒否する。
- SQLite依存案（未承認）は `rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }`。当初は必要な組込みSQLiteだけを有効にし、Backup APIのfeatureはbackup実装時に別途確認する。[公式registry metadata](https://index.crates.io/ru/sq/rusqlite) の0.40.2が非yankであることと、bundled・backup・default featureの定義を確認した。現行Linux向けのlibsqlite3-sys依存要件は `^0.38.2`。これは依存解決・取得・build成功の証拠ではない。docs.rsとSQLite公式web文書の直接取得はnetwork allowlistに拒否され、迂回・権限拡大は行っていない。
- 保護処理案は、同一ボード用lock fileの非待機排他を保持し、既存DBと新規作成を分離する。書込みtransaction開始時に外部commitとDB pathの差替えを検査し、不整合・BUSY・破損・非対応形式では書込みを停止する。競合後に検出基準だけを更新して保存を再開しない。journalはDELETE、synchronousはFULLを初期案とし、保護処理を保存機能と同じレビュー単位で実装・実DB検証する。具体案への確認前に製品実装へ進まない。
- 今回は仕様と本記録のみの変更。編集前に実local Bashでcwd・記録/launcherの可読性/実行可能性・NoNewPrivs/Seccompを確認し、共有reviewの読取専用境界・外部profile保護・旧projectの匿名書込み拒否・repoの匿名openを確認した。最初のprobeは過去のreview session fileが存在せず途中終了し、現行sessionを一覧から取得して残りの境界検証に成功した。既存fileのtruncate・byte書込みはしていない。旧storeの参照、製品コード変更、依存追加・Cargo fetch/build/test、Git操作、profile/launcher/権限変更は行っていない。Status・受入完了チェックは変更しない。

### 保存設計: network権限変更後の一次資料調査と再評価

- 利用者の依頼で公式SQLite文書、Rust標準library文書、rusqlite 0.40.2の公開sourceを調査し直した。現行環境記録・launcherを読み、実local Bashのconfinementと記録に沿う境界を確認した。SQLite公式文書への実local Bash経由のHTTPS GETは200だった。以下は未承認案の修正・論点整理であり、仕様の採用、実装開始、依存追加の承認ではない。旧storeは参照しない。
- 前案の `journal_mode=DELETE` + `synchronous=FULL` は、電源断直前のcommitの永続性を必ずしも保証しない。[SQLite synchronous](https://www.sqlite.org/pragma.html#pragma_synchronous) はrollback方式で耐久性が必要ならEXTRAを推奨する。修正候補は **DELETE + EXTRA**。WAL + FULLも正当な代案だが、現時点の単一起動用途を理由にWALへ変更する必要はない。設定後は実効値を確認する。これは実機の電源断・storage故障に対する検証済み保証ではない。
- [data_version](https://www.sqlite.org/pragma.html#pragma_data_version) は、同じ接続の前後で他接続のcommitを検出する仕組みであり、自接続のcommitでは変わらない。接続を作り直した値との比較や、競合後の基準値だけの更新は不可。表示内容と検出基準の取得の間にも競合があり得るため、初回読込みから一貫したsnapshotと基準値を対応させる必要がある。保存時は短いIMMEDIATE transaction内で検出してから書く案を維持する。任意の直接byte書換え・path差替えを完全検出する仕組みではない。
- [SQLite transaction](https://www.sqlite.org/lang_transaction.html) では、DELETE方式のIMMEDIATE開始後でも別接続の読取りによりCOMMITがBUSYになり得る。statement失敗だけでは先行statementまで取り消されるとは限らない。一フォーム全体のrollbackを明示的に扱う必要がある。[rusqlite transaction source](https://docs.rs/crate/rusqlite/0.40.2/source/src/transaction.rs) のDropはrollbackを試みるが、その失敗は呼出元へ返さない。失敗後は接続のtransaction状態を確認し、安全な終了を確認できなければ保存を再開しない。I/O障害などで結果が不明な場合に「DBは必ず未変更」と表示したり自動再実行したりせず、入力を保持して保存結果未確認として扱う。
- [rusqlite busy source](https://docs.rs/crate/rusqlite/0.40.2/source/src/busy.rs) の既定待機は5000ms。lock fileが非待機でもSQLiteの待機は別設定であり、即時エラー方針なら `busy_timeout(Duration::ZERO)` を明示する。[Rust File::try_lock](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) は1.89以降で利用でき、別lock fileへの非待機排他に追加crateは不要。ただし協調的な二重起動防止であって、外部toolのDB操作を禁止する権限境界ではない。lock fileは保持中のunlink・再作成を行わない案とする。
- [foreign_keys](https://www.sqlite.org/pragma.html#pragma_foreign_keys) はtransaction前に有効化・実効値確認が必要。[integrity_check](https://www.sqlite.org/pragma.html#pragma_integrity_check) は外部キー違反を検査しないため `foreign_key_check` と分ける。application_id/user_versionだけで正常・対応形式とは判断せず、schema・保存値・model不変条件も確認する。全体検査を各保存へ無条件に繰り返す設計にはしない。
- **要方針確認: 未知DBのbyte保護とcrash復旧。** [SQLite hot journal処理](https://www.sqlite.org/lockingv3.html#hot_journals) は、通常の読書き接続で読取りを実行する前にDBをrollbackしてjournalを除去し得る。識別子を読む前にも発生するため、「読書きで開く→識別子検査」では未知DBのbyte不変を保証できない。読取専用の事前検査なら元fileを保護できるが、復旧が必要なDBは [SQLITE_READONLY_ROLLBACK](https://www.sqlite.org/rescode.html#readonly_rollback) で読めない。現行のbyte保護を維持するなら、その状態を破損とは区別して停止し、別途承認された復旧手順を設計する必要がある。標準の自動rollbackを未知形式の判定前にも許可する方針は代案だが、現行の無変更要件の緩和なので無断採用しない。crash復旧要件自体を取り下げる決定でもない。
- [SQLite corruption文書](https://www.sqlite.org/howtocorrupt.html) は、稼働中DBのrename/unlink、hot journalの削除、transaction中の単純copy、同processの別handleによるDBのopen/closeが持つ危険を説明している。path同一性検査はmetadata中心とし、接続中DBを独自に開閉してheader/hashを読む案は避ける。metadata検査にも差替えとの競合窓があり、直接書換えや非協調的な差替えに対する完全な防御とは説明しない。復旧資料の保全も稼働中DBの単純copyでは代替しない。
- 実動作検証はPython標準sqlite3の **SQLite 3.54.0** を使う一時fixtureで実施した。DELETE/EXTRA/外部キーの設定値、同一接続data_versionの自commit不変・他commit検出、別writerのBUSY、readerによるCOMMIT BUSYとtransaction継続、明示rollback、外部キーstatement失敗後の先行更新残存、既存専用 `mode=rw` が欠落DBを作らないことを確認した。別processを未commitのまま `os._exit(0)` で終了して実hot journalを発生させ、読取専用ではerror 776でDB/journalのbytesが不変、読書きでは未知application_idの読取りに先立ってrollbackされjournalが除去されることを確認した。`SQLITE_RESEARCH_SMOKE_OK`、一時fixtureは自動削除済み。
- このsmokeはrusqliteや候補bundled SQLiteのbuild/runtime、Rust lock、実際の停電、容量不足、TUIの証明ではない。変更は本調査記録のみ。製品コード・spec・ADR・依存・Git・profile・launcher・権限は変更せず、Cargo fetch/build/testも実施していない。Status・受入完了チェックは変更しない。復旧方針と具体設計の承認前にstore実装へ進まない。

### 保存設計: 未知DBの無変更を優先する復旧方針の承認

- 初心者向けの説明後、利用者は「A：確認できなければ変更せず停止」を選択した。既存DBはまず読取専用で形式確認し、rollback復旧が必要で確認できない場合は自動で読書きへ切り替えない。未知DBの無変更を維持し、復旧が必要な状態は破損と区別する。specへ反映した。
- 異常終了後の復旧機能を不要とする決定ではない。明示的な復旧手順は今後設計し、別途承認を得る。DELETE + EXTRA、具体schema、依存version/featureおよびstore実装開始の承認とは分ける。今回の追記に製品コード・依存・Gitの変更はない。

### 保存設計: コピー側での復旧調査と一段階方式の承認

- 次作業として、元DBを変更せず作業用コピーで標準rollback復旧する手順を調査した。[SQLite corruption文書](https://www.sqlite.org/howtocorrupt.html) は、transactionが進行していない状態でのcopyと、失敗した書込みに対応するjournal/WALの同時保全の必要性を説明する。[Backup API](https://www.sqlite.org/backup.html) は通常の整合snapshotを作る仕組みであり、復旧前のraw資料一式の保全とは区別する。外部toolを含む利用停止が前提で、専用lockだけで外部利用停止を保証するとは扱わない。同processでSQLite接続を保持したままraw DBを独自open/closeする案も採らない。
- 検討中のDELETE方式・単一DBについて、DBと対応journalを新規作業場所へ一緒にcopyし、コピー側だけで標準復旧する案を説明した。対応schema・整合性・外部キー・保存値・model規則を検査し、合格後にBackup APIで独立した候補を作る。未知形式・不整合・保全失敗・競合では採用しない。WALや複数DB/関連journalなどを同じcopy手順で安全に扱えるという結論ではなく、未対応状態を推測で処理しない。
- 実local Bashで現行記録/launcher・cwd・NoNewPrivs/Seccomp・外部profile/旧project/共有review/browser shim等の保護とrepo/共有Rust領域の匿名openを確認し、`ALL_RECOVERY_DESIGN_GUARDS_OK`。Python標準sqlite3のSQLite 3.54.0で、検証専用schemaのDBに未commit更新を行う別processを `os._exit(0)` で終了させ、hot journalを実際に発生させた。全接続が終了したfixtureでDBとjournalをcopyし、コピー側の復旧で確定済み64件の値へ戻ること、Backup APIで作成した候補を再openして読めることを確認した。別の検証用識別子では復旧後の形式不一致により候補出力を拒否した。各ケースで元DB/journal一式のbytesが不変だった。`COPY_RECOVERY_SMOKE_OK`、一時fixtureは削除済み。製品schema/model・Rust runtime・停電・容量不足・元ボードへの適用とその中断の検証ではない。
- 初心者向け説明後、利用者は「一段階：最初の確認後に適用まで進める」を選択した。最初に対象・保全先・検証成功後の適用まで確認し、合格した場合は追加確認なしで適用する。二段階方式の推奨案は採用しない。元データを保全し、復旧はコピー側で試す保護方針は維持する。specへ反映した。
- 適用中断後の再開・原データ一式と候補の対応付け・安全な切替の具体設計は未承認/未実装。今回の決定はそれらの完成やstore実装開始を意味しない。変更はspecと本記録のみ。旧checkout参照、製品コード、依存、Cargo fetch/build/test、Git、launcher/profile/権限変更、delegationは行っていない。Status・受入完了チェックは変更しない。

### 保存設計: 復旧適用の中断検証と明示再開の承認

- [POSIX rename](https://pubs.opengroup.org/onlinepubs/9799919799/functions/rename.html) の単一directory entryの切替と、複数ファイル全体の切替を区別した。[Linux fsync](https://man7.org/linux/man-pages/man2/fsync.2.html) が説明する通り、fileのfsyncだけでdirectory entryの永続化を保証せず、関係directoryの同期も必要になる。[SQLite corruption文書](https://www.sqlite.org/howtocorrupt.html#_mispairing_database_files_and_hot_journals_) に基づき、元DBと対応する復旧資料の保全、および別のDBとの取り違え防止を前提とした。別filesystemへのrenameや外部writerを含む安全性をこの検証から主張しない。
- 手順案は、全SQLite接続と外部利用が停止した状態で原データを独立保全し、コピー側で復旧・候補作成後、対象・保全資料・候補の対応記録を最初の切替前に永続化するもの。切替途中は通常のDB open・新規作成・保存を禁止し、元ファイルの退避と候補配置を行う。再開では手順番号だけを信じず、記録と実際のファイルの組合せを照合する。不明・破損・競合時は停止する。具体的な製品用の記録schema・配置・検証実装は未実装。
- 実local Bashでcwd、環境記録/launcherの可読性・実行可能性、NoNewPrivs=1・Seccomp=2、HOME/TMPDIR/PATH、Rust override不在、外部profile・旧project・共有review/browser shim等の保護、repo/共有Rust領域の匿名openを確認した。`INTERRUPTED_RECOVERY_GUARDS_OK`。probeで既存ファイルのbytesは書き換えていない。
- Python標準sqlite3のSQLite 3.54.0と一時fixtureで、別processの未commit更新・終了からhot journalを生成し、DBとjournalを独立保全した。作業用コピーの標準復旧後にBackup APIで候補を作成し、別worker processで切替を行った。対応記録の保存直後、journal退避直後、元DB退避直後、候補配置直後、完了記録への切替直後の5地点で親processからSIGKILLし、再実行による完了を確認した。元DB/journalの保全bytesと退避bytesの一致、候補の一致、配置後の読取専用接続で確定済み64件の値、完了後の再実行で資料が変わらないことを確認した。
- 元journalの外部変更・候補欠落・記録破損の3ケースでは再開を拒否し、残存ファイルのbytesを変更しなかった。元DB退避後の候補欠落でも空DBを作成しなかった。`INTERRUPTED_CUTOVER_SMOKE_OK`、一時fixtureは削除済み。これは切替案のprocess中断検証であり、製品の起動guard・Rust実装・製品schema/model・電源断・fsync失敗・容量不足・全てのfilesystemや中断点を検証したものではない。
- 利用者は「通常起動は停止し、明示的に復旧を再開する」を選択した。自動再開案は採用しない。最初の一段階方式で得た適用許可を取り直すのではなく、中断後の再開時点を利用者が指定する。元の承認対象と資料が一致しない場合はその指示だけで続行しない。specへ中断時の方針と切替の保護原則を追記した。
- 今回は調査・一時実験・spec/本記録の更新のみ。旧checkout内容の参照、製品コード、依存、Cargo fetch/build/test、Git、launcher/profile/権限変更、delegationは行っていない。store実装開始・具体schema・依存version/feature・journal設定の承認とは分ける。Statusと受入完了チェックは変更しない。

### 保存設計: 初期schema・SQLite設定・依存と次の実装単位の承認

- 現行Cargo.tomlは依存未追加で、modelには入力検証済みの `TaskContent` があり、保存済みタスク型とstoreはまだない。旧checkoutの内容は参照せず、現行model・承認済み要件・公式資料から独立した保存形式を検討した。
- [rusqlite 0.40.2のfeature](https://docs.rs/crate/rusqlite/0.40.2/features) と [crates.io index](https://index.crates.io/ru/sq/rusqlite) を確認した。0.40.2はyankedではなく、bundledはSQLiteの組込み、backupは別featureである。通常の保存コアでは `rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }` を採用し、Backup API実装時にbackup featureを追加する。defaultのcache等や不要な拡張は有効にしない。依存の取得・buildによる確認はまだ行っていない。
- [STRICT tables](https://www.sqlite.org/stricttables.html)、[CREATE TABLE](https://www.sqlite.org/lang_createtable.html)、[AUTOINCREMENT](https://www.sqlite.org/autoinc.html)、[foreign keys](https://www.sqlite.org/foreignkeys.html)、[synchronous](https://www.sqlite.org/pragma.html#pragma_synchronous) を照合した。STRICTでも損失のない型変換は起こり得る。AUTOINCREMENTは削除済みの確定IDを再利用しないために使い、欠番なし・rollbackしたIDの非再利用までは要求しない。DELETEではEXTRAを選び、電源断・storage故障からの完全保護とは扱わない。
- 承認済みの初期DDLは次の通り。2つの業務tableに加えてSQLiteが内部のsqlite_sequence・indexを管理する。識別子/versionは新規作成transaction内で設定し、既存の未知DBにこのDDLを実行しない。

```sql
CREATE TABLE tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK(id > 0),
    title TEXT NOT NULL CHECK(
        title <> ''
        AND instr(title, char(13)) = 0
        AND instr(title, char(10)) = 0
    ),
    description TEXT NOT NULL,
    column_key TEXT NOT NULL CHECK(column_key IN ('todo', 'in_progress', 'done')),
    priority TEXT NOT NULL CHECK(priority IN ('high', 'medium', 'low')),
    position INTEGER NOT NULL CHECK(position >= 0),
    UNIQUE(column_key, position)
) STRICT;

CREATE TABLE checklist_items (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK(position >= 0),
    text TEXT NOT NULL CHECK(text <> ''),
    checked INTEGER NOT NULL CHECK(checked IN (0, 1)),
    PRIMARY KEY(task_id, position)
) STRICT;

PRAGMA application_id = 0x4B425455;
PRAGMA user_version = 1;
```

- 列内・タスク内の位置は0始まりの連続整数。非負と重複禁止はDB制約、連続性とUnicode空白などの内容規則はstore/modelで保存時・読込時に検証する。壊れた一覧の自動詰め直しや文言trimは行わない。SQLiteのlengthはNULで止まるため、既存modelが禁止していないNULを新たに拒否する `length(text)>0` 制約は加えない。並替は同じtransaction内の未使用の非負位置への一時退避と最終位置への配置でUNIQUE衝突を避け、位置計算のoverflowを検査する。タスクの削除・再作成によるID変更で並替を実装しない。
- 設定はDELETE・EXTRA・foreign_keys有効・busy待機0とし、実効値を確認する。既存DBの読取専用事前検査、非待機のボード使用lock、外部commitと差替えの検査を行う。専用lockやdata_versionで任意の外部writer・raw書換え・path raceを完全に防止できるとは主張しない。BEGIN IMMEDIATEで操作し、commitを含む失敗では明示的にrollbackする。結果不明なら停止し、入力を保持して自動再試行しない。
- 編集と一時DB作成前の実local Bashでcwd、環境記録/launcherの可読性・実行可能性、NoNewPrivs=1・Seccomp=2、HOME/TMPDIR/PATH、Rust override不在、外部profile・旧project・共有review/browser shim等の保護、repo/共有Rust領域の匿名openを確認した。`STORE_PROPOSAL_GUARDS_OK`。probeで既存ファイルのbytesは書き換えていない。
- Python標準sqlite3のSQLite 3.54.0と一時DBで上記DDLを実行し、設定と識別子/versionを読戻した。未知の列/優先度、負の位置・型不一致・位置重複、空タイトル・タイトル改行、空項目、チェック状態2、孤児外部キーの拒否を確認した。フォーム更新と項目置換の途中失敗後に明示的rollbackし、更新前のタスクと項目一覧に戻ることを確認した。
- 非負の退避位置を使う並替、IDを保つ列移動、優先度変更で手動位置を維持すること、タスク削除のrollbackと項目削除の連動、削除済み確定IDの非再利用、前後空白・複数行項目・NULの保持を確認した。integrity_checkとforeign_key_checkが正常で、読取専用の再オープン後も最終のID・所属列・位置を確認した。`STORE_SCHEMA_PROPOSAL_SMOKE_OK`。一時fixtureは削除済み。これはSQL案の実行検証であり、Rust/rusqlite実装、電源断、容量不足、全障害ケースの検証ではない。
- 利用者は提示した初期schema・SQLite設定・依存構成と、「通常の保存コア＋保護処理」を次の実装単位とする案について「この案を採用する」を選択した。次は保存済みタスク型とstoreを実装し、新規作成と既存DBの事前検査、読込・作成・編集・削除・列移動・並替・項目の一括保存、および排他・競合・失敗処理を含める。バックアップ・復元・明示復旧・CLI/TUI接続は後続単位であり、承認済み要件の免除やticket完了ではない。
- 今回は設計の承認・実験・spec/本記録の更新のみ。製品コード・Cargo.toml/Cargo.lock・依存取得/build・Git・launcher/profile/権限は変更せず、旧checkout内容の参照とdelegationは行っていない。製品実装は次の作業からとし、Status・受入完了チェックは変更しない。

### 保存コア実装と実DB検証

- 承認済みの通常保存コアを実装した。`src/model.rs` に保存済みの `TaskId`・`Task`・`Board`、`src/store.rs` と `src/store/{files,schema}.rs` に新規作成・既存DB検査・読込・フォーム一括保存・削除・列移動・並替と保護処理を追加した。`Cargo.toml` と `Cargo.lock` に承認済みのrusqlite 0.40.2 bundled構成を反映し、依存取得・buildを実行した。旧checkoutの内容や旧modelは参照・流用していない。
- 実装前にlauncher-started sessionの実local Bashで環境記録・launcher・cwdと境界を確認した。`STORE_IMPLEMENTATION_GUARDS_OK`。launcher/profile/権限変更、nested launcher、delegation、Git操作は行っていない。
- 保存先は明示projectの `.kanban-tui/board.sqlite3`。projectの親を探索せず、通常openはDBを作らない。新規作成APIは既存DBを上書きしない。UIの作成確認は後続の呼出側の責務。既存DBは読取専用transactionでschema・識別子・整合性・保存値を検証し、そのsnapshotを保持したまま読書き接続の検査へ引き継ぐ。通常保存用接続が読取専用に降格した場合も拒否する。
- 非待機の `board.lock` はStoreの生存中保持し、終了時にlockファイルを削除しない。DB/lock/directoryのidentity、DBのmetadata、同一接続のdata_versionを検査し、外部変更検出後は停止する。正常な自操作のmetadata以外に競合基準を自動更新しない。専用lockに従わない任意の外部writer・raw書換え・path raceを完全排除する保証ではない。
- 通常open/save/createは復旧中断marker `recovery.pending` を内容にかかわらず拒否する。非空journalやWAL/SHMも保守的に復旧確認が必要な状態として拒否し、hot/coldの推測やSQLiteの自動復旧を行わない。markerだけ残りDBが不在でも空DBを新規作成しない。markerの生成・保全・適用・再開プロトコルは未実装であり、この存在検査を明示復旧の完成とは扱わない。
- `BEGIN IMMEDIATE` と明示rollbackによりフォーム・全項目・順序を一括更新する。保存APIは検証済み入力を借用し、失敗時に消費しない。commit/rollbackまたはcommit後の検査で結果を確定できなければ `Uncertain` として停止し、DB不変の断言・自動再試行をしない。確定表示とドラフト保持のUI接続は後続。
- `cargo test --all-targets` は17件成功（既存model 7件、容量失敗のstore unit 1件、実SQLite integration 9件）。フォーム全体の再読込、削除ID非再利用、優先度と手動順序の独立、項目置換とcascade、範囲外操作のrollback、非対応/不正DBのbyte保護、外部commit・DB/lock差替え、使用lock、外部readerによるCOMMIT BUSYとrollback、中断markerによる停止、既存DBの非上書きを確認した。容量失敗はSQLiteのmax_page_countによるSQLITE_FULL注入であり、実filesystemのENOSPC試験ではない。不正DB fixtureは制約違反を意図的に作る接続だけ外部キー検査を無効化し、通常保存の制約は維持した。
- 使い捨てのRust consumerから実Storeを実行し、1,000タスク・各100項目を保存し、タイトル・説明（改行/NULを含む）・全項目文言とチェック状態を照合した。列移動後もIDを保持し、再openで読戻した。debug buildで全作成12,119ms、全読込122ms、再open＋読込387ms。作成時間は1,000回の個別transactionの合計であり、UI起動・検索・編集応答の測定や合意済み性能閾値ではない。
- 同consumerで別processのopenをLockedとして拒否し、DBを0444にしたopen拒否後もDB bytesが同一であることを確認した。実SQLite writerを未commitの書込み途中でSIGKILLし、有効なjournal headerを持つ非空hot journalを残した。その状態でStore::openがRecoveryRequiredとなり、DBとjournalの全bytesが前後同一であることを確認した。`CROSS_PROCESS_LOCK_OK`・`READ_ONLY_BYTES_PRESERVED_OK`・`SIGKILL_HOT_JOURNAL_BYTES_PRESERVED_OK`・`STORE_CONSUMER_SMOKE_OK`。組込みSQLiteは3.53.2。一時consumer sourceとfixtureは削除済み。
- 最終の `cargo fmt --all`・`cargo test --all-targets`・`cargo clippy --all-targets -- -D warnings` は成功。バックアップ・復元・明示復旧の実行、CLI/TUI、電源断、実storage故障・全障害ケースの保証は含まない。Statusと受入完了チェックは変更しない。

### 保存コアの簡素化: 独自復旧の延期・SQLエラー統合・外部監視の撤去

- 利用者は独自DB復旧を1.0後へ延期し、SQLエラーを一分類にまとめ、外部toolによるDB操作を対象外とする整理を承認し、コード以外を含めた反映を指示した。この記録と現行spec・ADR 0002を現在の方針とし、上記の読取専用事前検査・sidecar拒否・外部変更検出・復旧markerの記録は履歴として保持する。
- 実装前に実local Bashでrepo cwd、環境記録の可読性、launcherの可読性・実行可能性、NoNewPrivs=1・Seccomp=2を確認した。外部profileのread-openと旧projectへの匿名openはEACCES、repoへの匿名openは成功後close。`ALL_GUARDS_OK`。launcher/profile/権限の変更、nested launcher、delegation、旧checkout内容の参照、Git操作、依存追加・取得は行っていない。
- `src/store.rs` と `src/store/files.rs` から読取専用事前検査・snapshot引継ぎ、baseline/data_version/identity監視、sidecar一律拒否、未実装の復旧marker guardを削除した。既存DBはCREATEなしの読書き接続で開き、SQLite標準のhot journal rollbackを許可してから形式・整合性・保存値を検査する。未知schemaへのアプリによる更新や自動移行は行わないが、形式検査前の標準rollbackによるDB/journalのbyte変更は許可する。
- rusqlite由来の失敗を元エラーを保持する `Error::Sql` に統一し、`Busy`・`Conflict`・`RecoveryRequired` は削除した。ボード使用lockの `Locked`、読取専用拒否、形式・入力エラーはSQL分類とは区別する。使用lockの生存期間、BEGIN IMMEDIATE、明示rollback、入力の借用、結果不明時の `Uncertain` とStore停止は維持する。SQLiteが操作失敗時にtransactionを自動rollbackした場合は元のSQLエラーを返し、commit失敗後にtransactionが既に終了して結果を断定できない場合は停止する。
- `cargo fmt --all`、`cargo test --locked --offline --all-targets`、`cargo clippy --locked --offline --all-targets -- -D warnings` は成功。テストは15件（model 7件、store unit 1件、実SQLite integration 7件）。外部変更検出・marker拒否の3件を削除し、実writer processを未commit更新中にSIGKILLした後、dirty DBと非空journalから通常Storeのopenでフォーム全体を確定済み内容へ戻し、再保存・再openできる回帰テストを追加した。BUSYは分類専用variantではなく元SQLite codeを確認する。SQLITE_FULLはmax_page_countによる注入であり、実filesystemのENOSPCの証明ではない。
- 別の使い捨てRust consumerから実Storeを実行した。日本語・改行・NUL・チェック状態を持つフォームを作成・編集し、並替と列移動後の全内容を再openで照合した。別processのopenはLockedで拒否。SQLite writerを未commit・dirty pageのdisk spill後にdestructorなしのexit(77)で終了し、DBの変化と非空journalを確認してから通常Storeをopenした。元のフォーム全体が復元されjournalが消え、新規保存・削除・再open後も内容とID継続性を確認した。`CROSS_PROCESS_LOCK_OK`・`FORM_ORDER_REOPEN_OK ids=1,2`・`NATIVE_CRASH_ROLLBACK_AND_RESUME_OK id=3`・`SIMPLIFIED_STORE_CONSUMER_OK`。一時consumer sourceとfixtureは削除済み。
- specのUS38–40・AC07・範囲・検証方針、ADR 0002、ticket 09と12へ現在の境界を反映した。原資料保全・コピー側修復・修復候補適用・明示再開は延期するが、SQLite標準rollbackとバックアップ復元の退避・中断保護（AC08、ticket 10–12）は維持する。バックアップ・復元・CLI/TUIの実装、実filesystemの容量不足・permission失敗の今回の再検証、電源断・実storage故障は今回の検証に含めない。schema・依存version・featureを変更せず、Statusと受入完了チェックは変更しない。

### 1.0の正常系優先: 全操作失敗後停止・起動検査縮小・backup/restore延期

- 利用者が追加簡素化候補を採用したため、現在の方針をspec・ADR 0002・ticket 09–13へ反映した。バックアップ・復元・退避・中断保護（US41–44、AC08、ticket 10–12）は1.0後へ延期し、ticket 13の依存から外した。以前の「AC08を維持」は履歴であり、現在の範囲ではない。恒久的に簡素なエラー処理のままとする判断ではない。
- 実装前にlauncher-started sessionの実local Bashでcwd、環境記録/launcherの可読性、launcherの実行可能性、NoNewPrivs=1・Seccomp=2、CURRENT指定の許可/拒否境界を確認した。`ALL_GUARDS_OK`。profile/launcher/権限変更、nested launcher、delegation、旧checkout内容の参照、Git操作、依存追加・取得は行っていない。
- `src/store.rs` はBEGIN・操作・COMMITのいずれのエラーでも当該Storeを停止し、その後のload/保存を `Stopped` として拒否する。原因別の続行可否判定をなくし、Displayを共通の案内と元の診断詳細へ揃えた。SQLは `Sql` 一分類のまま、rollback失敗等の `Uncertain` は診断用に残す。フォーム検証・入力借用・必要なrollback・commit後だけの確定は維持する。ドラフトの自動ファイル退避・次回起動時復元や原因別の復旧UIは追加しない。
- `src/store/schema.rs` のDDL全文照合・未知オブジェクト列挙・sqlite_sequence事前点検・integrity_check/foreign_key_checkを削除した。open時は識別子・version等だけを確認し、通常loadでフォーム値・列内順序・項目順序を検証する。不要な全データ事前読込を重ねない。同一識別子を残した外部DDL変更の網羅的拒否は保証せず、外部操作は対象外。SQLite制約・外部キー・transaction・標準hot journal rollback・使用lock・非CREATE open・既存DBの非上書きは維持する。schema/version/依存featureは変更しない。
- `cargo fmt --all`・`cargo test --locked --offline --all-targets`・`cargo clippy --locked --offline --all-targets -- -D warnings` は成功。16件（model 7、store unit 1、実SQLite integration 8）。SQLITE_FULL、BEGIN BUSY、COMMIT BUSY、存在しないタスク/範囲外移動での停止・rollback・再openと、実processのSIGKILL後のSQLite標準rollbackを検証した。起動時DDL/孤立FK/採番tableの網羅検査を前提にするfixtureは外し、非対応識別子/versionと通常読込時の不正値拒否を残した。
- 新しいBEGIN失敗テストで、単独実行は成功する一方、process中断テストとの並行実行時だけ破棄直後のopenが `Locked` になる失敗を観測した。並行suiteは9回目で再現し、中断テストを除く30回は成功。fork〜exec間のlock descriptor一時継承を避けるため、integration fixtureの生存期間を共通Mutexで直列化し、通常の並行test harnessのまま全8件を30回連続成功させた（`ISOLATED_FIXTURE_PARALLEL_RUNS_OK count=30`）。製品のlockを弱めたり自動再試行を追加したりしていない。
- 一時Rust consumerを `cargo run --locked --offline --example v1_simplification_smoke` で実行した。作成・編集・列移動・削除・再openで全Boardを照合し、日本語・改行・NUL・チェック状態を保持した。実SQLite接続によるBEGIN/COMMIT BUSYの注入で、共通案内と `database is locked` の詳細、停止後の同一Store再試行拒否、再open後の確定内容不変、入力保持と明示再保存を確認した。通常loadで不正値を拒否して停止し、非対応versionはopenで拒否した。`V1_SIMPLIFICATION_SMOKE_OK`。一時consumerとfixtureは削除済み。
- CLI/TUIは今回追加しておらず、実画面の共通エラー表示・フォーム内検証・ドラフト保持は後続接続で確認する。SQLITE_FULLはmax_page_count注入であり、実filesystemのENOSPC/permission試験、電源断、実storage故障、全破損の検出、バックアップ・復元の提供を今回の証拠としない。Statusと受入完了チェックは変更しない。

### CLI: project選択・初回確認・既存DB読込（実対話検証待ち）

- 利用者の次作業指示に従い、`ticket-01/cli` の確認単位として `src/cli.rs` を新規実装し、`src/main.rs` から接続した。標準libraryで引数を処理し、新たなCLI依存は追加しない。`--project <path>` またはcwdを正規化して保存先を表示し、親は探索しない。help、引数不正、存在しないproject、directoryでないprojectを扱う。旧checkout・旧model・旧CLIは参照・再利用していない。
- 利用者はGit除外を「初回作成時のみ設定」とする案を選択した。新規作成ではStore成功後に `.kanban-tui/.gitignore` を内容 `*` で新規作成し、既存の除外ファイルは上書きせず確認を促す。既存ボードを開く場合は除外ファイルの欠落・内容を自動補完しない。project rootのignoreとGit indexは変更しない。既にtrackedなDBが自動除外されないことをhelpと初回作成時に案内する。
- DBが不在の場合だけ、stdinとstdoutの両方が通常端末であることを確認し、保存先の作成確認へ進む。`y` / `Y` のみ作成し、それ以外とEOFは取消。非対話からの自動作成用flagは設けない。既存DBではStore::open/loadを用い、形式不正・読込失敗・使用中等を新しい空DBへの置換で回避しない。load後は3列の件数を表示して終了する。実TUI、CLIからのタスク入力、backup/restoreはこの単位に含めない。
- 作成成功後に除外ファイルの書込み等が失敗すると、作成済みのDBが残る場合がある。エラーを返し、DB・除外ファイル・directoryを自動削除したり、次回openで作成をやり直したりしない。これは保存結果の確認を優先する既存方針に従う。
- 実装前に環境記録・launcherを読み、実local Bashのcwd、prerequisite可読性・実行可能性、NoNewPrivs=1 / Seccomp=2、CURRENTの環境変数と許可/拒否境界を確認した。`ALL_GUARDS_OK`。launcher/profile/権限の変更、nested launcher、delegationは行っていない。
- `cargo fmt --all`・`cargo test --locked --offline --all-targets`・`cargo clippy --locked --offline --all-targets -- -D warnings` は成功。19件（既存16件＋実CLI integration 3件）。追加テストは、pipeの `y` で作成しないこと、既存の不正DBを置換せず除外ファイルも作らないこと、cwdの親にボードがあっても探索しないことを確認する。
- 実CLIの対話smokeを試みたが、Pythonの `os.openpty()` 自体が `PermissionError: [Errno 13] Permission denied` となり、CLIを起動する前に停止した。この経路での実行を繰り返したり、host/daemon・mock端末判定・端末必須条件の緩和で拒否を迂回したりしていない。**初回のy/取消/EOF、初回の除外ファイル作成と既存ファイル非上書き、出力だけredirectした場合の拒否、確認待ちの間のDB作成競合は実対話で未検証**。対話検証には、host側で正規にPTY利用条件を整えて必要なら新launcher sessionで境界を再確認するか、利用者の実端末での確認が必要。権限を自動拡大しない。
- 現権限で到達可能な経路は別の一時fixtureで実CLIを実行し、`CLI_NONINTERACTIVE_SMOKE_OK_FIXTURES_REMOVED` を得た。helpと引数拒否、pipeのyから作成しないこと、cwd/絶対/相対path・日本語/空白/non-UTF-8 pathでの既存DB読込、親を探索しないことを確認した。既存ボードの除外ファイルが無い場合と独自内容の場合に変更しないこと、fixture Gitのtracked DBとindexのbytes不変、root ignore不変を確認した。2件のタスクを持つDBは検証用SQLで準備し、実CLIで未着手1件・作業中1件・完了0件を観測したもので、CLIからのタスク作成の証拠ではない。
- 同じ実CLI smokeで、不正DB・非対応version・実permission 000のDB・別processが使用lockを保持する場合を拒否し、各fixtureのDB bytesを保持した。使用lock解放後の再openは成功した。SQL fixtureの準備・fault injectionは、外部toolからのDB操作を製品要件へ戻すものではない。両smokeの一時fixtureは自動削除され、検証用source fileは作成していない。
- 変更はbinary入口・CLI・CLI integration tests・spec・本Comments。model/store/schema/依存、private環境記録、launcher/profileを変更していない。開発repositoryのGit操作・commit・push、依存取得・install/updateも行っていない（実Git index確認は自動削除するfixture内のみ）。実対話検証が残るため、この確認単位の完了と受入完了は宣言せず、Status・受入チェックは維持する。

### CLI初回起動: 利用者の実端末での正常系確認完了

- 利用者はsandbox権限を変更せず、手元の端末で確認する方法を選択した。ビルド済みbinaryを使い、`.nono-tmp/cli-manual.XXXXXX` 配下の専用projectで確認する手順を提示した。利用者から「2〜5すべて期待どおり」と報告を受けた。以下は利用者による実端末の確認結果であり、agentの自動PTY実行結果ではない。
- 手順2では `n`、空入力のEnter、空行でのCtrl+Dによる取消と `.kanban-tui` の未作成を確認。手順3では `y` による初回作成、3列すべて0件の読込、DBの存在、作成された `.gitignore` の内容 `*` を確認。手順4ではprojectをcwdとした再起動で作成確認を繰り返さず、同じ保存先を読み込むことを確認。手順5では既存の独自 `.gitignore` がある別projectで `Y` による作成、注意表示、3列すべて0件の読込、既存設定の保持を確認した。
- これによりCLIのproject選択・初回確認・既存DB読込の正常系確認単位を完了とする。ticket全体は実TUI・タスク作成・再起動確認が残っており、Status・受入チェックは変更しない。出力だけredirectした場合の拒否と確認待ちの間のDB作成競合は、この手動手順では検証していない。sandbox内のPTY割当て拒否も未解消であり、将来のTUI検証で利用可能とみなさない。
- 今回の変更はspecと本Commentsへの確認結果の記録のみ。編集前の実local Bash guardは `ALL_GUARDS_OK`。利用者報告の再現目的で既知のPTY拒否を再実行せず、製品code、権限、launcher、依存、Gitには変更を加えていない。手元端末の確認用directoryは削除を指示しておらず、保持したままとする。

### 表示専用ボードTUI: 実装・自動検証完了、実端末確認待ち

- 利用者は、3列と保存済みタスクの表示・矢印/hjkl選択・日本語help・終了・小さい端末での停止/再開・端末復元までの確認単位を承認した。作成・編集・削除・検索・DB書込みは追加しない。通常起動をTUIへ切り替え、既存DBの件数だけを表示して終了する経路は廃止する。既存DBでもstdin/stdoutの両方が通常端末であることをTUI開始前に確認する。引数helpは非対話でも利用できる。
- 依存は `ratatui = { version = "=0.30.2", default-features = false, features = ["crossterm"] }` と `crossterm = "=0.29.0"`（既定feature）を提示し、必要な間接依存の取得を含めて利用者の明示承認を得た。公式 https://ratatui.rs/installation/ と https://ratatui.rs/installation/feature-flags/ で対応backend・Rust 1.88以上・feature構成を確認。実測Rust 1.98.1/Cargo 1.98.1をそのまま使い、`cargo check --offline --all-targets` で解決できたためnetwork fetchは不要だった。既存rusqliteの指定は変更しない。旧checkoutのmanifest/lockを参照・コピーせず、toolchain install/updateも行っていない。
- 実装前の実local BashでCURRENTのcwd・環境変数・NoNewPrivs=1/Seccomp=2・prerequisite可読性/実行可能性とfilesystemの許可/拒否境界を確認し、`ALL_GUARDS_OK` を観測した。launcher/profile/権限変更、nested launcher、delegation、既知のPTY拒否の再試行やhost/daemon経由の迂回は行っていない。
- `src/tui.rs` に表示と入力状態をまとめ、`src/cli.rs` からload済みBoardを渡す。タイトル・優先度（高/中/低）・チェック完了数/総数と列件数を表示し、列内の保存順を保つ。カード文言は読込snapshotから一度だけ準備する。操作対象の列は二重枠、各列の選択タスクは `>` と反転で示し、色に依存しない。長いタイトルは列幅で切り詰める。矢印/hjklは端で停止し、空列で上下移動しても選択を作らない。選択に追従してスクロールし、列ごとの選択位置を保持する。
- `?` で実装済み操作だけのhelpを表示し、Esc/`?` で戻る。80列×24行未満では縮小案内を表示し、選択とhelp操作を止める。広げると直前の列・選択・help状態で再開する。q/Ctrl-Cによる終了はhelp表示中や小さい端末でも可能。key releaseと未対応修飾キーによる操作を無視する。TUIの生存中はStoreを保持して二重起動防止lockを維持する。
- 端末処理はRatatuiの初期化・panic hook・復元を使用する。初期化やイベント/描画がエラーでも復元を試み、通常の返却時にはcursor表示も試みる。実端末での復元成功、panic/描画/入力の障害注入、signal強制終了時の復元は今回確認していない。SIGKILL等での復元保証は追加しない。
- 最終的な `cargo fmt --all -- --check`、`cargo test --locked --offline --all-targets`、`cargo clippy --locked --offline --all-targets -- -D warnings` は成功。恒久テスト21件（model 7、store unit 1、TUI 1、store integration 8、CLI integration 4）。追加したTUIテストは末尾までの選択・スクロール、空列での境界、help/小さい端末での選択停止と再開を検証する。CLIテストは有効な既存DBでも非端末起動を拒否し、DB/除外設定を変更せず使用lockを解放することを確認する。`cargo build --locked --offline` も成功。
- 一時consumerを `cargo run --locked --offline --example board_display_smoke` で実行し、実Storeで3列に作った日本語タスクを80×24のTestBackendへ描画した。優先度3種・チェック1/2・3列の件数・help・列選択・79×23での停止・100×30への再開・Ctrl-Cキーの終了判定、表示によるDB bytes不変、表示中の使用lock保持を確認した。実binaryでも非端末起動拒否・終了後のlock解放・helpの成功とANSI出力なしを確認し、`SMOKE_OK` を観測した。一時consumerとSQLite fixtureは削除済み。このbuffer出力は実端末の画面・キー受信・resize event・端末復元の証拠ではない。
- 実端末では専用の `.nono-tmp/tui-check.XXXXXX` projectで、yから空の3列表示、列選択、日本語help/復帰、80×24未満での案内と拡大後の選択保持、q終了と再起動時の確認省略、Ctrl-C終了、終了前後の `stty -g` 一致と通常の入力echoを確認いただく。今回のTUI確認結果はまだ受領していないため確認単位全体の完了を宣言しない。タスク入力/保存/再起動も未実装なのでStatus・受入チェックは維持する。
- 変更はCargo manifest/lock・binary入口・CLI・TUI・テスト・spec・本Comments。model/store/schema/DB versionとprivate環境記録は変更していない。開発repositoryのGit操作・commit・merge・pushは行っておらず、branchは前作業で作成済みの `ticket-01/tui` のまま。

### 表示専用ボードTUI: 利用者の実端末での正常系確認完了

- 利用者から、提示した手順「1〜6すべて期待どおり」と報告を受けた。専用projectでのyによる初回作成と空の3列表示、矢印/h/lによる操作対象列の移動と空列での上下操作、日本語helpとEsc復帰、80列×24行未満での縮小案内と拡大後の列保持、q終了、再起動時の作成確認省略、Ctrl-C終了、終了前後の `stty -g` 一致と通常の入力echoを確認済みと記録する。これは利用者の実端末による確認結果であり、agentの自動PTY実行結果ではない。
- 空ボードの表示・選択・help・resize・通常終了と端末復元の正常系確認単位を完了とする。タスク入りボードの実画面/実スクロール、初期化/描画/入力エラーやpanicでの端末復元はこの手順の確認対象ではない。以前のbuffer smokeと実端末の確認範囲を混同しない。タスク作成・保存・再起動の受入確認は残るため、ticket全体のStatus・受入チェックは変更しない。
- 今回はspecと本Commentsへの結果記録のみ。編集前の実local Bash guardは `ALL_GUARDS_OK`。利用者報告の再確認目的の実行、test/build、既知のPTY拒否の再試行、製品code/依存/権限/launcher/Gitの変更は行っていない。利用者の確認用directoryも削除していない。

### タイトルのみのタスク作成: 実装・buffer/実DB確認、実端末確認待ち

- 利用者は、選択列でタイトルのみを入力・保存し、再起動後の保持まで確認する単位を承認した。優先度は中、説明は空欄、チェック項目は0件。説明・優先度・チェック項目の入力、編集・削除・列移動・検索は今回追加しない。
- 実装前に現行環境記録とreadableなprofileを確認し、実local BashでNoNewPrivs=1/Seccomp=2、repo匿名書込成功、profile・legacy・reviewsの書込拒否を確認した（`ALL_GUARDS_OK`）。profile・権限・起動条件は変更していない。
- `src/tui.rs` に作成フォームと保存処理を追加し、CLIから生存中のStoreを借用する。nで開き、選択列末尾へEnterで保存、Escで取消、Backspaceで末尾削除。入力中のq/hjkl/?は文字として扱う。小さい端末ではドラフトを保持して入力を停止する。Ctrl-Cは終了し、未保存入力が失われることを案内する。
- model検証エラーではタイトルを保持して修正可能。Storeへの保存と再読込が成功した後だけフォームを閉じて新規タスクを選択表示する。保存/再読込失敗では入力と共通案内・診断詳細を保持し、Enterを含む後続のDB操作を停止する。失敗画面のEsc/Ctrl-Cは終了。commit後の再読込失敗も成功表示せず、DB不変を断言しない。ドラフトの自動退避・再起動時復元は追加しない。
- 初回検証はリンカーが `/tmp` の一時ファイル作成をPermission deniedで拒否されて停止した。`nono why --self --path /tmp --op write` はALLOWEDを返し、原因は未確定。権限を変更せず既存のrepo内 `.nono-tmp` をTMPDIRに指定した実行で `cargo test --locked --offline --all-targets` 23件、`cargo clippy --locked --offline --all-targets -- -D warnings`、`cargo build --locked --offline` が成功。`cargo fmt --all` も実行した。
- 恒久回帰テストは、空白だけの入力保持→取消、q/?を含む日本語タイトルの保存と再open、選択列の保持、未確定ドラフトの取消、BEGIN BUSY時の入力保持・虚偽の表示更新なし・再試行禁止を確認する2件を追加した。
- 一時consumerで実入力handlerと80×24のTestBackendを使い、フォーム・保存後ボード・BUSY失敗画面を描画した。日本語・前後空白・q/?、Backspace、縮小時の保存停止と入力保持、取消、実SQLite保存・再open、優先度中/説明空欄/項目0件、失敗時の診断と入力保持・再保存禁止を確認し、`TITLE_CREATION_BUFFER_STORE_REOPEN_SMOKE_OK` を得た。実binaryの `--help` も成功した。consumer初回はBufferのDisplay未実装でcompile失敗し、次は全角文字の後続セルを誤って文字列化したassertionで失敗した。全角セル幅を考慮した抽出に直して成功したもので、失敗を成功扱いしない。
- 一時consumerと失敗分を含むfixtureは削除する。既知のPTY割当て拒否を再試行せず、今回のbuffer出力を実端末のキー受信・日本語IME・描画・再起動表示・端末復元の証拠とは扱わない。実端末ではn→空入力保存エラー→日本語入力→保存→終了/再起動保持、取消後にタスクが増えないことを確認いただく。実端末確認前にticket全体の完了・受入チェックを変更しない。依存・model/store/schema・sandbox設定・Git commit/pushは変更していない。

### タイトル作成の実端末確認完了・操作対象列だけの選択強調へ修正

- 利用者から、直前に提示した実端末操作が「全てＯＫ」と報告を受けた。専用projectの初回作成、作業中列での空入力保存エラー、日本語タイトル入力・保存表示、入力取消でタスクが増えないこと、終了・再起動後のタイトルと列の保持を確認済みとして、対応する受入項目2件をチェックした。これは利用者の実端末報告であり、agentによる再実行ではない。その他の受入項目とStatusの全体判定は今回変更しない。
- 同時に「各列でタスクが1つずつ光るのは気になる」との指摘を受けた。各列のListStateの選択を全列で描画していたためであり、今後の機能追加待ちとはせず今回修正した。操作対象列だけに反転と `>` を表示し、非操作列は選択なしの一時ListStateで描画する。記憶済みの選択位置・スクロール位置は変更せず、戻った際に復元する。記号分の余白は全列に確保し、列切替でタイトルの横位置がずれないようにした。操作helpも同じ説明へ更新した。
- 編集前に現行環境記録・readableなprofileを読み、実local Bash guardは `ALL_GUARDS_OK`。既存sandbox sessionを継続し、profile・権限・起動条件は変更していない。
- 恒久回帰テストは修正前に `column 1 reversed highlight` で失敗した。修正後は操作対象列だけの反転/記号、列移動、非操作列の選択・スクロール保持、戻った際の復元を確認して成功。実Storeに各列の日本語タスクを保存した一時consumerでも実入力handlerと80×24のTestBackendを動かし、3列を順に選択して反転列が `[0]` → `[1]` → `[2]`、記号は常に1件であることと描画内容を確認し、`ACTIVE_COLUMN_HIGHLIGHT_SMOKE_OK` を得た。実端末表示の証拠とは扱わない。
- `cargo fmt --all` 実行済み。一時consumer込みでは28テストが成功した後、そのconsumerだけのClippy needless_range_loopで停止した。smoke確認済みのconsumerと失敗した回帰テストのfixtureを削除し、最終製品targetで `cargo test --locked --offline --all-targets` 24件、`cargo clippy --locked --offline --all-targets -- -D warnings`、`cargo build --locked --offline` が成功した（TMPDIRは既存repo内 `.nono-tmp`）。
- 今回の強調修正後の実端末表示は未確認。既知のPTY拒否は再試行していない。製品変更はTUIの描画・help・回帰テストだけで、保存内容・依存・schema・sandbox設定は不変。Git commit/pushは行っていない。

### レビュー質問対応: 非端末起動エラーのhelp誘導を削除

- 利用者の明示承認により、`src/cli.rs:81` の末尾 `（--help を参照）` のみ削除した。端末必須条件と引数helpは変更しない。レビューコメントは保持する。
- 編集前に現行環境記録・profileを読み、実local BashでCURRENTの許可/拒否境界を確認した（`IMPLEMENTATION_GUARDS_OK`）。profile・権限・起動条件は変更していない。
- `cargo build --locked --offline` 成功。一時consumerで実Storeから専用ボードを作り、実binaryを非端末で起動した。終了失敗と `TUIの起動にはstdin・stdoutともに通常の端末が必要です` の表示、help誘導がないことを確認した（`TERMINAL_MESSAGE_SMOKE_OK`）。一時consumer・ボードは削除済み。恒久的な文言固定テストは追加しない。
- graphify生成物はレビュー中の固定を維持し、再生成していない。この変更によりCLIの記録済みhashとは一致しないため、現在のCLIについて生成物は古い。新しいレビュー準備完了とは扱わず、解説は実コードを根拠に継続する。

### レビュー質問対応: 画面側のDB操作停止フラグを明確化

- 利用者の明示承認により、`BoardView.stopped` を `db_operations_stopped` へ改名した。初期化・操作制限・失敗時更新・描画・既存テストの参照を更新し、動作と `Store.stopped` は変更しない。tuicrコメントは保持する。
- 編集前に環境記録とprofileの可読性、CURRENTの許可/拒否境界を確認した（`IMPLEMENTATION_GUARDS_OK`）。既存sandbox sessionを継続し、権限・profile・起動条件は変更していない。
- `cargo test --locked --offline --all-targets` は24件成功。既存の実SQLite保存失敗テストを含む。改名のみのため新しいテストや実端末smokeは追加していない。
- graphify生成物は再生成せず固定を維持した。今回のTUI変更も未反映のため、現在のソースの根拠として利用せず、実コードで解説を継続する。

### レビュー質問対応: カード表示用の変数名を明確化

- 利用者の明示承認により、`src/tui.rs:86-97` の `cards` 内のローカル変数 `draft` を `fields` へ改名し、その参照4箇所も更新した。未保存データという誤解を避けるための命名変更のみで、動作・モデル型・`as_draft()` APIは変更しない。tuicrコメントは保持する。
- 編集前に環境記録・profileの可読性とCURRENTの許可/拒否境界を確認した（`IMPLEMENTATION_GUARDS_OK`）。sandbox設定・起動条件は変更していない。
- `cargo test --locked --offline --all-targets` は24件成功。改名のみで、新規テスト・実端末smokeは追加していない。
- graphify生成物は再生成していない。現在のソースとは対応しないため、解説は引き続き実コードを根拠とする。

### レビュー質問対応: タイトルの共通上限を39 charに統一

- 利用者が「入力上限も39個」を選び、タイトル共通ルールへの適用と想定動作を承認した。modelの共通検証は空白・結合文字を含むRust `char` 39個を上限とする。40個以上は `TitleError::TooLong` で拒否し、ドラフトを保持する。既存DBの長いタイトルもloadで拒否し、自動切詰め・移行はしない。
- TUIでは40個目を追加せず「タイトルは39文字まで」を表示する。Backspaceで警告を解除して再入力できる。末尾表示用のchar走査・byte境界計算を削除し、タイトル全体をフォームに渡す。共通定数を入力と保存エラー表示で共有する。依存・schema・sandbox設定・tuicrコメントは変更しない。
- 編集前に環境記録・profileの可読性とCURRENTの許可/拒否境界を確認した（`IMPLEMENTATION_GUARDS_OK`）。既存sandbox sessionを継続した。
- `cargo fmt --all` と `cargo test --locked --offline --all-targets` を実施し、27件成功。追加3件はmodelのASCII/日本語/結合文字境界と入力保持、TUIの上限拒否→削除→再入力→保存、SQLite再読込と上限超過の保存値を黙って変更しないことを確認する。
- 一時exampleで実入力handler・Ratatui TestBackend（80×24）・SQLiteを接続した。日本語39個すべての描画、40個目拒否と警告表示、Backspaceで解除、再入力・保存・再openで39個保持を確認した。一時exampleは削除済み。実端末の表示・入力は未確認で、既知のPTY拒否は再試行・迂回していない。
- graphifyはこの記録を含む現在のコード・資料の増分更新と鮮度照合を行う。結果は `graphify-out/REVIEW_FRESHNESS.json` と作業報告を参照する。更新に失敗した場合はレビュー準備完了と扱わない。

### レビュー補足対応: タイトル上限を入力時ではなく保存時に検証

- 利用者が「入力できる」は「保存できる」の意味だったと訂正し、入力欄には記述でき、決定時に警告して保存を拒否する方式を指定した。直前の40個目拒否を撤去し、文字入力は末尾への追加と警告解除だけにする。共通モデルの39 char上限と既存DBの検証は変更しない。
- Enter時の既存共通検証により、上限超過では入力全体を戻して警告し、DBへ書き込まず編集を継続できる。Backspaceで修正後に再度Enterで保存する。依存・schema・sandbox設定・tuicrのコメントと状態は変更しない。
- 実装前の環境記録・profile可読性とCURRENT境界確認は成功した。`cargo fmt --all`、`cargo test --locked --offline --all-targets`（27件成功）、`cargo clippy --locked --offline --all-targets -- -D warnings` が成功した。既存TUI境界テストを保存時拒否・全文保持・DB未作成・修正保存の回帰テストへ更新した。
- 一時exampleで実handler・Ratatui TestBackend（80×24）・SQLiteを接続し、日本語40文字の保持、Enter前の警告なし、Enter後の警告描画・DB空・全文保持・編集継続、Backspaceで39文字へ修正して保存・再open後の一致を確認した。描画検査は最初に全角セルの空白を除かず比較して失敗し、検査側で空白セルを除いて確認した。実端末の入力・描画は未検証。既知のPTY拒否を再試行・迂回しない。
- 表示は既存の枠内クリップを維持する。80列では全角39文字が見え、40文字目もドラフトには残る。長い入力の横スクロールや末尾切出しは追加しない。一時example・検証fixtureは作業後に削除する。
- このコード・資料を含むgraphifyのプロジェクト全体増分更新とmanifest照合の結果は `graphify-out/REVIEW_FRESHNESS.json` および作業報告を参照する。ticket全体のStatusは変更しない。

### 合意した外部ライブラリの採用: タイトル編集・CLI・エラー型

- 利用者との設計確認と「次へ」に基づき実装した。実装前に環境記録とprofileを読み、同じsandbox sessionの許可/拒否境界を再確認した（`IMPLEMENTATION_SANDBOX_GUARDS_OK`）。process ancestryは `omp <- nono <- bash <- zsh <- herdr`。sandbox設定・旧checkout・tuicrのコメント/状態は変更しない。
- `ratatui-textarea =0.9.2`（既定crossterm）、`clap =4.6.7`（既定feature、deriveなし）、`thiserror =2.0.21`（既定feature）を追加しCargo.lockを更新した。タイトルは単一行の途中編集・選択・横スクロール・Undo/Redoに移行し、独自の末尾専用入力を置き換えた。Ctrl-C/X/VはOS非連携のアプリ内部クリップボードを使い、コピーは選択を保持する。フォーム中のCtrl-Cは終了せず、フォーム外はhelp中も終了する。履歴はフォーム単位、クリップボードは起動単位。
- 保存時の39 char検証を維持し、検証失敗では同じeditorを保持する。DB失敗では編集・保存・Undo/Redoを停止し、移動・選択・コピーとEsc終了を許可する。小さい画面でも同様に編集・保存を止め、コピー・Escを妨げない。CR/LFを含むbracketed pasteは入力・選択・履歴を変更せず全体拒否する。対応イベントを送らない端末へのタイミング推測は追加しない。Unicodeスカラー単位と選択置換2段階Undoは合意したライブラリ仕様を使う。
- clap標準へ切り替え、`--project=<path>` と非UTF-8 pathを扱う。help終了0、英語の引数エラーはstderr/終了2、アプリの実行時エラーは従来どおり終了1。既存のproject選択・初回作成確認・DB失敗時保全・Git除外方針は維持した。thiserrorはsource/Fromの定型実装だけを置き換え、手書きDisplay・共通接頭辞・停止方針を残した。
- `cargo fmt --all`、`cargo test --locked --offline --all-targets` は47件成功、`cargo clippy --locked --offline --all-targets -- -D warnings` は成功した。初回検証でclapの値欠落時helpを成功とする誤ったテスト期待と、既存sourceがBox型を返す点を誤ったテストを修正した。ライブラリの標準動作や既存エラー契約をそのために変更していない。
- 一時exampleで実handler・80×24 TestBackend・SQLiteを接続し、途中編集、選択維持コピー、フォーム間クリップボード、Undo/Redo、改行貼付の全体拒否、40文字保存拒否→39文字修正→保存/再open、警告とタイトルのbuffer描画を確認した。全角セルの空白を除く検査側の修正後に成功した。入れ子Uncertainでも共通接頭辞が一度だけとなることを確認した。実binaryでもhelp終了0、`--project --help` の値欠落と重複指定の終了2/英語stderrを確認した。一時exampleとそのfixtureは削除した。
- 実端末の入力・字幅・横スクロールの見え方、通常/異常終了時のbracketed paste解除と端末復元は未検証。既知のPTY拒否は再試行・迂回しない。graphifyは再生成しておらず、この変更後のコード・資料に対して古い。現在の実装と検証結果は実コードと上記の実行を根拠とする。ticket全体のStatusは変更しない。

### Small-terminal correction during the human-review walkthrough

- The user proposed and approved hiding the input field below 80 columns or 24 rows and accepting only cancellation/exit operations. This explicitly authorizes the related implementation and documentation correction during the otherwise paused review. Earlier comments allowing undersized form navigation, selection, or copying are superseded by this policy.
- `src/tui.rs` now checks size before handling any form editor action. Only unmodified Esc is accepted: cancel a normal form without exiting, or exit when DB operations have stopped. Outside forms, q/Ctrl-C exit remains available. The warning-only display hides the input widget and retains the DB-stop/discard warning when applicable; diagnostic details remain available after size recovery.
- Resizing itself preserves the draft, cursor, selection, Undo/Redo history, and internal clipboard. All other form keys and paste events are ignored while undersized. At a usable size, a DB-failed form remains read-only, with its existing navigation, selection, copying, and Esc-exit behavior unchanged. Updated the in-app help, spec US34/current implementation notes/AC06, and issue 08 to match.
- Before implementation, the environment record and all three local profiles were readable. The existing PTY-profile session and its repository-write, protected-profile/legacy/tuicr denial, and required-skill read boundaries were checked successfully (`IMPLEMENTATION_GUARDS_OK`). No profile, dependency, schema, Git operation, or review-state change was made.
- `cargo fmt --all` succeeded. The first Cargo verification attempt stopped before running tests because the linker could not create a temporary file in `/tmp` (Permission denied). `nono why --self --path /tmp --op write` returned ALLOWED, so a nono-specific cause was not confirmed. With the previously used repository-local `TMPDIR=.nono-tmp`, `cargo test --locked --offline --all-targets` passed all 37 tests, `cargo clippy --locked --offline --all-targets -- -D warnings` passed, and `cargo build --locked --offline` succeeded without changing permissions.
- A disposable byte-controlled PTY harness launched the actual debug binary against a temporary project and changed the PTY dimensions with TIOCSWINSZ/SIGWINCH. At 79×24 and 80×23, output showed only the warning/permitted action and omitted the draft. Navigation, selection, copy/cut/paste, Undo/Redo, text, Enter, and q did not change the small form or save. At 80×24, the draft reappeared; the previously copied clipboard value and Undo/Redo remained usable, and saving produced exactly `retained-titleseed` in SQLite. Esc canceled another small form without adding a row; q then exited outside the form.
- Holding an external SQLite `BEGIN IMMEDIATE` caused a real save failure (`database is locked`). After shrinking, the DB-stop/exit/discard notice appeared without the draft. Other keys and paste did not exit or write; size recovery showed the same draft and read-only state. Esc while small exited, and SQLite still contained only the previously saved task. A separate small-board session exited via Ctrl-C. Terminal attributes matched their pre-launch values after all three exercised exits (`TERMINAL_RESTORED_OK`; overall `REAL_PTY_RESIZE_SMOKE_OK`).
- Two initial smoke-harness assertions failed because raw terminal escape sequences split Japanese warning text; normalizing ANSI sequences for those assertions resolved the harness errors without changing the app. The disposable harness and its project fixtures were removed after verification. This PTY evidence does not establish IME behavior, every terminal emulator's visual rendering, or abnormal-exit restoration.
- Graphify artifacts were not regenerated and are not evidence for the current changes. The human-review walkthrough still needs a scoped re-review of this correction; no unit approval, ticket completion, or human-review marker is inferred from implementation or automated verification.

### Contextual save-failure guidance approved from a tuicr question

- The user adopted the proposed correction to the shared error message and authorized implementation. `Error::Display` now supplies a generic Japanese operation-failure prefix plus the original diagnostic, without assuming a retained form draft or directing users to check the result before restarting.
- The creation form explains that an error need not mean unsaved, that input is retained only in the running application, and that internal copying is not an OS clipboard transfer and is lost on exit. The ordered guidance is: record needed input outside the app before exiting; exit with Esc; restart the same project; check whether the task exists; reenter only if absent. The undersized-window notice shares this guidance and asks users to enlarge the terminal to inspect their draft. The read-only footer no longer carries the old, incorrectly ordered recovery instruction.
- Store transactions, stop-on-failure behavior, editor permissions, dependencies, schema, sandbox profiles, and tuicr comments/review state were not changed. The mandatory environment record/profile reads, startup ancestry, repository-write allowance, and protected-profile/legacy/tuicr denial checks passed in the existing approved PTY-profile session before implementation.
- `cargo fmt --all`, `cargo test --locked --offline --all-targets` (37 passed), `cargo clippy --locked --offline --all-targets -- -D warnings`, and `cargo build --locked --offline` succeeded using repository-local TMPDIR. The initial format check requested a constant-declaration formatting change; formatting was applied before the successful checks. No wording-pinning tests were added.
- A disposable PTY harness launched the actual binary at 80×24 and injected a real SQLite writer lock. The screen showed the original `database is locked` detail, retained title, complete ordered guidance, and read-only footer without clipping. At 79×24 the draft was hidden and the resize/recovery notice remained visible; restoring 80×24 restored the draft. Enter did not retry after the lock was released; SQLite still contained zero tasks. Esc exited successfully and terminal attributes matched their pre-launch values. A second actual CLI invocation against the locked board emitted only the generic diagnostic, without form-input instructions. The harness and disposable project were removed afterward.
- This smoke covered an unsaved BEGIN failure, not a commit-success/reload-failure or uncertain-commit injection; the warning about possible prior persistence follows the existing create-then-load control flow and Uncertain handling. It does not establish every terminal emulator's visual rendering. Graphify artifacts were not regenerated and are not evidence for this change. Ticket status and human-review approvals remain unchanged.

### Review question follow-up: rename the validated-content read accessor to fields

- The user adopted the proposal and authorized renaming `TaskContent::as_draft()` to `fields()` and the Store's read-only local bindings from `draft` to `fields`. Callers, including the TUI and existing tests, and the API documentation were updated. `into_draft()`, the type structure, validation, and persistence behavior remain unchanged; no compatibility alias was retained. tuicr comments and review state were not changed.
- Before editing, the environment record and all three profiles were readable. Repository anonymous-file creation succeeded, while writes to the protected profile, legacy checkout, and tuicr review directory were denied as expected (`LOCAL_SANDBOX_GUARDS_OK`). The existing approved sandbox session was reused without changing permissions, profiles, or startup conditions.
- LSP references and rename operations omitted some TUI, test, and macro references. The remaining callers were checked against the source and updated. No old accessor name remained in `src`, `tests`, or `docs`.
- `mise exec -- cargo fmt --all -- --check` succeeded. The first test attempt stopped when the linker could not create a temporary file in `/tmp` (Permission denied). `nono why --self --path /tmp --op write` returned ALLOWED, so a nono-specific cause was not confirmed. With the existing repository-local `.nono-tmp` set as TMPDIR, `mise exec -- cargo test --locked --offline --all-targets` passed all 37 tests.
- A disposable consumer was built through mise and exercised creation, editing, and reopening against real SQLite. It confirmed that `fields()` exposes all edited fields, the previous snapshot remains unchanged, and the `into_draft()` followed by revalidation path still works (`FIELDS_RENAME_SQLITE_SMOKE_OK`). The disposable source, executable, and database fixture were removed.
- Graphify artifacts were not regenerated and are not evidence for the current code. Ticket status and human-review approvals remain unchanged.

### Issue 01 remaining work: existing evidence, pending review, and unverified cases

- The user approved the proposed reconciliation of existing Comments, user reports, current implementation, and existing tests, and agreed to append it here. This scope is evidence consolidation only. Existing history, acceptance checkboxes, Status, and human-review approvals remain unchanged. No additional product verification, human review, or next-feature implementation is started.
- An unchecked acceptance item is not evidence of missing implementation. Respect earlier user reports as observations of the version exercised, without extending them to subsequent changes. Conversely, do not require every confirmed normal path to be rerun solely because its evidence is historical. Distinguish source code and test assertions, recorded execution results, and this read-only investigation.

#### Acceptance mapping

| Acceptance item | Existing evidence and current implementation | Remaining treatment |
| --- | --- | --- |
| 1. Target cwd or the explicit project without searching parents | `src/cli.rs` resolves the target and selects storage directly beneath it. `tests/cli.rs` asserts parent-board isolation, explicit-path selection, and non-UTF-8 argument handling. Earlier CLI smoke records cover cwd and absolute/relative paths. | Reconcile the evidence for acceptance assessment rather than classifying this as unimplemented. The current explicit-path test is not itself a real-terminal observation of successfully opening an existing board. |
| 2. First-launch storage display, creation/cancellation, and Git exclusion | `src/cli.rs` displays the location, checks terminal availability, cancels on answers other than y/Y or on EOF, creates a new ignore file, and preserves an existing one. The earlier user-reported CLI confirmation records cancellation, creation, ignore generation, and preservation of a custom ignore file. | Retain that evidence while separating the later TUI connection and clap changes. Do not describe it as a rerun of the complete first-launch interaction on the current configuration. |
| 3. Open existing boards without substituting an empty board for a nonexistent project or unreadable database | The CLI resolves the project and branches on the existing database; Store opens without CREATE. Existing CLI/Store tests assert rejection without replacement of invalid databases, refusal to create over an existing database, and rejection of unsupported identifiers/versions and invalid stored values. Earlier smoke records include unreadable-database rejection. | Consolidate implementation, test, and execution evidence for assessment. Do not generalize byte equality for particular fixtures into an unchanged-bytes guarantee for every open. Changes from SQLite's standard rollback remain permitted by the current spec. |
| 4. Three columns, required-title creation, and no save on cancellation | Checked. The earlier title-creation user report confirms Japanese input, rejection of an empty title, and cancellation without adding a task. | Retain the check. Treat evidence and review of subsequent editor/display changes separately. |
| 5. Real SQLite persistence across exit and restart | Checked. The same user report confirms retention of the title and column after restart. The current TUI updates display state only after both `Store::create_task` and `store.load()` succeed. | Retain the check. Do not describe current source inspection or later narrowly scoped smoke checks as a rerun of the user's restart verification. |
| 6. Real CLI/TUI observation and records of reuse decisions, results, and unverified cases | Existing Comments record the decision to implement the new model/Store/CLI without reusing legacy implementation or tests, real CLI/TUI and SQLite checks, user reports, and unverified boundaries. | Use this consolidation for acceptance assessment. Evidence consolidation and human approval of subsequent changes are separate; this append alone does not change the checkbox. |

#### Pending review

- The textarea/clap adoption, undersized-terminal restrictions, save-failure guidance, and `TaskContent::fields()` rename followed the user's title-creation verification. Each change's recorded tests, PTY checks, and SQLite checks establish only the exercised scope, not human-review approval.
- “Small-terminal correction during the human-review walkthrough” explicitly requires a scoped re-review. The later guidance and accessor-rename records also leave review approvals unchanged. Preserve the original observations while identifying the subsequent changes to review and the current review stage.
- Before resuming human review, read the workflow selected by `AGENT_REVIEW_WORKFLOW` and agree on the stage, scope, and treatment of existing changes. Approval of this consolidation does not authorize review resumption, work-unit approval, ticket completion, Git operations, or implementation of Issues 02/03.

#### Unverified cases and the boundary for additional checks

- Earlier Comments identify stdout-only redirection on first launch and a database appearing while the creation prompt is waiting as unverified. Current terminal checks, Store's non-overwrite behavior, and existing tests are supporting evidence, not proof that these real CLI scenarios were executed.
- Distinguish earlier CLI smoke evidence from real-terminal records for the current post-clap configuration: the complete first-launch creation/cancellation/Git-exclusion interaction, successful opening of an existing board through an explicit project, a nonexistent project, and a database without read permission. State what current tests and code cover; absence of a particular execution record does not automatically imply missing implementation or a mandatory rerun.
- Later real-PTY checks cover size recovery, retained input, and save failure, operation stopping, and exit guidance under a real SQLite writer lock. They do not establish injected commit-success/reload-failure or uncertain-commit behavior, IME behavior, every terminal emulator, or terminal restoration after abnormal exit/panic.
- Do not promote all these unverified cases into mandatory Issue 01 completion criteria. Select any additional checks according to their relationship to acceptance requirements and subsequent changes. Do not import the broader scope of Issue 08 or reinstate custom recovery, backup/restore, external-database monitoring, or exhaustive corruption checks as Issue 01 remaining work.

#### Changes and checks in this consolidation

- Only this Comments section was added and then translated into English at the user's correction. Product code, tests, dependencies, schema, GLOSSARY, ADRs, and sandbox settings were not changed. No new domain concept or design decision required a GLOSSARY or ADR addition.
- Before editing, the environment-selected sandbox and verification workflows and required environment record, profiles, and skills were readable. The user explicitly confirmed the current startup profile as correct. Checks established the intended cwd and startup ancestry, `NoNewPrivs=1`, `Seccomp=2`, anonymous-file creation inside the repository, write denial for protected profiles, the legacy checkout and review store, and package write denial (`ISSUE01_COMMENTS_GUARDS_OK`). The boundary-check run directory was removed. These are pre-edit environment checks, not new product verification.
- No tests, build, formatter, linter, or product CLI/TUI smoke were run for this consolidation. Earlier execution results and Graphify artifacts are not new execution evidence from this investigation.

### Approval boundary: committed changes

- The user explicitly decided to treat the committed content as approved for now. The observed HEAD corresponds to `3f0f980` in the rewritten history; the only uncommitted repository change was the preceding Issue 01 evidence-consolidation section. The textarea/clap adoption, undersized-terminal restrictions, save-failure guidance, and `TaskContent::fields()` rename are therefore no longer pending human approval under this decision. Earlier Comments remain historical records of the approval state at the time.
- This decision is human approval, not new execution evidence, and does not establish that previously unverified scenarios were exercised. Acceptance checkboxes and Status remain unchanged. It does not authorize Git operations or implementation of Issues 02/03.

### Acceptance assessment using existing evidence

- The user authorized assessing the four unchecked acceptance items against existing evidence, updating satisfied checkboxes, and recording remaining unverified cases. This follows the explicit approval of committed content through the revision now identified as `3f0f980`; it does not require a new review of those committed changes.
- All four items are assessed as satisfied on the following evidence. The two previously checked task-creation and persistence items remain checked.

| Acceptance item | Basis for checking the item |
| --- | --- |
| 1. Project selection and isolation | The recorded CLI smoke successfully opened existing boards from cwd and absolute/relative paths and observed no parent search. Current `src/cli.rs` resolves only cwd or the supplied project and derives storage directly beneath it. Current `tests/cli.rs` asserts parent-board isolation and explicit-target selection, including attached and non-UTF-8 arguments; these assertions were inspected, not rerun here. |
| 2. First-launch confirmation, cancellation, and Git exclusion | The user's recorded real-terminal report confirms n, empty input, and EOF cancellation without storage creation; y/Y creation; generated ignore contents; preservation of a custom ignore file; and reopening without repeating confirmation. Current CLI code displays the storage path before confirmation, creates only after y/Y, and creates the nested ignore file without overwriting an existing file. The recorded Git-fixture smoke distinguishes default ignore behavior from already-tracked files and preserves the index and root ignore. |
| 3. Existing-board opening and refusal without empty substitution | Recorded CLI runs successfully opened existing boards and rejected invalid, unsupported-version, and permission-000 databases. The real-terminal reports also confirm reopening and persistence. Current CLI canonicalization rejects a missing project before storage creation, existing database entries take `Store::open`, and open/load errors propagate rather than falling back to creation. The existing invalid-database regression assertion preserves its fixture bytes; this is not a universal byte-preservation guarantee, because the spec permits SQLite's standard rollback. |
| 6. Real CLI/TUI observations and traceable records | Comments record the from-scratch implementation and non-reuse decision, temporary-project CLI runs, user-reported real TUI creation/cancellation/exit/restart, real SQLite persistence, and later actual-binary PTY resize/save-failure checks. The evidence and its limitations are recorded separately from legacy checks, buffer-only observations, and source/test inspection. |

#### Remaining unverified cases

- First-launch stdout-only redirection and a database appearing while the confirmation prompt waits remain unverified real CLI scenarios. Source safeguards and related tests are supporting evidence, not records that these exact scenarios ran.
- No new end-to-end rerun of the complete post-clap first-launch sequence, successful existing-board opening through an explicit project, missing-project rejection, or unreadable-database rejection was performed in this assessment. Earlier execution evidence, current source/test assertions, and approval of the committed changes are the stated basis; none is relabeled as a fresh run.
- Commit-success/reload-failure and uncertain-commit fault injection, IME behavior, every terminal emulator's rendering, and abnormal-exit/panic restoration remain unverified. The recorded writer-lock PTY checks establish the exercised BEGIN-failure path, not those other cases.
- These limits do not leave an identified unmet Issue 01 acceptance item in this assessment. Do not turn them into an exhaustive fault/terminal matrix, import later-issue requirements, or reinstate deferred recovery and backup/restore work.

#### Scope and result

- All six acceptance checkboxes are now checked. Status remains `ready-for-agent`, which denotes specification readiness; this change neither assigns a new triage state nor declares overall ticket completion or authorizes the next implementation scope.
- Only this issue's four checkboxes and appended Comments were changed. No product code, tests, dependencies, schema, spec, glossary, ADR, sandbox permissions, tuicr state, or Git history was changed.
- This was a document/source evidence assessment. No new product tests, build, formatter, linter, or CLI/TUI smoke was run, and no disposable verification data was created.

### Approved 1.0 implementation and verification priority

- The user approved prioritizing normal-use implementation for 1.0 with minimum safeguards: reject invalid input and do not save canceled input; save each operation transactionally without false success; stop after Store failure while retaining input in memory and explaining exit/restart/result checking; reject simultaneous instances, missing projects, unreadable databases, and unsupported formats without empty-board substitution; retain drafts while undersized and restore terminal state on normal exit and handled errors.
- The normal-use feature scope remains unchanged. Cause-specific recovery UI, automatic draft safekeeping/resumption, custom database repair, backup/restore, external-database-change monitoring, and exhaustive fault or terminal/IME coverage are not prerequisites for 1.0. In-memory input can still be lost, and save outcomes can be uncertain; stopping with an explanation does not guarantee automatic recovery.
- The spec now states the implementation and verification priority. Check the changed normal-use path through the real CLI/TUI to persistence and restart where relevant; focus abnormal-path checks on affected data protection, failure indication, and operation stop. Keep useful existing regression tests without requiring every failure scenario to be reproduced at every checkpoint. ADR 0002 already matches this decision and is unchanged.
- This update changes only the spec and this approval record, in English. It does not change acceptance results, ticket status, product code, tests, or Git history, authorize the next implementation scope, or provide new runtime verification evidence. Earlier unverified observations remain unverified.
