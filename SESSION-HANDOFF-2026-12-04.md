# セッション引き継ぎ：2026-12-04

## 目的と現状

リポジトリの `AGENTS.md` から重複と矛盾を取り除き、分量を減らした。更新した指示は [AGENTS.md](AGENTS.md) にある。ルートの [README.md](README.md) からこの引き継ぎを参照している。

## リポジトリの状態

- 作業場所: `/Users/flashingwind/Library/CloudStorage/Dropbox/novel-mirai-kosen/worldbuilding/systems/surimi-scm/tacscm-rs`
- ブランチ: `main`
- 作業開始時と終了時のHEAD: `8a64cb7`。コミットは作成していない。
- AGENTS整理の開始時に報告された変更は未追跡の `AGENTS.md` のみだった。更新後の `AGENTS.md` も未追跡で、この引き継ぎは新規作成、READMEは変更済み。
- 作業開始時点でローカルの `origin/main` は同じSHAを指していた。fetchしていないため、リモートの最新状態とDropboxの同期完了は個別に確認していない。

## 参照資料と確認事項

- 変更前の `AGENTS.md` とルートの `README.md` を読んだ。
- リポジトリ内のMarkdownを検索したが、決定台帳とセッション引き継ぎは見つからなかった。READMEはこのリポジトリを独立したTAC SCM-08再現実装と説明しており、蒲鉾SCM固有の範囲は記載していない。
- yomiyasuの公用文・技術文書向け指針を確認した。リポジトリには `.agents/skills/yomiyasu/SKILL.md` があり、`style-sheet.md` と `.yomiyasu-words/` は見つからなかった。

## 変更内容

- `AGENTS.md` を19,226バイトから4,753バイトに短縮した。
- 資料調査、決定の確定度の整理、決定記録と引き継ぎの手順をまとめた。
- リポジトリの範囲と合わない蒲鉾SCM固有のパスと数量を削除した。
- 書き込み可能なDropbox内のローカルリポジトリを編集対象とし、GitHub直接操作はその代替手段と明確にした。
- 重複していた文章編集の詳細を、リポジトリのyomiyasuスキルへの参照と意味を保つための要点に置き換えた。
- READMEの説明文と見出しを日本語化した。仕様書名、識別子、コマンド、数値、リンクは保持した。
- TAC SCMのルールや実行時仕様に関する決定はしていない。

## 検証

- `AGENTS.md` の変更案に対し、変更前の `AGENTS.md` と `README.md` を資料としてyomiyasuの `run` を実行した。最終実行は2回目で、スタイル上の候補が5件残った。内訳は箇条書きの比率、意図的に残した「公式サーバーではない」という対比、「決定台帳」という文字どおりの用語3か所。指示を箇条書きにすること、適用範囲の区別、用語の正確さを優先して残した。
- `AGENTS.md` の最終 `verify` で、最終稿と検査済み原稿のハッシュが一致することを確認した（`attempt=2`、SHA-256先頭 `1c1efd75d5dd`）。内容の正しさを判定したものではない。
- READMEの日本語化もyomiyasuの `run` と `verify` を実行し、最終稿のハッシュ一致を確認した（`attempt=2`、SHA-256先頭 `69b15e8f049a`）。スタイル上の候補が3件残った。公式サーバーとの対比と、場面を示す読点2か所は意味を保つため残した。
- コードテストは実行していない。今回は文書だけを変更した。

## 完了状況

コミットとプッシュは行っていない。リモートの最新状態とDropboxの同期状態は未確認。


## 追加作業記録：サプライヤー市場スケジューラーのCI確認と回帰テスト

### リポジトリ状態

- GitHubリポジトリ: `flashingwind/tacscm-rs`、ブランチ `main`。
- 作業開始時のGitHub HEAD: `4a9f157a559454dce07a9620ed9e5c6ae6dfd2fe`（AGENTS追加・README日本語化）。
- この追記時点のコードHEAD: `86476f73f04c6232fe9aceb02d4835239213337a`。
- GitHub APIでブランチHEAD・ファイルblob SHAを確認して直接編集した。Dropbox内ローカル作業ツリーと同期状態はこの環境から確認できていない。ローカルのclean状態・同期完了を主張しない。

### 指示・資料の確認

- リポジトリの最新 `AGENTS.md`、`README.md`、`SESSION-HANDOFF-2026-12-04.md`、`rules/PROFILE.md`、`rules/RULES.md`、supplier market実装・監査資料を確認。
- 対象リポジトリには独立した作者決定台帳が存在しない。今回、新しい作者決定は発生していないため、決定台帳は新設せず、作者決定の追加も行っていない。

### CI #101の確認

- Workflow run: [#101](https://github.com/flashingwind/tacscm-rs/actions/runs/47268207744)、head `424ce7ee130db4167d7b9870a2d66fb01b400f5c`、結論 `success`。
- format、Python frozen baseline生成、workspace tests、Clippyがすべて成功。
- ログのテスト数：engine-core 73件、plan-summary 1件、game-runner library 15件、runner integration 16件。すべて失敗0。
- supplier marketのComplete日付・既存コミット回帰テスト、Eq. (24) helper fixture、earliest-complete helper fixtureも成功。
- これはGitHub Actions上の検証であり、2008年版サーバーとの完全同等性を示さない。

### コード変更

- `server/crates/engine-core/src/game.rs` の `supplier_market_partial_and_complete_offers_are_independent_alternatives` に、CompleteとOnDateの単価一致を確認する `assert_eq!(complete.unit_price, on_date.unit_price);` を追加。
- コミット: `86476f73f04c6232fe9aceb02d4835239213337a`（Test earliest-complete offer retains posted price）。
- CI #102: [run 47278036085](https://github.com/flashingwind/tacscm-rs/actions/runs/47278036085) はこの追記時点で実行中。成功を先取りして報告しない。

### 文書更新

- `README.md`：CI #101成功とCI #102検証中を反映。共有Completeスケジューラーの統合状態と未解決の容量予約問題を明記。
- `rules/PROFILE.md`：Eq. (24) helperとComplete schedulerの統合状況を区別し、実行時の候補集合・容量予約の差を明記。
- `reproduction/BASELINE.md`：#101で検証済みのコードコミットと#102対象コミットを分離。
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`：CI結果と容量予約の未解決点を更新。
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`：#101成功、単価一致アサーション、容量予約 caveatを追記。
- この引き継ぎ：上記作業と検証範囲を追記。

### 未解決・次の作業

1. CI #102の結論とjob logsを確認する。失敗時はログに基づき修正する。
2. Complete schedulerの入力が原典の「競合集合」と一致するよう、Section 4.7.2/4.7.3のconflict-set形成と部分割当の流れを復元する。現在は容量部分提示RFQ全体を候補にしており、厳密な競合集合検出は未実装。
3. 現runtimeはComplete容量を作る際に全OnDate割当を `shadow` から差し引く。一方、helper docstringは既存注文と非競合partial offerを予約する契約。この差が正しいか、2008年の処理順序・競合集合と照合する。根拠が揃うまでコードを推測で変更しない。
4. Eq. (24)の競合集合割当をruntimeへ接続する。既存helperのタイブレークは暫定fallbackであり、原典で確認された規則ではない。
5. Section 4.7.1のtier-wise reserve-price optimizerを復元する。q'_r=q_rの暫定仮定を解消する。
6. 当時は2008年PDFのページ画像を確認できていなかった。後続の追補で、ユーザー提供画像により式(12)〜(14)を確認した。式(23)と表1〜4の画像確認は引き続き未完了。

### 同期状態

- GitHubへの変更は確認済み。
- Dropbox内ローカル作業コピーへの反映・Dropbox同期は未確認。


### 追補：監査文書の履歴表現整理

- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md` の初期監査スナップショットに、後続のruntime統合で修正済みの内容が「現在の実装」と読める記述が残っていたため、該当見出しを「初期監査時点」「統合前」「過去のruntime checkpoint」と明示し、現行との差を記述した。
- 更新コミット: `2be5c9f2a71a37de61574724c9a6e2307e4d9283`。
- 主要コミット: source test `86476f73f04c6232fe9aceb02d4835239213337a`、README `e962f77b2ff2bccd3ce948b214fa10c79c818797`、PROFILE `465ec7332ce3a1ba65da4a7c1d83af0ccf2bc770`、BASELINE `ca31201ea7cc92f16e0c62131fc16e17164b71a7`、reimplementation plan `4201b5195b6bbb1acb1c64e852af1cc17727b502`、audit checkpoint `bac0f4376326cbbff56dfdb8dcb5a103d9712fdf`、handoff `6d35fc62910f334bc08e1458011067e445c9f7cf`。
- 追補時点のmain HEADは上記監査訂正コミット。後続のhandoff更新コミットはこの追補を記録する。


### 文章編集指針の確認

- リポジトリの `.agents/skills/yomiyasu/SKILL.md`、`references/domains/tech.md`、`references/doc-types/article.md` を確認した。
- 今回のREADME・PROFILE・BASELINE・監査・引き継ぎの更新は、検証状態の置換と履歴の明確化を中心とする。yomiyasuの `yomiyasu_check.py run/verify` は実行していない。Dropboxローカル作業ツリーとスキルの実行環境がこのセッションにないためであり、検査済みとは報告しない。
- GitHub上の最終文書内容は読み返し、旧状態の記述が現行状態と混同されないか、コミット・CI番号・検証範囲が一致するかを確認した。


## 2026-12-04 追記：ルール文書をTAC SCM-08仕様へ整理

### 作業意図

- 作者指示：「ドキュメントは08仕様に書き換える」。
- 実装状況をルール本文に混在させず、CMU-ISR-08-117（2008年5月）に記載されたゲーム規則を正規ルール文書に置く。コード実装状況、適合状況、未解決の転記問題はreproduction/audit文書に分離する。
- 2008年仕様の公開ページで文書識別・要旨・Section 2–7の索引可能な本文を確認。2008仕様は2006/2007からの変更はSection 4の一部数式訂正のみと明記するため、サプライヤー数式は2008版を優先する。2005/2006/2007文書の式を代用しない。
- この時点では2008 PDFそのもののページ画像は未取得・未視覚確認だった。式(12)〜(14)の確認結果は後続の追補に記録した。

### 更新した文書

- `rules/RULES.md`：単なる出典・実装状況の説明から、ゲーム概要、エージェント日次業務、工場生産・出荷、在庫・銀行、サプライヤー、顧客、BOM、コンポーネントカタログ、マーケットレポートを含む08ルール要約へ書き換えた。
- `rules/README.md`：旧2026 draft3のルール索引を削除し、08仕様の文書構成・出典・ローカルアダプターとの境界に置き換えた。存在しない `CHANGES.md` への参照も削除。
- `rules/PROFILE.md`：08標準パラメーターと市場分布だけを記録するプロファイル資料へ整理。実装状況の長文を規範パラメーターから分離。
- `rules/TIMING.md`：ローカルrunnerの運用仕様であり、元の08ゲーム規則ではないことを維持し、protocol schemaをv3へ訂正。新しいRULES構成に合わない旧節番号参照を削除。
- `reproduction/TAC-SCM-08-GAP-AUDIT.md`：元の2026 challenge forkに対する初期互換性監査であることを冒頭で明示し、現在の08 runtime記述と混同しないようにした。
- `README.md`、`reproduction/BASELINE.md`、`reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`、`reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`：CI #102の成功を反映。

### CI #102

- [GitHub Actions run #102](https://github.com/flashingwind/tacscm-rs/actions/runs/47278036085)、code commit `86476f73f04c6232fe9aceb02d4835239213337a`、結論 `success`。
- format、Python frozen baseline生成、workspace tests、Clippyが成功。
- テストログ：engine-core 73件、plan-summary 1件、game-runner library 15件、runner integration 16件。計105件、失敗0。
- supplier-market integration testのComplete/OnDate単価一致assertionも成功。
- このCIはコードcommitを検証したもの。後続のMarkdownのみの文書コミットはRust CIの対象外であり、文書内容はGitHub APIで再取得して確認した。

### 正規文書と実装監査の境界

- `rules/RULES.md` と `rules/PROFILE.md` は08仕様の規則・標準値を記述する。
- `rules/TIMING.md` と `sdk/PROTOCOL.md` はlocal runner adapterの仕様を記述し、原AgentWare wire protocolと同一とは主張しない。
- `reproduction/*` は実装状況、式転記の不確かさ、適合テストと未実装箇所を記録する。
- 未確認のキャンセル境界、乱数系列、AgentWareメッセージ詳細、式(12)〜(14)の字形・総和範囲は推測で補っていない。

### 同期・検査

- GitHub APIで変更後のファイルを再取得し、旧2026プロファイル記述、schema-v2記述、古いRULES節番号参照が対象文書に残っていないことを確認した。
- yomiyasu skill本文と技術文書向け参照は読んだが、`yomiyasu_check.py run/verify` は未実行。検査済みとは扱わない。
- Dropboxローカルworking treeはこの環境で利用できず、local git statusとDropbox同期は未確認。
- 新しい作者決定はなく、決定台帳は変更していない。


### 追補：ルール外のローカル大会・SDK資料も08仕様との境界を明示

- `tournament/FORMAT.md`：旧2026 profileを使う記述を `tac-scm-08` に変更。独自のroot生成・seat rotation・field・scoringは公式大会規則ではなくローカル評価方式であると明記。2026 profile時代のhouse-agent roster amendmentは履歴として保持し、08での性能根拠には使えないと注記。
- `tournament/SUBMISSION.md`：公式TAC SCM-08の提出手順ではなくローカル評価環境の運用制約と明記。旧「Day 0に顧客RFQはない」を訂正し、08仕様どおりday 0にもRFQが発行されるとした。
- `agents/README.md`：既存house agentsは旧2026 challenge向けに書かれ学習されたlegacy benchmarkであり、08向けに学習されたagentではないと明記。
- `sdk/README.md` と `tournament/SUBMISSION.md`：08仕様はsupplier/componentごとに1日最大5 RFQで、zero-quantity probeも数える。一方、現在のPython SDK constructorはpositive 5件とprobe 1件を別枠で許すため、実装上のvalidation gapとして記録し、利用側は合計5件以下にするよう明記。コード変更は今回の文書依頼の範囲外。
- これらの変更後、対象文書をGitHub APIから再取得し、2026 draft3のruntime profile指定、Day 0 RFQなしの誤記が残っていないことを確認した。`tournament/FORMAT.md` はlocal tournamentと公式08仕様を区別している。
- 主要コミット：FORMAT `ab43e893ceee6c58fe8649f28f3d722ef13ac69c` / intro clarification `a29b2b1d2aeff2e178b13b13a2384973de1c1cef`、SUBMISSION `087f900d95ba968eccf985fcea2aa1092717b0d0`、agents README `3c1e280c061e7f4660d2ced4b9b97f7a6383ec95`、SDK README `afa1e498454b4858bf9928a128a66404ce72d8b5`。


## 2026-12-04 追記：CMU-ISR-08-117 PDFのMarkdown転記

### 作業内容
- 依頼に基づき、Dropbox内の原典PDF `/novel-mirai-kosen/worldbuilding/systems/surimi-scm/1732200209.pdf`（file ID: `id:9Tc0HXbt9yQAAAAAACPZ4A`）を読み取り、`references/CMU-ISR-08-117.md` を作成した。
- 対象は John Collins et al., *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008。Dropboxのテキスト抽出結果は54,118文字、22ページ相当。
- 章・節見出し、目次、図表キャプション、リストをMarkdown化し、Table 1–7を整理した。本文の語句は要約・翻訳せず、段落の改行を読みやすく整えた。
- 数式はPDFテキスト抽出時のレイアウト情報が失われるため、確認できたものを抽出文字列のコードブロックとして保持した。LaTeXへの全面変換や字形の確定は行っていない。図の画像は埋め込まず、キャプションを残した。
- 原典PDFはDropbox内に残している。Markdownは参照用転記であり、視覚確認済みの正本ではない。

### 出典リンク
- 作者指示に従い、Academia.eduのリンクを参照先に使わない。
- CMUの公式アーカイブURL `http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf` をREADME、rules文書、数式監査文書に記載した。Web閲覧ツールからの直接アクセスはできず、Dropbox内の原典PDFを転記元として使用した。

### 変更ファイル
- `references/CMU-ISR-08-117.md`：PDF本文のMarkdown転記を新規作成。
- `README.md`：出典リンクをCMU公式アーカイブへ変更し、Markdown転記を追加。
- `rules/RULES.md`、`rules/README.md`：出典リンクと転記への参照を追加。
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`：出典リンクを変更し、全文転記への参照を追加。
- この引き継ぎ：作業内容と検証範囲を記録。

### 検証と未実施事項
- Markdownの見出し、表、式ブロックの構造を確認した。表は7件。
- 初回転記時点ではPDFのページ画像を取得できておらず、数式の分数・添字・総和範囲、表の複雑な列配置、図の内容を視覚照合していなかった。その後の確認結果は、この引き継ぎ末尾の「式(12)〜(14)のページ画像照合」を参照。
- 文書変更のみのためRustテスト・Clippyは実行していない。
- GitHubへ直接変更した。Dropbox内ローカル作業コピーおよび同期状態は確認できていない。
- 今回は原典の転記であり、ゲーム規則の採用・変更に関する作者決定は追加していない。決定台帳も新設していない。


## 2026-12-04 追記：式(12)〜(14)のページ画像照合

### 確認資料
- ユーザーがこの会話に添付したPDFビューアのスクリーンショット2枚を使用。2枚目にPDF本文10ページの式(10)〜(14)が写っている。
- 式(12)〜(14)の添字、総和範囲、項の配置を画像で確認した。PDF全体を再取得したわけではなく、確認範囲は当該ページの式に限る。

### 修正内容
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md` の式(12)を、RFQ数量の総和を直接差し引き、在庫不足項 `min(0, I - Σ C^{cm})` を一度だけ加える形に修正。
- 式(13)も同様に、将来RFQ数量の総和を直接差し引き、残存在庫不足項を一度だけ加える形に修正。
- 式(14)の在庫残量と総和範囲 `j=1..i` は画像と一致していたため維持。
- 以前の暫定式にあった、在庫不足項を各コミット数量に乗じる誤った構造を除去。
- READMEの説明を更新し、式(12)〜(14)の画像照合済みと記載。価格計算自体は未実装のまま。

### 検証と範囲
- GitHubから更新後の数式文書を再取得し、式(12)・(13)のLaTeXバックスラッシュ、括弧、総和範囲を読み返した。
- READMEの更新後の記述も再取得して確認する。
- Rustコードは変更していない。テスト・Clippyは未実行。
- GitHubへの直接更新のみ。Dropbox内ローカル作業コピーと同期状態は未確認。
## 2026-12-04 追記：式(12)〜(14)の確認結果を関連文書へ反映

### 更新した文書
- `references/CMU-ISR-08-117.md`：抽出時に崩れていた式(12)〜(14)を、ページ10画像に基づくLaTeX表示へ置き換えた。
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`：式(12)・(13)の在庫不足項を一度だけ加える構造に修正し、画像照合済みと明記した。
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`：式(12)〜(14)の暫定扱いを解除し、式(23)と表1〜4の未確認事項を分離した。参照先をCMU公式アーカイブへ変更した。
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`：過去のOCR確認段階と今回の画像確認を区別し、式(12)〜(14)に関する古い確認待ちを更新した。第三者サイトのURLを削除した。
- `rules/RULES.md`、`rules/README.md`：正規ルール文書から参照する数式資料の状態を更新した。
- 既存のREADMEには前の追記で画像照合済みを反映済み。

### 現在の確認範囲
- PDF本文10ページのユーザー提供画像で式(12)〜(14)を確認した。
- 式(12)・(13)はRFQ数量の総和を直接差し引き、在庫不足項を一度だけ加える。式(14)の総和範囲は `j=1..i`。
- 式(23)の上付き添字・インデックス、表1〜4の中間列と行順、その他のページ画像は未確認。
- 価格計算とRFQ最適化はruntimeに未統合。文書の訂正は実装適合を意味しない。

### GitHub反映と検証
- ブランチ `main`。作業前のHEADは `61eea71ce0ad7652c343e770436b28d758e818e0`。
- 変更はGitHubへ直接反映した。更新後の数式文書、原典Markdown、実装計画、監査、正規ルール、READMEをGitHub APIで再取得して確認した。
- Rustコードは変更していない。RustテストとClippyは未実行。
- Dropbox内ローカル作業コピーと同期状態は未確認。
- 主な更新コミット：原典転記 `d30576f0c72aa0a1e79a9b3d6173aa21c8afabba`、実装計画 `3d62143554c195ea995d9a1762aab679128be9d2`、監査 `096a848a1fa1a06e8cf637d72698d43536437556`、正規ルール `a3b21e9bd24adc08ab054802e545516faa0e1d48`、ルール索引 `20627ac3e42935c8bd287fdada318996d30487da`。


## 2026-12-04 追記：式(23)・(24)と表1〜4のページ画像照合

### 確認資料と結果
- ユーザー提供のスクリーンショット2枚を確認。印刷ページ11〜14の範囲が写っている。
- 表1「Existing commitments」、表2「Agent RFQs」、表3「Final price setting」、表4「Allocation data」の列順と各中間値を画像で照合した。
- 式(23)は `q'_r <= sum(j=1..i_r) C^fr_{d,j}`。上付きは fr（free capacity）であり、ac（actual capacity）ではない。各RFQの数量を、納期までの累積free capacityで個別に上限設定する段階である。
- 式(24)は、競合集合の超過需要を `q'_r(1/rep_r^m)` に比例して配分する。標準指数は m=3.0。
- 表4の競合集合はRFQ 8, 3, 6, 1、超過需要は1,026。部分提示数量は順に100, 958, 1,660, 876。

### 文書更新
- references/CMU-ISR-08-117.md：転記から抜けていた式(23)・(24)をLaTeXで追加。表1・3・4の列見出しを原典の記号付きに修正。ページ画像で確認できた範囲を変換注記に反映。
- reproduction/SUPPLIER-MARKET-08-FORMULAS.md：式(23)・(24)の転記と意味を追加し、表1〜4を視覚確認済みと更新。
- reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md：式(23)のfree-capacity上限を実装手順へ反映。画像確認待ちの記述を更新。
- reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md：式(23)の旧未確認記述を解消し、証拠範囲を追記。
- README.md：式(23)・(24)と表1〜4の画像照合済みを反映。

### 検証・残件
- 作業開始時のGitHub main HEAD：de7dcfb57af163aed7e6ca7660020b9368265168。ページ画像照合後の文書更新コミットは、数式文書 ed8c086、原典転記 ffa43ce、実装計画 958c783、監査 fb47f67、README 7caa6d9、引き継ぎ追記 9525fd6。
- GitHub APIから更新ファイルを再取得して内容を確認する。Dropboxローカル作業コピーとの同期は未確認。
- 今回は文書のみの変更。Rustコード、ゴールデンテストは変更していない。Rustテスト・Clippyも未実行。
- 表1〜4の数値は原典画像に基づく期待値として使用可能になった。次はこの全中間値をRustゴールデンテストへ落とし、式(23)の個別上限と式(24)の競合集合割当を分離して検証する。
- 画像で確認したのは印刷ページ11〜14の見える範囲のみ。PDF全体の再取得・チェックサム確認ではない。


## 2026-12-04 追記：原典Markdownの全体整備

### 対象と方針
- 作者指示：「さきにMarkdownなんとかして。これルールの原本なんだから。」に従い、Rust実装やゴールデンテストには進まず、正規の原典転記 `references/CMU-ISR-08-117.md` を先に整備した。
- Dropbox原典PDF（`/novel-mirai-kosen/worldbuilding/systems/surimi-scm/1732200209.pdf`、22ページ）の抽出テキストと、既に提供された印刷ページ10〜14の画像を参照した。PDF全体のページ画像を取得できたわけではない。
- 原文の規則・条件・数値を保ち、OCRの行末ハイフン、数式の崩れ、箇条書き、脚注、表の見出しとMarkdown構造を修正した。出典画像で確認できない数式を画像確認済みとは扱わない。

### `references/CMU-ISR-08-117.md` の修正
- 式(1)〜(27)をすべて番号付きLaTeX数式ブロックに整理した。抽出テキストから再構成した式と画像照合済みの式を変換注記で区別。
- 式(12)〜(14)、(22)〜(24)を画像照合済みとして明示。式(23)の上付きは `fr`（free capacity）。
- 表1〜4の列順・中間値を画像照合済みとして整理。表3の価格差とレピュテーションに関する説明、表4の競合集合配分に関する説明（指数 `m=3.0`、約37%の優位、負の利用可能容量による競合集合識別）を抽出テキストから復元。
- 式(23)・(24)の直前説明と脚注3を復元。脚注1・2・3をMarkdown脚注として整備。
- 3.4銀行、4.3〜4.7サプライヤー、5.1顧客需要の数式記号を整理。表1〜7の表形式と見出しを整え、混在していた箇条書き記号を統一。
- OCR由来の分割語・誤認識（例：cuatomer、preceeding、transfered）を修正。節構成と本文を維持。

### 関連文書
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`：式(22)の画像確認を追記し、重複していた「3. Current code mapping」見出しを整理。
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`、監査文書、READMEはこの作業では変更していない。

### 検証と限界
- GitHub APIから変更後の原典Markdownと数式監査文書を再取得して確認した。
- 原典Markdownには式番号(1)〜(27)が各1つ存在し、数式ブロックの開始・終了数は一致。表1〜7、脚注1〜3を確認。
- Markdown lint / yomiyasu_check.py は実行していない。Rustテスト・Clippyも対象外で未実行。
- 画像で確認した範囲は印刷ページ10〜14。残りの式はDropbox抽出テキストから再構成しており、原典PDFのページ画像との視覚照合は未完了。図版画像はMarkdownに埋め込まず、キャプションを保持。
- GitHub main への直接更新は確認済み。Dropbox内ローカル作業コピーとの同期は未確認。
- この作業では仕様の作者決定を追加していない。決定台帳は変更していない。


## 2026-12-04 追記：原典全体のテキスト照合と画像確認範囲の訂正

- Dropbox原典PDF（22ページ）の抽出テキスト全文（約54 KB）を再取得し、`references/CMU-ISR-08-117.md` と段落・語句の対応を確認した。著者・所属、各章、式、表、参考文献、付録まで照合し、抽出テキストにある実質的な本文段落の欠落は追加で見つからなかった。これは抽出テキストとの照合であり、ページ画像による全ページの確認ではない。
- 会話に添付された4枚のスクリーンショットがカバーする印刷ページは7〜14ページ。これに基づき式(4)〜(8)、(10)〜(24)、表1〜4を確認した。式(9)はスクリーンショットで十分に確認できないため、画像確認済みの範囲から除外した。
- 式(24)の原典表記は `reputation_r` であり、略記 `rep_r` ではなかったため、原典Markdownの式と説明文、数式監査文書の式を原典表記に修正した。
- `references/CMU-ISR-08-117.md` の変換注記も、画像確認範囲を「印刷ページ10〜14」から「7〜14」に改め、画像確認済みの式を(4)〜(8)、(10)〜(24)と明記した。式(9)は除外。
- 残る印刷ページ1〜6、15〜22については、Dropbox Dashのページ画像取得がアカウントのライセンス不足で利用できず、公式アーカイブPDFもこの実行環境から取得できなかった。したがって残りページの視覚照合は未完了。抽出テキストからの転記確認のみ可能。
- 変更ファイル：`references/CMU-ISR-08-117.md`、`reproduction/SUPPLIER-MARKET-08-FORMULAS.md`、本引き継ぎ。Rustコード・テストは変更していない。


## 2026-12-04 追記：添付された原典PDF全ページの視覚照合

### 原典ファイル
- 会話に添付された `/mnt/data/CMU-ISR-08-117.pdf` を直接使用した。PDFは26ページ、543,877 bytes。SHA-256: `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`。
- PDFの先頭4ページは表紙・要旨・キーワード・目次などの前付けで、本文は印刷ページ1〜22。したがって「22ページの報告書」と「PDFファイル26ページ」を区別する。
- 26ページすべてを画像にレンダリングし、ページ一覧と本文ページを確認した。PDFページ9で式(1)・(2)、PDFページ13で式(9)、PDFページ20で式(25)〜(27)、PDFページ21〜23で表5〜7を確認した。前回のスクリーンショットで確認済みの式・表も、今回の原典PDF画像で再確認した。

### 照合結果
- 原典Markdown `references/CMU-ISR-08-117.md` の式(1)〜(27)を、対応する原典ページ画像と照合した。
- 表1〜7を原典ページ画像と照合した。特に表5の16 SKU、表6の10 component、表7の標準パラメーターを確認した。
- 式(9)は `rep_a=min(apr, ζ_a)/apr`。以前のスクリーンショットでは未確認だったが、原典PDFの印刷ページ9で確認できた。
- 式(25)〜(27)は原典PDFの印刷ページ16で確認した。
- 本文の図1・図2はMarkdownに画像として埋め込まず、原典のキャプションを保持する方針を維持した。
- 抽出テキストとMarkdownの全体照合は前回実施済み。今回のPDF画像確認で、以前「画像未確認」としていた式・表の範囲を解消した。これは転記の確認であり、Rust実装の仕様適合を意味しない。

### 更新ファイルと状態
- `references/CMU-ISR-08-117.md`：変換注記を更新し、PDF全26ページの画像確認、式(1)〜(27)、表1〜7の視覚照合を記録。
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`：実装監査の視覚確認記述を更新。表1〜4のworked exampleは原典PDFと一致すること、表5〜7も原典画像で確認したことを記録。
- 本引き継ぎ：原典PDFのSHA-256、PDFページ数と印刷ページ数の違い、照合範囲を記録。
- GitHub `main` へ直接更新。Dropbox内ローカル作業コピーと同期したとは確認していない。
- Rustコードは変更していない。Rustテスト・Clippy・yomiyasu_check.pyは未実行。
- この引き継ぎ追記を確定する直前のGitHub `main` HEAD：`b8440f61cb803bb7db8237d89f79607426298037`。その後、この引き継ぎ自体を `main` に更新し、原典Markdown・数式監査・引き継ぎの各更新をGitHub APIで再取得して確認した。

## 2026-12-04 追記：AGENTSに原典の優先順位を明記

- 作者指示：「agentにこれが原典だと記載して」。
- `AGENTS.md` に「原典と仕様判断の優先順位」を追加した。TAC SCM-08の規則・数値・数式の原典はCMU-ISR-08-117（May 2008）のCMU公式PDFであり、`references/CMU-ISR-08-117.md` はその本文の参照用Markdown転記として、調査・実装・監査で最初に直接読む資料と明記した。
- 転記とPDFに疑義があればPDFを優先すること、2006/2007年版・旧実装・Web解説・現行コードを原典の代用にしないこと、節・式・表番号で根拠を示し原典規則と実装解釈を区別することも指示に追加した。
- READMEとMarkdown転記の既存記述を確認し、CMU公式PDFのURLと転記ファイルの対応が一致していることを確認した。
- 更新ファイル：`AGENTS.md` と本引き継ぎ。`AGENTS.md` の更新コミットは `fb382805d2aec034004a904aec802e36a6bb449f`、本引き継ぎの更新コミットは `0a1e57307dc30cebd13b59c1631cb99bb47690f`。GitHub APIで両ファイルを再取得し、反映を確認した。コード変更・仕様決定・テスト実行は行っていない。


## 2026-12-04: 原典Markdownの非公開リポジトリへの移動

- `references/CMU-ISR-08-117.md` の本文転記を、非公開リポジトリ `flashingwind/surimi-scm` の `original-specifications/tac-scm-08-source-transcription.md` に移した。
- 転記内容はGit blob SHA `787f563023ef58936907a792c588b6d050ec014a` で一致を確認した。
- 公開側のREADMEとAGENTS.mdを更新し、現在の参照先を非公開リポジトリへ変更した。公開側の旧ファイルはこの後削除する。
- これは現行ブランチからの削除であり、過去コミットの履歴には旧内容が残る。履歴の書き換えは未実施。


## 2026-12-04 追記：原典移動後の参照整合性と全ページ照合状態

### 現在の原典参照先

- TAC SCM-08の原典PDFはCMU公式アーカイブを一次資料とする。
- Markdown転記は非公開リポジトリ `flashingwind/surimi-scm` の [`original-specifications/tac-scm-08-source-transcription.md`](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md) に置く。
- 転記のGit blob SHAは、移動後の内容確認時点で `787f563023ef58936907a792c588b6d050ec014a`。その後、転記内の監査文書リンクと内部保管場所の記載を修正したため、最新blob SHAはGitHubから再確認する。
- 公開リポジトリ内の旧 `references/CMU-ISR-08-117.md` パスは現行参照先として使わない。過去コミットに内容が残ることと、現行ブランチでの保管場所を区別する。

### 原典転記の検証状態

- 会話に添付された原典PDFは26ページ、543,877 bytes、SHA-256 `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`。
- PDF先頭4ページは前付け、本文は印刷ページ1〜22。
- 全26ページを画像にレンダリングして確認し、式(1)〜(27)と表1〜7を原典ページ画像と照合した。表1〜4の列順・中間値・worked exampleも確認済み。
- この確認はMarkdown転記の正確性を対象とし、Rust runtimeの仕様適合や価格・割当アルゴリズムの実装完了を示さない。

### 今回の整合性修正

- `rules/README.md`、`rules/RULES.md`、`reproduction/SUPPLIER-MARKET-08-FORMULAS.md` の旧転記パスを、非公開リポジトリへのリンクに変更。
- `rules/README.md` と `rules/RULES.md` の式・表の視覚確認範囲を、式(1)〜(27)・表1〜7へ更新。
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md` の古い未確認記述を更新。原典転記の全ページ照合と、runtime未実装の状態を分けて記載。
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md` に最終的なPDF照合結果を追記。以前のOCR・部分画像確認の記録は当時の履歴として残し、現在の転記状態を示す追記で上書きした。
- `rules/PROFILE.md` の第三者公開版リンクをCMU公式PDFアーカイブへ変更。
- 非公開側の原典転記から、内部保管場所の記載を除き、別リポジトリへの相対リンクをGitHub上の監査文書リンクに修正。
- `AGENTS.md` の原典優先順位と非公開転記先は現行パスと一致していることを確認した。変更は不要だった。

### 変更・検証

- 公開リポジトリの変更はGitHub APIで直接反映した。原典転記の修正もGitHub APIで反映した。
- 変更対象は文書のみ。Rustコード、テスト、CI設定は変更していない。Rustテスト・Clippy・yomiyasu_check.pyは未実行。
- 次に、公開リポジトリ全Markdownの旧パス残存、リンク先、原典検証状態の表現を再検索し、更新後の各ファイルを読み返す。


## 2026-12-04 追記：surimi-scm資料をサブモジュール化

### 変更内容

- 非公開リポジトリ `flashingwind/surimi-scm` を、`tacscm-rs` の `references/surimi-scm` にGitサブモジュールとして追加した。
- `.gitmodules` のURLは `https://github.com/flashingwind/surimi-scm.git`。サブモジュールのHEADは `5817175007299adb42837b704c8d99163b302fe2`（`main`）。
- 原典Markdown転記のパスは `references/surimi-scm/original-specifications/tac-scm-08-source-transcription.md`。
- `README.md` にサブモジュールの場所、初回取得コマンド、非公開リポジトリへのアクセス権が必要なことを記載した。公開リポジトリをcloneした利用者に非公開サブモジュールの取得を強制しないよう、再帰的な自動取得は設定していない。
- `AGENTS.md` に未コミット差分があるが、今回と無関係な変更が含まれるため、このコミットには含めていない。READMEの `AGENTS.md` リンク追加も別差分として保持した。

### リポジトリ状態と検証

- 作業開始時のブランチは `main`、HEADは `ced53d63aea9b4d888bbf0f03ea320023a6e0b96`。開始時の作業ツリーはcleanで、`main` は `origin/main` を追跡していた。
- 作業コミットは `ca25d23`（`Add surimi-scm reference submodule`）。`.gitmodules`、`references/surimi-scm` のgitlink、READMEの転記参照を含む。`git submodule status` で固定コミットを確認した。
- `git diff --check` と `git diff --cached --check` は成功。サブモジュールのURL、固定コミット、原典転記ファイルの存在も確認した。
- yomiyasuの文書検査は実行権限の許可を得られず未実行。RustテストとClippyはコード変更がないため未実行。
- プッシュは行っていない。Dropbox同期状態は確認していない。
- TAC SCM-08のゲーム仕様に関する作者決定は追加しておらず、決定記録は変更していない。


## 2026-12-04 追記：不要なサブモジュール登録の撤回

### 作者の指示と変更

- 作者から、`references/surimi-scm` の設置は依頼していないため削除し、参照リンクを `flashingwind/surimi-scm` に差し替えるよう指示があった。
- `references/surimi-scm` のGitサブモジュールgitlinkとルートの `.gitmodules` を削除した。
- `README.md` と `AGENTS.md` から、サブモジュールの配置・初期化手順を除去した。原典転記は非公開リポジトリの [`original-specifications/tac-scm-08-source-transcription.md`](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md) を直接参照する。
- `rules/README.md`、`rules/RULES.md`、`reproduction/SUPPLIER-MARKET-08-FORMULAS.md`、`reproduction/BASELINE.md`、`reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md` のリンクは、既に同じ非公開リポジトリの原典転記を直接指していたため変更していない。
- 以前の「サブモジュール化」記録は過去の操作履歴として保持し、現在の構成とは区別する。現行ブランチではサブモジュールを使わない。

### GitHub反映と検証

- 対象：`flashingwind/tacscm-rs`、ブランチ `main`。
- 作業開始時のGitHub HEAD：`54f2b65ee44af549f5211638d04e737878f9a1a1`。
- `AGENTS.md`、`README.md` を更新し、`.gitmodules` と `references/surimi-scm` gitlink を削除した。
- gitlink削除後のこの引き継ぎ更新直前のHEAD：`c4d9c109a808c21118a7f6048737f718ccb97bd8`。
- GitHubの再帰的ツリーを確認し、`references/surimi-scm` と `.gitmodules` が現行ツリーに存在しないことを確認した。
- 原典転記への直接リンクは非公開リポジトリを指す。非公開リポジトリ自体やその内容は変更していない。
- Dropbox内ローカル作業コピーの同期状態は確認できていない。GitHubの `main` への変更のみを確認した。
- Rustコードは変更していない。Rustテスト、Clippy、文書lintは未実行。

## 2026-12-04 追記：TAC SCM-08全ドキュメント原典整合性レビュー

### 対象と判断方針

- 対象リポジトリ：`flashingwind/tacscm-rs`、`main`。
- レビュー開始時のGitHub HEAD：`6598f145458944a31b8eeeed5929c8ef1ecc251d`。
- 原典：John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne and Sverker Janson, CMU-ISR-08-117, May 2008。公式CMU PDFのSHA-256は `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`。
- GitHubの再帰的ツリー225エントリーから文書形式ファイル71件を抽出。TAC SCMと無関係な `.agents/skills/yomiyasu/` の35件を除外し、TAC SCMプロジェクトの36文書・テキストマニフェストを対象にした。
- リポジトリ文書や助手の要約から作者の確認・承認・確定決定を推定しない。作者の確定決定として扱うのは、作者本人の明示発言・指示を直接確認できる場合に限る。このレビューでは文書記載を作者決定として扱っていない。

### 原典との不整合・誤解を招く記述の修正

- `rules/RULES.md`：Section 4.7.1では容量制約を無視して価格設定する点を修正。Section 4.7.2の式(23)個別free-capacity上限を追加。
- `rules/RULES.md`：Section 4.2のRFQ条件（reserve price 0、zero-quantity probe、due-date範囲、reserve-price quantity reduction、partial/earliest-complete offerの条件）を補完。
- `rules/RULES.md`：Section 5.3の5日間のペナルティ、5日後の注文取消し、ゲーム終了時の残余ペナルティを補完。
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`：欠落していた式(15)〜(21)を追加し、式(16)の全体制約とSection 4.7.1で容量を無視する段階順を明記。
- 同ファイル：現runtimeでearliest-complete共有schedulerが統合済みであること、Eq. (24) helperは未統合であること、reputation exposureは接続済みだが `q'_r=q_r` の暫定仮定が残ることをコードと照合して修正。
- `sdk/PROTOCOL.md`、`sdk/README.md`：2 MiB制限を原典の規則と誤記していた箇所をlocal runnerの制限に訂正。
- `reproduction/TAC-SCM-08-GAP-AUDIT.md`：原典著者一覧を訂正し、第三者ミラーは発見時の参照にすぎず、公式CMU PDFが権威資料であることを明記。
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`：古いスクリーンショットのみの確認状況を履歴として明示し、後続の全26ページPDF確認で上書きされたことを記録。
- `README.md`：適合状況を「どの仕様にも適合していない」から「一部規則は実装済み、完全適合は未確認」へ正確化。原典整合性レビューへのリンクを追加。
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`：価格設定段階では容量制約を無視することを明記。
- `AGENTS.md`：文書記載から作者の確認・承認・確定決定を推定しない方針を明記。

### レビュー記録・検証

- 新規作成：`reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md`。対象36ファイルの一覧、分類、修正内容、非適用文書、未解決の実装ギャップを記録。
- READMEからレビュー記録へのリンクを追加。
- 規範文書の標準値、BOM・コンポーネントカタログ、顧客需要式、supplier marketの段階順を原典と照合。local runner、SDK、tournament、旧2026 house agentsの文書は、原典ルールではなくローカル実装・評価資料として分類。
- Rustコード・テスト・CI設定・原典転記は変更していない。文書のみの変更のためRustテスト、Clippy、文書lintは未実行。
- Dropbox内作業コピーのHEADは `54f2b65ee44af549f5211638d04e737878f9a1a1`。比較時点のGitHub `main` はそこから17コミット先行し、旧サブモジュール状態も残っていたため、古い作業コピーを上書きせずGitHub `main` を直接更新した。Dropbox同期は未確認。
- この追記直前のGitHub `main` HEAD：`835ad95206c4522240a6d74543f6537d26f52329`。この引き継ぎ追記後の最終HEADはGitHubから再取得して確認する。
- 現runtimeのsupplier pricing、tier-wise reserve-price optimization、conflict-set partial allocationは未完成。共有earliest-complete schedulerは統合済みだが、候補集合と残余容量計算の原典照合は未完了。文書整合性レビューをruntime適合の証明として扱わない。


## 2026-12-05 文書整合性レビュー完了

### 対象と判定

- TAC SCM-08再現リポジトリ `flashingwind/tacscm-rs` の現行 `main` にある36件のプロジェクト文書・テキスト資料を対象とした。Yomiyasuスキルの同梱リソース35件はゲーム仕様資料ではないため対象外。
- 先行の36文書レビューを基準に、前回レビュー開始HEADからの16コミット分の変更ファイルを再確認した。規範ルール、標準プロファイル、式・表の転記監査、実装状況の説明、SDK／ローカルrunner境界、ローカル大会の説明、歴史的監査記録を区分して確認。
- 原典転記の根拠はCMU-ISR-08-117のPDF全26ページ。式(1)〜(27)、表1〜7のページ画像照合済み。SHA-256 `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`。
- 別リポジトリ `flashingwind/surimi-scm` ではTAC SCM-08原典を引用・解釈する資料を確認し、原典README、supplier-market差分監査、supplier-market照合、player API proposal、再現計画を更新した。蒲鉾SCM全体の49文書をTAC SCM-08規範資料と誤認しないよう、役割を区別した。

### 変更

- `surimi-scm/original-specifications/README.md`: 2008年原典の書誌をCollins et al., CMU-ISR-08-117 (May 2008)へ修正し、CMU公式アーカイブを一次リンクに設定。蒲鉾SCMの既存コード優先方針と、TAC SCM-08原典の権威順位を明確に分離。
- `surimi-scm/research/tacscm08-v1.1-difference-audit.md`: Academia転載URLをCMU公式アーカイブに変更。
- `surimi-scm/research/tacscm08-supplier-market-verification.md`: 2008年原典URLをCMU公式アーカイブに変更。
- `surimi-scm/specifications/player-api-design-proposal.md`: 2008年仕様書URLをCMU公式アーカイブに変更。
- `surimi-scm/research/tacscm-reproduction-project-plan.md`: PDF未取得・画像未照合とする過去の時点記録が現状と混同されないよう、現行の全文ページ画像照合状態を追記。
- `tacscm-rs/reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md`: 現行HEAD、横断レビュー、修正内容、判定を追記。文書レビュー範囲を明記。

### 現在のGitHub状態

- `tacscm-rs/main`: レビュー追記コミット `6984889553856c11b472afb7393ccfe4eceda796`。
- `surimi-scm/main`: 最終文書更新コミット `d6ffb023ea1361cea1993715705ccae14d08306d`。
- GitHub上の更新は完了。ローカル作業コピーの同期状態は確認していない。

### 判定・境界

**TAC SCM-08原典と、TAC SCM-08の規範・照合ドキュメントの整合性レビューはPASS。** これは原典転記・文書間の参照先・書誌・検証範囲・歴史的記録の位置付けの判定であり、Rust実装の原典適合性や実行時挙動の判定ではない。蒲鉾SCMの設計・実験資料はTAC SCM-08の規範文書ではないため、別スコープとして扱う。

- Rustコード変更なし。Rustテスト・Clippyはこの文書レビューでは実施対象外。
- 歴史的な引き継ぎ・監査記録は当時の記録として保持し、現在の状態と異なる記述には後続の明示的なsupersessionを付す。履歴を現在の記述に書き換えない。


### 最終再取得確認（2026-12-05）

- `tacscm-rs/main` 最終HEAD: `163ec5c2beefe4b52a2865fa14e8bc6e58049cbe`。
- `surimi-scm/main` 最終HEAD: `dc8987cb8dacc20b4f64dd2793d0fb8404fce726`。
- 公式CMU URLへの置換後、supplier-market verificationとplayer API proposalを再取得し、2008年原典のAcademia URL残存なし、CMU公式URLありを確認。
- レビュー報告書と本引き継ぎを再取得し、最終判定・HEAD・更新記録が保存されていることを確認。


## 2026-12-05 追加の原典境界確認

- 依頼に合わせ、既存レビュー報告書でPASSとした式・表・規範ルール・標準値は再検証していない。
- ローカル大会・runner・SDK文書のうち、原典への適合を誤って断定していないかに対象を絞って再確認した。
- `tournament/FORMAT.md` 冒頭の「シミュレーション自体はCMU-ISR-08-117に従う」という断定を削除した。現在のエンジンにはsupplier pricing、reserve-price joint optimization、conflict-set allocation等の未実装・未検証部分があるため、固定 `tac-scm-08` target profileを実行することと、原典に完全適合することを区別した。
- `tournament/FORMAT.md` と `tournament/SUBMISSION.md` のroot生成、座席回転、集計、コンテナ制限、socket policy、startup grace、replay policyはローカル大会の規則として扱う。原典に帰属させている6席、220日、15秒/day、day 0の顧客RFQ、数量0 probeを含むサプライヤーRFQ上限5件は原典と整合。
- `rules/TIMING.md`、`runner/README.md`、`server/README.md`、`sdk/PROTOCOL.md` は、ローカルプロセス・CBOR・schema・transportを原典の通信仕様と混同しない記述を確認。新たな不整合なし。
- `agents/README.md` と `agents/MODELS.md` は、旧2026 profile由来のhouse agents/modelsであり歴史的TAC SCM agentでも08学習済みでもないと明記している。原典の説明として扱わない。
- 更新コミット: `tournament/FORMAT.md` `1735de055d2f1b1cf1fcc327471984b184fea559`、レビュー報告書 `b5d904e0287bf1273c6f1fbaef2104e927d2d98b`。
- 既存のPASS箇所は繰り返さず、追加で見つかった過剰な適合断定のみ修正した。Rustコード・テストは変更していない。


### 追加確認の最終状態

- `tacscm-rs/main` は `tournament/FORMAT.md` の過剰な原典適合断定を修正し、レビュー報告書と本引き継ぎに追記した。
- 既存PASS箇所の再レビューは行っていない。追加で確認したのは、原典に帰属する事実とローカル大会・実行環境の規則の境界のみ。
- この追記のコミットが追加確認作業の最終HEADとなる。


## 2026-12-05 追加確認：サプライヤーRFQ上限の明確化

- 既存レビューでPASS済みの式・表・規範ルールを再確認せず、`tournament/SUBMISSION.md` のRFQ上限説明だけを原典Section 4.2と照合した。
- 原典は「各supplierが提供する各productごとに最大5 RFQs」、supplierあたり合計10 RFQs/日と規定する。数量0のprice probeもRFQとして数える。
- 現行Python SDK (`sdk/tac_scm_sdk/contracts.py`, `DayActionSet.__post_init__`) はsupplier/componentごとに数量正のRFQを最大5件、数量0 probeをさらに1件許す。したがって最大6件となり、原典上限を超える入力をSDKが受け入れるvalidation gapである。ゲーム規則が6件を認めるわけではない。
- `tournament/SUBMISSION.md` の説明を、原典の「productごとに5件、supplier全体で10件」とSDKのローカルvalidation gapが明確に区別できる表現へ更新した。
- 原典の根拠は非公開リポジトリ `flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md` Section 4.2。既存の他のPASS項目は再検証していない。Rustコードやテストは変更していない。

- 追加で `sdk/tac_scm_sdk/contracts.py` のコメントに、ローカルSDKの「正数量5件＋数量0 probe 1件」を `tac-scm-08` と誤帰属する記述を発見したため、Section 4.2に反するローカルvalidation gapとして説明し直した。実行ロジック・検証条件・テストは変更していない。

## 2026-12-05 全ドキュメント原典整合性レビューの追加確認

- Workへの切り替えは禁止（`AGENTS.md`）のため、GitHubプラグインだけで `flashingwind/tacscm-rs/main` を調査・編集した。
- 最新treeを再取得。従来の36 TAC SCMプロジェクト文書にレビュー報告書自身を加えた37文書を対象として所在・分類を確認。35件の `.agents/skills/yomiyasu/` はTAC SCM資料ではないため除外。13件の `agents/*-inspired/INSPIRATION.md` は旧2026チャレンジ用のエージェント研究資料で、歴史的TAC SCM agentやTAC SCM-08規則の説明ではないことを確認。
- 追加で `sdk/pyproject.toml`、`agents/pyproject.toml`、`sdk/schema/contracts-v0.4.0.cddl`、`sdk/schema/contracts-v0.5.0.cddl` を確認。
- `sdk/pyproject.toml` のパッケージ説明がTAC SCM 2026 / `tac-scm-message/2` のまま残っていたため、現行のTAC SCM-08 / `tac-scm-message/3` に修正。
- `sdk/README.md` に、現行schemaはv0.5.0、v0.4.0は旧schemaとして保持され現行runner契約ではない旨を追記。
- `agents/MODELS.md` のv1モデル学習元を「same game」と曖昧に表現していた箇所を、旧2026チャレンジprofileと明示し、TAC SCM-08学習モデルではないと修正。
- Section 4.2のsupplier RFQ上限（supplierが提供する各productにつき5件、supplierあたり合計10件/日、数量0 probeも5件に含む）とSDKの実際の検証（数量正5件+probe1件）を照合。`tournament/SUBMISSION.md` を明確化し、`contracts.py` の誤った原典帰属コメントも修正。検証ロジック自体は変更していない。
- 既存レビューの式・表・規範ルール・Table 7値のPASS項目は再実施していない。原典転記のSection 4.2を直接参照した。
- 今回は文書・package metadata・コメントのみ。Rust/SDKの実行ロジック、テスト、CI、原典転記は変更していない。テスト・lint未実行。
- 作者の承認・確定決定は文書から推定していない。


## 2026-12-05 SDK RFQ対応の作業順序修正

作業順序は **ドキュメントのTAC SCM-08準拠 → テスト修正 → 実装修正** とする。直前の実装変更は順序を先取りしていたため、実装ロジックを元に戻した。この節は直前の「SDK RFQ検証ロジック修正」節を訂正する。

- **ドキュメント**: CMU-ISR-08-117 Section 4.2の規則（supplierが提供する各productにつき最大5 RFQs、supplierあたり合計10 RFQs/日、数量0 probeも5件に含む）を正として保持。sdk/README.md と tournament/SUBMISSION.md は、SDK側のvalidation gapが現存することを明記する状態に戻した。
- **テスト**: sdk/tests/test_sdk.py のmessage/3への期待値修正と、RFQ上限の境界テスト（probe込み合計5件は許可、6件は拒否）を保持。これらは仕様上期待する動作を表し、実装修正前の現状コードでは失敗する想定。
- **実装**: sdk/tac_scm_sdk/contracts.py は修正前の検証ロジックに戻した。現在も数量正5件＋数量0 probe 1件を許容するため、Section 4.2違反の入力を通す。実装修正はまだ行っていない。
- .github/workflows/rust.yml のSDK path filterとPython SDK unittest stepは維持。
- 次工程はドキュメント・テストの内容を確定した後に実装を修正すること。現時点でSDKがSection 4.2の上限を強制していると記載・報告しない。Rust engineの挙動は変更していない。


## 2026-12-05 SDK RFQテスト・実装修正完了

この節は直前の作業順序メモの「実装修正はまだ行っていない」という記述を更新する。

- RFQ境界テストを独立したケースに分割した。supplier/componentごとの独立上限、probeを含む合計5件の許可、数量0 probe 5件の許可、混在6件の拒否、正数量6件の拒否、probe6件の拒否を個別に検証する。
- sdk/tac_scm_sdk/contracts.py は (supplier_id, component_id) ごとに全RFQを数え、合計5件を超えたら拒否するよう修正。数量0のprice probeも同じ上限に含む。根拠はCMU-ISR-08-117 Section 4.2。
- sdk/README.md と tournament/SUBMISSION.md は、SDKが原典の上限を強制する現在の状態に更新した。
- 直前のCIでは、5件のprobe許可テストが他の境界ケースと同じテストメソッドにあり、そこで先に停止していた。テストを分割した後に実装を修正した。最終コミットに対する最新テスト結果はGitHub Actionsからまだ確認できていないため、成功とは扱わない。
- 今回はSDKの入力検証のみ。Rust engineのsupplier pricing、joint reserve-price optimization、conflict-set allocation等の別個の原典適合ギャップは未解決。


## 2026-12-05 runtime correction checkpoint

### Repository

- GitHub repository: `flashingwind/tacscm-rs`, branch `main`.
- Work was performed through the GitHub connector. Dropbox/local working-tree state was not inspected; no local sync or clean-tree claim is made.
- The correction commits are recorded in GitHub history. The final HEAD must be re-fetched before the next work session; this handoff update itself creates another commit.

### Source reviewed

- Private canonical transcription: `flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md`, current blob `f8663d1e85922a1162ed59ab443c5884755c7722`.
- Relevant sections: 4.2, 4.3, 4.4, 4.6, 4.7.1–4.7.3 and 4.8. Source indexing mismatches: Section 4.2 says due dates earlier than two days ahead are not considered, while Table 2 lists due day 17 for RFQs 3 and 8 when d=16. Under the displayed due-date definition, this gives i=0 in Equation (10), whose denominator is i*C_d^ac. Table 1 also labels its first row d+i=16 with C^fr=200 and C^avl=300 despite I=100; Equation (7) at i=0 gives I when the later suffix is non-negative. Equation (23)'s cumulative-free-capacity bound also does not reconcile with Table 4's partial quantities under either obvious day-offset reading (RFQ 6: free-capacity sum -21 or 77 versus q'_6=2000). These are literal source-report inconsistencies. Runtime follows the explicit Section 4.2 sentence and displayed equation definition; do not silently reinterpret table labels.
- Section 4.8 requires complete orders to respect earlier due dates and permits partial shipment on the final day. It does not explicitly specify whether down payments for unshipped remainder are refunded. The current no-refund behavior remains a local assumption cross-checked only against SICS 0.8.18.

### Code corrections

1. `server/crates/engine-core/src/supplier_market_08.rs`
   - Added `cumulative_willing_supply_by_due_offset`.
   - For a shipment due at offset 2, the helper uses expected/willing capacity at lead-time index 1 (the first future production day), not index 2.
   - Added a regression test using actual capacity 450, nominal capacity 550 and inventory 100; expected cumulative supply is `[100, 100, 551, 1003]`.
2. `server/crates/engine-core/src/game.rs`
   - `clear_supplier_rfqs` now uses the new helper for cumulative supply by due-day offset.
   - `final_settlement` now orders final-day partial shipments by `(due_day, ordinal)`.
   - Updated regression coverage so an earlier-due order wins despite a later acceptance ordinal, while equal due dates retain ordinal order.
3. Documentation updated: `README.md`, `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`, `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`, this handoff, and the documentation-alignment review.

### Verification

- Files were re-fetched after edits to confirm the new helper is called by `game.rs` and the new helper test is imported.
- No GitHub Actions workflow run or commit status was returned for the correction sequence by the available GitHub queries. Do not claim Rust tests, formatting or Clippy passed. These checks remain unverified.
- No local Cargo execution was performed.

### Still unresolved

- Complete Equations (6)–(7) cumulative free/available-capacity behavior and source-backed worked-example vectors.
- Runtime supplier pricing Equations (10)–(14); current path still calls `historical_supplier_price`.
- Joint reputation-tier reserve-price optimization Equations (18)–(21).
- Production-path Eq. (23) individual free-capacity cap and Eq. (24) conflict-set allocation; the helper currently reproduces Table 4 but remains isolated.
- Exact conflict-set membership, Complete candidate set, residual capacity construction and Table 1–4 end-to-end fixture.
- Actual-capacity random draw mapping/initialization and rounding semantics.
- 2008-specific terminal down-payment treatment for unshipped remainder is unspecified by the report; do not claim the local no-refund behavior is source-proven.


## 2026-12-05 follow-up after runtime checkpoint

- Before this handoff update, GitHub `main` HEAD was `d31afb139a247fe99bea455526a8fd9cf32cb9dc`.
- `README.md` and `reproduction/SUPPLIER-MARKET-08-FORMULAS.md` were further clarified: runtime uses cumulative supply/commitment budgets and a per-request minimum across later cumulative budgets, while the exact same-day conflict-set allocation remains unimplemented. The first future production day is now mapped to due-day offset 2.
- The formula audit now records three internal source-report inconsistencies: Section 4.2/Table 2/Equation (10) due-date index; Equation (7)/Table 1 initial availability; Equation (23)/Table 4 individual free-capacity bound. The source transcription is unchanged; no interpretation was silently chosen.
- Re-fetched code confirms `clear_supplier_rfqs` calls `cumulative_willing_supply_by_due_offset`, the helper and its regression test exist, and final-day partial settlement sorts by `(due_day, ordinal)`. The final-day test gives the earlier-due order the later acceptance ordinal to verify due-date priority.
- The latest HEAD `d31afb139a247fe99bea455526a8fd9cf32cb9dc` still has no workflow run and no commit status returned by GitHub Actions queries. No test, format or Clippy success is claimed.
- Current unresolved implementation work: integrate Equations (10)–(14), solve tier-wise reserve-price optimization (18)–(21), resolve and integrate the Eq. (23)/(24) conflict allocation, and verify Complete scheduling/settlement. The source-report contradictions must be resolved before using Tables 1–4 as a literal end-to-end golden fixture.


## 2026-12-05 supplier pricing optimizer and source interpretation policy

### Owner-confirmed source policy

- The project owner confirmed: when the report's prose/equations and worked-example table values conflict, follow the prose and displayed equations. Preserve conflicting table values as source transcription only; do not use them as implementation truth or regression golden values. Record unresolved notation/index contradictions instead of silently reconciling them.
- The repository has no separate decision ledger. This policy is recorded in `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`, this handoff, and the current implementation plan. The private canonical transcription was not modified.

### Runtime changes

- `supplier_market_08::optimize_reserve_price_quantities` implements tier-wise reserve-price optimization for Equations (18)–(21). It processes reputation tiers high-to-low, derives cumulative-prefix caps from Equations (11)–(14), respects the current and higher-tier RFQ quantities, and maximizes current-tier quantity with earlier due dates preferred.
- `game.rs::clear_supplier_rfqs` now uses `candidate_price_available_capacity` and `offer_price` for Equation (10) quotes. Existing commitments are bucketed by exact production lead time; price demand includes q'_r from the current and higher reputation tiers. `historical_supplier_price` is no longer called from the supplier RFQ path.
- Actual q'_r is passed into the quantity-stage model and reputation exposure. Synthetic tests cover joint prefix constraints across dates, reputation-tier independence, existing commitments, and the zero-reserve unconstrained convention.
- The Eq. (24) helper remains isolated. Its regression fixture was changed from the printed Table 4 vector to a synthetic equation-based case, per the source policy.

### Remaining source and implementation gaps

- Eq. (23) is printed with q'_r on the left, although Section 4.7.1 defines q'_r as reserve-adjusted quantity and Section 4.7.2 prose says it is generating q_r^partial. Eq. (24) again uses q'_r as the pre-conflict quantity. The report does not resolve whether Eq. (23) intentionally re-bounds q'_r or has a notation error. Do not silently replace the symbol.
- Exact conflict-set detection, Eq. (23)/(24) production integration, and Complete candidate membership/residual-capacity construction remain unresolved. On-date allocation is still sequential.
- The report's conflicting Table 1–4 numbers are not golden regression targets under the owner-confirmed policy.

### CI state

- Run #121 (`47402710302`) failed rustfmt before tests.
- Run #123 (`47402927175`) passed rustfmt, Python SDK tests, and baseline generation, then failed workspace tests: 74 passed, 3 failed. The two reserve-optimizer expected values were updated for half-even rounding; the terminal shipment test was updated for due-date priority.
- Run #126 (`47403303762`) failed rustfmt on one synthetic Eq. (24) test assertion; this formatting was corrected in commit `c481a68257a55a647c5188415f3492b5bd54d163`.
- Run #127 (`47403430639`) for that code commit was in progress at the time of this handoff addition. Fetch its final result before claiming tests/Clippy pass.


### Important qualification: winning RFQ subset is not yet implemented

- The current `optimize_reserve_price_quantities` applies the strictest positive reserve among all requests at the same reputation tier and lead time as a common price cap. This does not fully solve the Section 4.7.1 winning-set selection problem.
- The 2008 prose explicitly says RFQ #2 does not meet its reserve while RFQ #4, at the same reputation and due date, receives an offer at 80.6. The current common-minimum-reserve approach cannot represent this distinction and can unnecessarily reduce the higher-reserve RFQ. Do not report Equations (18)–(21) as fully implemented.
- Next pricing task: implement source-consistent selection of the winning RFQ subset (with q'_r=0 for non-winning RFQs), preserving cross-date prefix coupling, and add a synthetic regression test reflecting the RFQ #2/#4 prose distinction. Continue to avoid using conflicting table values as expected outputs.


### Winning RFQ subset search and performance follow-up (2026-12-05)

- Added `select_winning_reserve_price_quantities` around the tier prefix solver and connected it to `clear_supplier_rfqs`. It tests removing the lowest positive-reserve group for each tier/lead time, keeps an exclusion only if the tier's total q' increases, and prefers removing a later due date when candidate exclusions yield equal totals. It repeats until no single-group exclusion improves the objective.
- A synthetic test covers the Section 4.7.1 prose distinction: the lower-reserve RFQ is excluded while the higher-reserve RFQ at the same tier/date remains. It does not use the inconsistent Table 1–4 numbers.
- This is a deterministic greedy local search, not an exhaustive global optimum. Simultaneous exclusions across multiple lead times may be missed. Do not claim complete exact solution of Equations (18)–(21).
- Prefix sums are precomputed inside the tier solver, and the runtime pricing horizon is trimmed to the latest relevant RFQ/commitment lead time. This avoids repeated full-horizon scans.
- CI #131 (`47404842035`) failed rustfmt only; formatting was corrected. CI #132 (`47405033101`) had passed formatting, Python SDK tests, and baseline generation, and was still running workspace tests at the time of this note. Commit `470e74a8613e8470ff3e9594865f5e23adf8810b` has a pending CI run; fetch its final result before claiming pass.


### Equation (3) actual-capacity clarification (2026-12-05)

- Reopened the canonical Section 4.3 source transcription. The daily mean-reverting capacity transition is implemented in `arithmetic::supplier_capacity` with `C^nom=550` and arithmetic tests.
- The source does not specify the distribution of `random(-0.05,+0.05)` or integer rounding. Runtime uses a uniform raw-u64 mapping and truncates the final rational toward zero before applying `max(1, ...)`; these are local assumptions.
- Table 7 says initial capacity is typically `C^nom ±35%`, without specifying a distribution. Runtime uses inclusive uniform integer sampling `357..=743`. Initial sampling and named RNG streams are local deterministic choices, not source-proven behavior.


### Latest verification checkpoint (2026-12-05)

- Latest code commit: `396597d403027b585865996c3af0483e1b4e0fe9`. Latest docs HEAD before this handoff append: `c0e37247622f410dc1c857582b2a39f9f64d9fc4`.
- CI run #141 (`47407011416`) is for the latest code commit. Rust formatting, Python SDK tests, and Python frozen-baseline generation passed. Rust workspace tests are still in progress; Clippy is pending. Do not report CI as fully passing until the run completes.
- Winning-set search is limited to competing reserve classes at the same reputation tier and due lead time; it is a deterministic greedy local search, not an exhaustive cross-lead optimizer.
- Table 1–4 values remain source transcription only, not golden regression expectations. Equation (23) notation and Eq. (23)/(24) conflict-set integration remain unresolved. Complete candidate construction remains unverified.
- Equation (3) daily transition is implemented; initial capacity distribution, uniform draw interpretation, and truncation remain local deterministic assumptions, not source-defined behavior.


### Latest repository pointer after source-boundary comments (2026-12-05)

- Latest `main` HEAD: `6760124f567085d724f757dac9129f83f20f5be6`.
- Code commit `396597d403027b585865996c3af0483e1b4e0fe9` is covered by CI #141 (`47407011416`): format, Python SDK tests, and frozen baseline generation passed; workspace tests were still in progress and Clippy pending at the latest check.
- Comment-only code commits `b6aeff44b16b58e05bcc4baa01b782055f56d8e8` and `6760124f567085d724f757dac9129f83f20f5be6` clarify that daily capacity draw/truncation and initial uniform sampling are local assumptions. CI #143 (`47407568645`) was queued for HEAD `6760124f567085d724f757dac9129f83f20f5be6`; fetch its result before claiming full verification.


## 2026-12-05 owner decision: use the current Rust version as the supplement source

### Confirmed decision

- The project owner clarified that the proposed supplement source is the current Rust version in `flashingwind/tacscm-rs`, not the 2007 specification.
- The owner agreed to the following policy: clear CMU-ISR-08-117 rules remain authoritative; where the 2008 report still contains an internal contradiction, the current Rust implementation, design documentation, and regression tests may supply a project-level supplement when they define one consistent behavior.
- Such behavior must be labeled `rust-supplement`, never represented as an official TAC SCM-08 rule. Approximate or inconsistent code, unintegrated helpers, or behavior not backed by coherent tests remains unresolved.
- This is a narrow supplement for unresolved contradictions. It does not authorize importing all rules from another year or silently changing explicit 2008 rules.
- No separate decision ledger exists in this repository. The owner decision is recorded in the canonical supplier-market formula audit, implementation plan, README, and this handoff.

### Initial review of current Rust evidence

- Worked-example Tables 1–4: runtime follows the explicit Section 4.2 RFQ eligibility and equation-based lead-time mapping; the existing owner decision to prefer prose/equations over contradictory table values remains the applicable resolution. This is not a separate Rust-only rule.
- Equation (23): `game.rs::clear_supplier_rfqs` currently uses sequential `maximum_cumulative_quantity` allocation against cumulative budgets. It does not implement the printed Eq. (23) as an independently resolved per-RFQ cap. The printed `q'_r` ambiguity therefore remains unresolved.
- Conflict-set allocation: `supplier_market_08::allocate_conflict_set` has an isolated synthetic equation test but is not called by production allocation. It cannot yet serve as the runtime supplement.
- Complete alternatives: runtime uses `SupplierRfqQuantityStages`, `residual_daily_capacity`, and `earliest_complete_days`, but supplies all capacity-partial RFQs as candidates and subtracts all on-date allocations. The audit already flags this as not source-verified; it is not yet promoted to a supplement.
- Actual-capacity draw/rounding and final down-payment refund are source omissions, not internal contradictions. They remain documented local assumptions and are outside this narrow supplement decision.

### Documentation changes

- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`: added the owner-confirmed Rust supplement policy and an initial disposition table; corrected the old immediate plan and visual-verification wording so contradictory worked-example values are not described as golden regression targets.
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`: recorded the supplement hierarchy and current unresolved items.
- `README.md`: added a concise statement and link to the formula audit.
- Updated files were written sequentially through GitHub's contents API. Dropbox/local working-copy synchronization was not checked.

### Verification and remaining work

- Documentation changes only; no Rust source or tests were changed and no new CI run was triggered.
- Re-fetch the updated README, formula audit, implementation plan, and this handoff before treating the documentation update as complete.
- Continue by evaluating each remaining contradiction against current production code, design documentation, and tests. Only promote a behavior to `rust-supplement` when those sources agree; otherwise leave it unresolved.


### Follow-up verification of Rust supplement decision record

- Re-fetched the updated README, supplier-market formula audit, implementation plan, and this handoff from GitHub after the documentation commits.
- Confirmed that the formula audit now consistently treats conflicting Tables 1–4 values as transcription/reference data, not regression goldens. Removed a stale immediate-plan instruction that still called for golden tests of all Table 1–4 values.
- Current main HEAD after the documentation updates is recorded by the latest commit search; the last handoff commit is the documentation checkpoint. No Rust code changed and no CI run was triggered by these documentation-only commits.
- The policy is recorded, but no previously unresolved Eq. (23), conflict-set, or Complete-offer behavior has yet been promoted to `rust-supplement`; the current production code does not define those behaviors consistently enough.


## 2026-12-05 follow-up: upstream classification and current source contradictions

### Repository and verification state

- Latest documentation commit before this update: `994ab996599e65fbb94217aedcbf301e3cd43377`; code HEAD: `6760124f567085d724f757dac9129f83f20f5be6`.
- CI #143 (`47407568645`) completed successfully for code HEAD `6760124f567085d724f757dac9129f83f20f5be6`. The job confirms formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all succeeded.
- Updated README and supplier formula audit to replace stale “CI pending” wording with the verified result. CI success does not establish full TAC SCM-08 conformance.
- Before the documentation updates in this checkpoint, Dropbox copies of `game.rs`, `supplier_market_08.rs`, README, formula audit, reimplementation plan, and this handoff matched GitHub after trimming the extra trailing blank line returned by Dropbox extraction. The README, formula audit, and handoff were then updated directly through GitHub; their Dropbox copies have not been synchronized or rechecked. The Rust source files were not changed in this checkpoint. Local Git status and Dropbox sync state were not inspected.

### Upstream v1.1 classification check

- The upstream `rules/CHANGES.md` explicitly compares its 2026 rules with a published **2007** rules document. Its `preserved` / `clarified` labels are not themselves authority for 2008 rules.
- The 2008 report's Appendix A says there were no technical changes from 2007 to 2008 except corrections to some Section 4 formulas. This supports using preserved behavior as a strong cross-check, but each concrete clarification still needs direct 2008 support.
- Directly supported examples include the customer lowest-price award and random tie, payment timing, supplier partial and earliest-complete alternatives, reputation ratios/exposure formula, 10% standard down payment, next-day factory schedule effects, and annual interest divided by game length.
- Not established by the 2008 source as exact game rules: zero-based day numbering and suppression policy for end-of-game RFQs/actions; fixed-point or inverse-CDF random sampling; exact rounding and numeric representation; full phase ordering; factory `(priority, line_id)` ordering and all-or-nothing lines; uniform whole-basis-point sampling of bank/storage rates; and score tie handling. These remain implementation choices or unspecified details, not adopted 08 rules merely because upstream labels them `clarified`.
- The `changed` and `new` categories remain excluded from the source-rule adoption set.

### Current 2008 source contradictions and Rust evidence

1. Section 4.2 says supplier RFQs due fewer than two days ahead are not considered, while Table 2 in the worked example (d=16) includes RFQs #3 and #8 due on day 17. The established owner decision is to follow explicit prose/equation indexing and retain contradictory table values as transcription references, not regression goldens.
2. Equation (23) prints `q'_r` on the left, while the surrounding text describes the capacity-stage partial quantity `q_r^partial`; Equation (24) uses `q'_r` as the pre-conflict quantity. This remains unresolved.
3. Production on-date allocation in `game.rs::clear_supplier_rfqs` still uses sequential `maximum_cumulative_quantity`; the equation-based `allocate_conflict_set` helper is not called by production. It cannot be promoted to `rust-supplement` merely because the helper has an isolated synthetic test.
4. The integrated earliest-complete scheduler currently receives all capacity-partial RFQs and subtracts all on-date allocations. Exact conflict-set candidate membership and residual-capacity construction remain unverified against the 2008 procedure.
5. The runtime now integrates price calculation (Equations 10–14) and reserve-price tier optimization (Equations 18–21), with synthetic regression tests. The tier optimizer is a deterministic greedy local search, not an exhaustive global optimizer; that limitation remains documented.

No new game-rule decision was made in this checkpoint. Only CI status and evidence review wording were updated. Continue by resolving the production conflict-set and Complete-candidate gaps without importing unsupported 2026 clarifications.


### Follow-up inspection: production partial-allocation order

- `validate_inputs` sorts accepted actions by `agent_id`; `clear_supplier_rfqs` then iterates actions in that order and each action's supplier RFQ commands in submission order.
- The production `maximum_cumulative_quantity` loop allocates on-date capacity sequentially in that resulting order. With scarce capacity, this makes agent-id / command order determine which request receives capacity before later requests are considered; the stage does not use the reputation-weighted Eq. (24) helper.
- The existing engine integration test `supplier_market_partial_and_complete_offers_are_independent_alternatives` exercises one large RFQ. It does not establish multi-agent conflict-set allocation or order-independent behavior. The isolated Eq. (24) synthetic helper test does not cover the production path.
- This confirms that the current sequential path is an approximation, not a coherent, source-supported `rust-supplement`. Keep Eq. (23)/(24) and Complete candidate construction unresolved; do not promote the lexicographic sequential allocation merely because it is deterministic.


### Owner decision: narrow fork-derived fallback

The owner clarified that if a 2008 contradiction cannot be resolved from the source and the current Rust implementation does not provide a coherent supplement, the necessary behavior should be imported **pinpointedly from upstream v1.1**, rather than leaving the behavior permanently unresolved. This does not authorize wholesale adoption of the 2026 fork rules.

- Fork `rules/CHANGES.md` labels Supplier allocation `changed` (weighted progressive filling by request size and reputation cubed), while Supplier alternatives are `preserved, clarified` (partial plus earliest-complete, jointly feasible).
- The allocation mechanism is therefore a specific exception to routine `preserved` / `clarified` adoption. Record it as `fork-derived-fallback`, not as a preserved 2008 rule.
- Apply it only to the unresolved 2008 Eq. (22)–(24) conflict-set allocation. Do not import the fork's posted prices, capacity arithmetic/rounding, batch timing, tie-breaking details, or unrelated 2026 changes. Preserve all clear 2008 rules.
- For earliest-complete offers, use only the jointly-feasible alternative principle to clarify candidate/residual-capacity handling; retain 2008 eligibility, pricing, and due-date rules.
- Before coding, write down the minimal mapping from 2008 conflict-set constraints to the fork's cumulative-budget feasibility, then implement behind a clearly named helper and add focused multi-agent/multi-RFQ regression tests.

This decision supersedes the earlier blanket instruction not to use 2005–2007 rules as a supplement source only for these explicitly irreducible contradictions; it does not make the 2007/2026 fork the default source of truth.


## 2026-12-05 implementation checkpoint: supplier cumulative-budget allocation

### Repository and code state

- Repository: `flashingwind/tacscm-rs`, branch `main`.
- Code commits in this checkpoint:
  - `ef31b9edba7a783d9adc3607c8f1be5006eda594`: add cumulative-budget fallback helper and focused helper tests.
  - `d5bacb325d8f2dcecaa1e04e5712cab964502a28`: connect fallback to `game.rs::clear_supplier_rfqs`; remove sequential `maximum_cumulative_quantity`.
  - `578a6cf4cacf7f2eb20b35752dffe5c36c015c58`: six-agent/two-RFQ-per-agent input-order integration test.
  - `3d924759dad027d0234c8dead6dce37da6d390c0`: rustfmt corrections after CI #145.
  - `5bb1d455d1b175563a559c0997041e9ccafa4bd8`: reputation-weighting regression test.
  - `bce423f6debad9247343706483f6e32d6d9a454a`: Complete candidate schedules only the remainder beyond its reserved OnDate partial.
  - `6709e7b89cca08ca89ae9dcaff94a4183a405139`: Complete remainder regression test.
- Latest code HEAD at this checkpoint: `6709e7b89cca08ca89ae9dcaff94a4183a405139`. GitHub files were re-fetched after each write. Dropbox/local working-copy synchronization was not checked.

### Source-to-code mapping

- The 2008 price and reserve-price stages remain unchanged. The fallback receives only positive reserve-adjusted requests.
- `AllocationRequest.quantity` maps to 2008 q'_r after reserve-price adjustment; reputation and due day come from the existing 2008 runtime.
- `cumulative_budgets[t]` maps to the current 2008 runtime's remaining cumulative supply after existing commitments, floored at zero. The fallback checks every day t >= request due day before granting one more unit.
- The progressive-filling score is the fork v1.1 §10.6 score (x_r + 1)/(q'_r * rho_r^3), compared by exact checked integer cross multiplication. A suffix range-add/minimum segment tree updates all cumulative constraints affected by each allocation.
- Exact ties use earlier due day, then stable RFQ id. This is a local deterministic tie-break; the fork's random-rank tie-break was not imported.
- The production fallback is explicitly `fork-derived-fallback`, not an official 2008 rule. It does not import fork posted-price eligibility, price calculation, capacity equations/rounding, batch timing, order protocol, or unrelated 2026 mechanics.
- The Equation (24) proportional-reduction helper remains isolated and tested as a source-reference helper; production now uses the authorized fallback because the source's Eq. (23)/conflict-set capacity treatment does not yield a coherent production procedure.
- Complete candidates are capacity-partial requests only. The scheduler keeps the OnDate partial reserved and allocates only q'_r - x_r as additional capacity; the agent-facing Complete offer remains q'_r. The existing 2008 reputation-first and equal-sharing scheduler remains unchanged.

### Regression coverage added

- Later due-date cumulative budget bottleneck.
- Reputation-weighted progressive filling.
- Exact tie stability and request input-order independence.
- Six agents submitting two RFQs each to the same scarce supplier line; reversed action input order must yield identical per-RFQ allocations, all 12 requests receive positive quantities, and equal requests differ by at most one unit.
- Complete alternative reserves only the remainder beyond an OnDate partial and completes on the first later day with sufficient capacity.

### CI status

- CI #145, run `47462138542`, was triggered for initial production integration commit `d5bacb325d8f2dcecaa1e04e5712cab964502a28`. It failed at `cargo fmt --all -- --check`; Python SDK tests, baseline generation, workspace tests, and Clippy were skipped. The log showed formatting differences only.
- Rustfmt formatting corrections and subsequent tests/fixes are included through code HEAD `6709e7b89cca08ca89ae9dcaff94a4183a405139`.
- CI #150, run `47462416215`, was observed in progress for HEAD `6709e7b89cca08ca89ae9dcaff94a4183a405139` at the time this handoff was written. Do not claim success until its conclusion and job logs are fetched.
- No local Cargo, rustfmt, or Clippy run was performed; the local container could not resolve GitHub to clone the repository.

### Documentation follow-up

- This checkpoint also updates the canonical formula audit, supplier-market reimplementation plan, README, and this handoff to reflect the new production mapping and test coverage.
- Re-fetch all updated documents after writing and verify that old claims about sequential allocation and the unintegrated helper are no longer described as current.
- Dropbox/local working-copy synchronization remains unverified.


## 2026-12-05 follow-up: CI failures and compile fixes

This section supersedes the earlier note that CI #150 was still in progress.

### Code correction commits

- `f7d206333a52a74a488029811de2a49bf64f0d4e`: imported `AllocationRequest` and `allocate_cumulative_budget_fork_fallback` into the supplier-market test module.
- `8fe23fa3f4727f490f4491fb800aed5d824ae1b5`: annotated the runtime cumulative budget array as `[u64; DAYS as usize]` after removal of the old helper left its const-generic array length uninferred.
- `4c41f6ffb352946d6c38a511a56f4f81e0e0a810`: corrected the test-module import ordering/layout reported by rustfmt.
- Latest code HEAD for the current CI attempt: `4c41f6ffb352946d6c38a511a56f4f81e0e0a810`.

### CI results

- CI #150, run `47462416215`, tested code HEAD `6709e7b89cca08ca89ae9dcaff94a4183a405139`. Formatting, Python SDK tests, and frozen baseline generation passed. Workspace tests failed to compile because the test module lacked imports for the new fallback helper and AllocationRequest, and the runtime budget array needed an explicit length. Clippy was skipped.
- CI #151, run `47462630536`, was cancelled when a newer push superseded it; no validation result.
- CI #152, run `47462635713`, tested the next code checkpoint and failed at formatting only. The rustfmt log identified the supplier_market_08.rs test import block; it was corrected in `4c41f6ffb352946d6c38a511a56f4f81e0e0a810`.
- CI #153, run `47462737607`, was observed in progress for code HEAD `4c41f6ffb352946d6c38a511a56f4f81e0e0a810`. Fetch its final conclusion and job logs before claiming tests passed.
- No local Cargo/rustfmt/Clippy run was performed. A local git clone attempt failed because the container could not resolve github.com.

### Documentation status

- Formula audit, supplier-market reimplementation plan, README, and this handoff were updated through GitHub after the production fallback and Complete-remainder changes.
- Re-fetch and check those four documents after this update. Historical dated checkpoints may still describe the state at their own date; the latest implementation checkpoint is authoritative for current code status.
- Dropbox/local working-copy synchronization remains unverified.


## 2026-12-05 follow-up: allocation performance and latest CI

### Code commits after the previous checkpoint

- `ed70212db1cbfe4e17327df684fa2b420538d5f5`: replaced per-unit full request scans with an exact-rational BinaryHeap priority queue. An infeasible request is discarded because cumulative headroom only decreases during the batch.
- `e43f581b2362978277bef4ebdf8912dbeb71330b`: grouped exact-equal next scores and batched a uniquely best request up to the next candidate's score, request cap, or suffix capacity headroom.
- `583c4b6f15a6445acb21c3ab98d85e87e1e06259`: added a unit-step reference test to verify the batched result on mixed quantities, reputations, due dates, and cumulative budgets; clarified the shared capacity-scheduler request quantity semantics.
- `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0`: applied the two rustfmt changes reported by CI #156.
- Latest code HEAD: `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0`.

### CI status correction

- CI #153 (`47462737607`) and #154 (`47463232985`) were cancelled after later pushes superseded them; they did not complete workspace validation.
- CI #156 (`47463368348`) failed at formatting only. Rustfmt requested two line-layout changes in the batched allocator; both were applied in `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0`.
- CI #157 (`47463411506`) is running for the latest code HEAD. Formatting, Python SDK tests, and frozen baseline generation have passed; workspace tests are in progress and Clippy is pending. Fetch the final result before claiming verification.
- The batch optimization preserves the unit-step priority order: equal-score candidates are granted one unit each in stable tie order; a uniquely best candidate receives consecutive units only until the next candidate's exact rational score, its own quantity cap, or the minimum suffix capacity headroom binds. A unit-step reference test covers this equivalence.


## 2026-12-05 source-mapping clarification: price stage versus capacity stage

The exact source transcription at Section 4.7.1 states that capacity constraints are disregarded while selecting winning RFQs and solving the reserve-price constraints. Therefore the runtime's reserve_adjusted values q'_r are price-adjusted quantities, not quantities already limited by capacity. The new fallback is the first production capacity allocator after the unchanged price stage; it does not double-apply a capacity cap from the price optimizer.

Section 4.4 Equation (7) can be rewritten as the suffix minimum of cumulative free-capacity prefixes: if F(t) = inventory + cumulative willing capacity through t - existing commitments due by t, then C_avl(i) = min_{k >= i} F(k). The runtime's supply(t) - committed(t) is F(t) under the corrected due-offset mapping. Requiring every new cumulative allocation due by t to remain within B(t)=max(0,F(t)) preserves the non-negative suffix availability required by Equation (22). This is the explicit mapping used by the fallback.


## 2026-12-05 upstream §10.6 quantity mapping

The inspected upstream v1.1 rules define the progressive-filling denominator using the fork's RFQ request quantity q_r. In the 2008 runtime, the capacity stage begins after the unchanged Section 4.7.1 reserve-price adjustment, so the fallback maps the fork's q_r input to 2008 q'_r (the post-reserve-price quantity), not the original pre-adjustment RFQ quantity. The same q'_r caps the allocation. This is an explicit mapping choice: it preserves the 2008 stage boundary and the 2008 Equation (24) use of q'_r, while borrowing only the fork's progressive-filling allocation procedure.


## 2026-12-05 Dropbox content synchronization check

This section supersedes earlier statements that Dropbox synchronization was unverified. The Dropbox copies under `/novel-mirai-kosen/worldbuilding/systems/surimi-scm/tacscm-rs/` were fetched and compared with GitHub main for: AGENTS.md, README.md, reproduction/SUPPLIER-MARKET-08-FORMULAS.md, reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md, SESSION-HANDOFF-2026-12-04.md, server/crates/engine-core/src/game.rs, and server/crates/engine-core/src/supplier_market_08.rs. The text matches after normalizing the additional trailing newline; supplier_market_08.rs also required normalizing a Dropbox extraction mojibake of the section sign (§). Thus content synchronization for these files is verified. The Dropbox connector does not expose local Git metadata, so the Dropbox working-copy branch, HEAD, and git status remain unverified. GitHub direct editing was used because a local Git working tree could not be inspected or executed in this environment.


## 2026-12-05 follow-up: equal-score batch boundary correction

### Code changes

- `0082641039705ce3d0168cd1445968374fbc6f75`: introduced full-round batching for equal-score requests sharing due day and denominator.
- `8928856590a8863b8cffb663e08af728e6786766`: extended the unit-step reference fixture to include such a group.
- Differential comparison against the unit-step reference exposed that the first batch implementation could allocate too many rounds when an outside candidate's score lay between group rounds. This was corrected in `d11aa4256a3fef070247fed02e5f3baaf3de05e1`: batch only full rounds whose next group score remains strictly below the next outside candidate; leave equality to the heap tie-break.
- `891b43e6f8cb1217b078a21f59c51648eba5b154`: added a regression test for this exact boundary, with expected allocation `[9, 2, 8]`.
- `5f7254340e67a98e3be579f00fd30482da9b1686` and `2875871cfc4566ae8abe18670b2849b81d6c4d5e`: rustfmt corrections.
- Latest code HEAD: `2875871cfc4566ae8abe18670b2849b81d6c4d5e`.

### CI status

- CI #159 (`47464538072`) and #161 (`47464700672`) failed at formatting only; the exact rustfmt diffs were applied.
- CI #162 (`47464730176`) also failed at formatting only; its single-line wrap was corrected in `2875871cfc4566ae8abe18670b2849b81d6c4d5e`.
- CI #163 (`47464778319`) completed successfully for the latest code. Formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all passed.


Dropbox content synchronization was rechecked after the equal-score batch correction at code HEAD `2875871cfc4566ae8abe18670b2849b81d6c4d5e` and the latest documentation updates. All seven listed files (AGENTS.md, README.md, both supplier-market reproduction documents, this handoff, game.rs, and supplier_market_08.rs) match GitHub main after normalizing line endings, trailing blank lines, and the Dropbox text extraction's `§` mojibake. Local Git branch/HEAD/status remain inaccessible through the Dropbox connector.


## 2026-12-05 final verification: CI #163

CI #163 (`47464778319`) completed with conclusion `success` for code HEAD `2875871cfc4566ae8abe18670b2849b81d6c4d5e`. All workflow steps passed: formatting, Python SDK tests, frozen baseline generation, Rust workspace tests (including the supplier allocation reference and boundary tests), and Clippy. This is the first fully successful CI run for the new production allocation fallback and its batch optimization.


## 2026-12-05 follow-up: Equation (6)–(7) capacity mapping

### Source and runtime findings

- Section 4.4 Equation (4) recurrence and Equation (5) willingness rule are already implemented. Tests cover the 99/1 expected-capacity recurrence, the 20-day full-willingness horizon, the 0.5% daily decline, and due offset 2 using the first future production day.
- `open_day()` runs `supplier_fulfillment()` before agents submit RFQs. At RFQ clearing, `supplier_lines[].inventory` is total physical stock after that day's shipments. Outstanding orders due on d+1 remain in the order list and must be reserved before diverting inventory to new RFQs.
- The production cumulative prefix is `F(t) = total physical inventory + cumulative willing future capacity - outstanding commitments due on or before t`. Its suffix minimum is the availability in Equation (7) when the source's I is interpreted as divertable inventory after reserving the d+1 commitment (`I = physical inventory - C_cm(d,0)`). The report states that I is computed after today's shipments but does not explicitly spell out this reservation; keep this as an implementation mapping, not an unqualified source fact.

### Tests added

- `supplier_market_08.rs::cumulative_budget_suffix_min_matches_equation_seven_with_next_day_reservations` compares the cumulative budgets with the direct Equation (7) helper. Synthetic fixture: physical inventory 100; existing commitments due d+1/d+2/d+3/d+4 = 30/20/70/40; future willing capacity d+1/d+2/d+3/d+4 = 50/60/70/80; resulting suffix availability for new due dates d+2 through d+5 = 90/90/120/200. The negative free-capacity day makes the suffix minimum bind.
- `game.rs::supplier_market_complete_date_responds_to_preexisting_commitment` now checks both a pre-existing d+1 order and a d+2 order against a new RFQ due d+2.
- Code commits: `af6f27a30c6767169e2be55da0a4e6dab1ef8e86` (game-level next-day commitment regression), `cb2d5240fe376fbbbee26da329db6b2f1e973c2b` (Equation 7 synthetic equivalence test), `9724d30bf50b2a0632f7c29ec660074fc6f5cb3b` (comment clarifies this is an interpretation).
- Latest code HEAD: `0ae2cee9eca253c4d68f3a0be525e77a89d74963`. CI #166 (`47466214300`) failed at formatting only; the rustfmt correction is included in this HEAD. CI #167 (`47466307673`) has passed formatting, Python SDK tests, and frozen baseline generation; workspace tests are in progress and Clippy is pending.


## 2026-12-05 CI #167 capacity-mapping verification

Latest code HEAD is `0ae2cee9eca253c4d68f3a0be525e77a89d74963`. CI #166 (`47466214300`) failed only at rustfmt; the requested line-wrap correction is included in this HEAD. CI #167 (`47466307673`) is the current run: formatting, Python SDK tests, and frozen baseline generation passed; workspace tests are in progress; Clippy is pending. Do not report full success until the final two steps complete.


## 2026-12-05 correction: Equation (7) fixture horizon

CI #168 (`47466427641`) found that the new synthetic test expected six supply entries although `cumulative_willing_supply_by_due_offset` returns one entry per expected-capacity input (five in this fixture). The implementation behavior was correct; the fixture horizon and expected vector were too long. Corrected the test to use due offsets d+2 through d+4 only: cumulative supply `[100, 100, 150, 210, 280]`, cumulative commitments `[0, 30, 50, 120, 160]`, suffix availability `[90, 90, 120]`, matching direct Equation (7) lead-time indices 1–3. CI #169 (`47493734110`) is running for code HEAD `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`; fetch its final result before claiming verification.


## 2026-12-05 final verification: CI #169

### Repository state

- Repository: `flashingwind/tacscm-rs`, branch `main` (GitHub default-branch commit history).
- Latest code HEAD verified by CI: `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`.
- Latest documentation updates are committed separately after this code HEAD; GitHub direct file editing was used. The Dropbox working-copy branch, HEAD, and local git status are not exposed by the connector.

### CI result

- CI #169, run `47493734110`: `success`.
- All steps completed successfully: formatting, Python SDK tests, frozen baseline generation, Rust workspace tests, and Clippy.
- The run followed correction of the Equation (7) synthetic fixture horizon. The helper returns one due-offset supply entry per expected-capacity input; the corrected fixture therefore uses five supply entries, not six.
- Corrected fixture values:
  - Due-offset supply: `[100, 100, 150, 210, 280]`.
  - Cumulative commitments: `[0, 30, 50, 120, 160]`.
  - Suffix availability for due offsets d+2 through d+4: `[90, 90, 120]`.
  - Direct Equation (7) comparison: lead-time indices 1–3.
- This is successful code and test-suite validation. It does not establish complete conformity with every TAC SCM-08 rule or resolve the source's remaining internal contradictions.

### Remaining caveats

- The interpretation of Equation (7)'s inventory I as divertable stock after reserving d+1 commitments remains an implementation mapping; the report does not explicitly state this reservation.
- The source conflicts in Sections 4.2, 4.4, and 4.7.2 remain documented and are not resolved by CI.
- Dropbox content synchronization after the latest GitHub documentation commits has not yet been checked. Dropbox local Git branch/HEAD/status remain unavailable through the connector.


## 2026-12-05 continuation: reserve-price optimizer and winning-set search

### Code state
- Latest code HEAD: `2c3d3db6d06599805872e3e6ec861f67bd047b22` in `flashingwind/tacscm-rs` main.
- `supplier_market_08.rs` now includes `reserve_price_optimizer_matches_exhaustive_small_integer_oracle`. It enumerates all integer quantity vectors for a small fixed-selected-set fixture with an existing commitment, checks each RFQ's reserve-price constraint through the formula helpers, and compares the optimizer result against maximum total q' and earlier-due tie priority.
- The stale comment above `candidate_price_available_capacity` was corrected: Equations (11)–(14) were visually checked against the original CMU-ISR-08-117 PDF, printed page 10.
- `select_winning_reserve_price_quantities` now evaluates cumulative low-reserve threshold exclusions at each lead time, both individually and in pairs across distinct lead times. Candidate outcomes are compared by total q' and then by earlier-due quantity priority.
- Regression `winning_set_search_finds_cross_lead_pair_exclusion` covers a case where either exclusion alone leaves total q' at 3, while the pair raises it to 5.

### Explicit remaining limitation
- This is still bounded local search, not exhaustive global optimization. Combinations requiring three or more distinct lead times and exclusions of unconstrained RFQs are not searched. Exact global Section 4.7.1 winning-set maximization remains unproven.
- The exhaustive oracle test validates quantity optimization for a fixed selected set; it does not independently validate the pricing equations or the global winning-set search.
- Do not use conflicting worked-example Table 1–4 values as golden tests. Preserve the source priority policy: prose and displayed equations over conflicting worked tables.
- Preserve the owner-authorized `fork-derived-fallback` only for the irreducible Equation (22)–(24) production capacity-allocation ambiguity. Do not extend it to the Section 4.7.1 pricing/winning-set stage.

### Verification
- CI #172, run ID `47511906431`, code head `67207366c6556ba5f30f015b787930097baf2a38`: formatting, Python SDK tests, frozen baseline generation, Rust workspace tests, and Clippy all passed.
- CI #174, run ID `47512955536`, code head `2c3d3db6d06599805872e3e6ec861f67bd047b22`: formatting, Python SDK tests, frozen baseline generation, Rust workspace tests, and Clippy all passed.
- CI #170/#171/#173 failed only at rustfmt before tests ran; the reported formatting corrections were applied and superseded by the green runs above.

### Next work
- Continue the Section 4.7.1 audit: assess whether a bounded search beyond pairs is warranted without unacceptable runtime cost, and keep any remaining non-exhaustiveness explicit.
- Then continue source-to-code audits of supplier reputation precision, Section 4.8 delivery/payment edge cases, and the remaining customer-market, finance, production, RNG, protocol, and scoring rules.
- Work is prohibited; Dropbox is prohibited. Use GitHub only. Do not stop unless explicit user permission or a decision is genuinely required.


## 2026-12-06 continuation: documentation aligned with reserve-price runtime

### Repository state
- Repository: `flashingwind/tacscm-rs`, branch `main`.
- Code HEAD audited: `2c3d3db6d06599805872e3e6ec861f67bd047b22`.
- Documentation update commit: `bae4c6e94e95f4de787c5ca347c6c3cac932f8c9` (README).
- Latest verified GitHub Actions run for that code HEAD: CI #174, run `47512955536`, conclusion `success`.

### Code/documentation comparison
- Inspected `server/crates/engine-core/src/supplier_market_08.rs` and `server/crates/engine-core/src/game.rs` at the current main branch.
- `game.rs::clear_supplier_rfqs` calls `select_winning_reserve_price_quantities`; the runtime no longer assumes `q'_r=q_r` for price-eligible RFQs.
- The selector applies the tier-wise prefix optimizer and cumulative low-reserve threshold exclusions individually and in pairs across distinct lead times.
- `reserve_price_optimizer_matches_exhaustive_small_integer_oracle` checks the fixed-selected-set quantity optimizer against exhaustive integer enumeration for a small fixture. `winning_set_search_finds_cross_lead_pair_exclusion` checks a pair-only cross-lead improvement.
- The search remains bounded: combinations spanning three or more distinct lead times and exclusions of unconstrained RFQs are not searched. Global Section 4.7.1 winning-set optimality remains unproven.
- Equations (10)–(14) pricing and the Equation (18)–(21) optimizer are integrated. The production capacity allocator remains the owner-authorized `fork-derived-fallback` for the unresolved Equation (22)–(24) conflict-set/individual-cap ambiguity; this is not an official 2008 rule. The Equation (24) helper remains a reference helper, not the production allocator.
- The Complete alternative scheduler reserves the OnDate partial and schedules only the remaining quantity; the Complete offer remains for full (q'_r) and retains the OnDate unit price.

### Documentation change
- `README.md` previously contained stale current-state claims that the joint reserve-price optimizer was not implemented and that runtime still assumed `q'_r=q_r`. Those statements no longer matched the code and were removed from the current implementation summary.
- Replaced the README implementation summary with the current code mapping, bounded-search limitations, project-level capacity fallback caveat, known Equation (7) inventory interpretation, and local-adapter boundary.
- Added CI #174 as the latest verified code/test checkpoint. Older detailed CI checkpoints were removed from README's current-status section; the chronological handoff retains the historical record.
- Re-fetched README after the update and confirmed the new implementation summary is present.

### Verification and limits
- CI #174 for code HEAD `2c3d3db6d06599805872e3e6ec861f67bd047b22` passed formatting, Python SDK tests, frozen-baseline generation, Rust workspace tests, and Clippy.
- No Rust code was changed in this documentation update; no new code test run was needed.
- This check does not prove global winning-set optimality or full TAC SCM-08 server conformance.
- GitHub was the editing surface. Local Dropbox working-copy branch/HEAD/status were not inspected and no synchronization claim is made.

### Next audit targets
1. Continue Section 4.7.1 winning-set search assessment without overstating its completeness.
2. Audit supplier reputation precision and Section 4.8 delivery/payment edge cases against code and the 2008 source.
3. Continue source-to-code checks for customer market, finance, production, RNG, protocol, and scoring; update the relevant normative/implementation documents and this handoff as discrepancies are confirmed.


## 2026-12-06 follow-up: reputation and supplier payment code audit

### Source/code comparison
- Compared CMU-ISR-08-117 Section 4.5 (source transcription lines 297–328) with `supplier_market_08.rs::reputation_ppm`, `SupplierRfqQuantityStages::reputation_exposure`, and `game.rs::reputation_ppm` / reputation update path.
- Equation (8) order ratio and Equation (9) normalization are represented as integer parts-per-million arithmetic. Runtime uses initial offered/purchased endowment 2,000 each, daily recovery 100 each, and acceptable purchase ratios 0.75 for single-source components and 0.45 for multi-source components (Table 7). Reputation is capped at 1.0. The source's equations do not prescribe fixed-point precision or integer truncation; ppm flooring is an implementation representation, not a separate source rule.
- Reputation exposure uses the maximum of capacity-limited partial quantity, accepted Complete quantity, and 20% of reserve-adjusted (q'_r), matching Section 4.5. Regression tests cover each alternative and reject an accepted Complete quantity above (q'_r).
- Compared Section 4.8 with `game.rs::final_settlement` and `historical.rs::historical_supplier_final_settlement`. Orders are settled by due date and then acceptance ordinal; the supplier delivers as much as available on the final day. The implementation retains the original down payment, charges the delivered balance, and does not refund the down payment on the undelivered remainder. Section 4.8 says the supplier bills a portion immediately and the remainder when shipped, but does not explicitly define a refund for the undelivered remainder. The no-refund behavior therefore remains a local implementation assumption, not a source-confirmed rule.
- `rules/RULES.md` and `README.md` do not claim that ppm precision or the no-refund behavior is specified by the source. The README explicitly labels no-refund as a local assumption. No confirmed source/document mismatch was found in these two areas; no normative rule text was changed.

### Remaining audit boundary
- This was a focused audit of reputation and supplier payment/final settlement. It does not complete the remaining customer-market, finance, production, RNG, protocol, or scoring source-to-code review.


### README notation cleanup
- Replaced accidental parenthesized variable notation in the README with code-formatted `I` and `q'_r`; no semantic change.
- Commit: `34bd31093f0aca7e1adf75d695cfab31d7aaf2b4`.


## 2026-12-06 continuation: customer-market source-to-code audit

### Repository and source state
- Repository: flashingwind/tacscm-rs, branch main.
- Audited code HEAD: 2c3d3db6d06599805872e3e6ec861f67bd047b22.
- Documentation was updated after that code HEAD; no Rust source changes were made.
- Primary source: CMU-ISR-08-117 (May 2008), Sections 5.1–5.3, Equations (25)–(27), Table 7. Source transcription: flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md, lines 616–668 and 755–762.
- Additional cross-version source: flashingwind/surimi-scm/research/sics-0.8.18-source-audit.md, lines 81–96. It identifies the inspected SICS code as TAC SCM Server 0.8.18 / 2006 and explicitly says that the 2008 MinneTAC implementation may differ.

### Code paths inspected
- server/crates/engine-core/src/game.rs, blob 6460327f20ee32d7f892d0ff32069e6add3389a9.
- generate_customer_rfqs: lines 3136–3262.
- award_prior_bids: lines 2974–3125.
- Customer offer validation: lines 3855–3910.
- Delivery schedule validation: lines 2474–2580.
- customer_settlement: lines 2750–2971.
- final_settlement: lines 4803–4944.
- Relevant tests: penalty scaling lines 7336–7353; seeded tie selection lines 7356–7410; terminal settlement lines 8133–8192.

### Confirmed source alignment
- High/Mid/Low RFQ counts are independently Poisson with segment-specific target means. Initial mean ranges, quantity 1–20, lead time 3–12, reserve 75–125%, penalty percentage 5–15%, and trend bounds/recurrence match Table 7 and Equations (25)–(27).
- The requested product is selected from the product catalog for the market segment. The reserve price is derived from the nominal product price (sum of the four component base prices) and the sampled reserve percentage.
- Each agent sees the same RFQs. One offer per agent/RFQ is accepted; the runtime stores only the unit price, with full quantity and exact due date implicit. It validates the price range, awards the lowest qualifying price, resolves ties by seeded uniform selection, and notifies the winner on the next day.
- Awarded RFQs are removed. Unawarded RFQs expire after the issue day.
- Customer delivery requires a delivery line whose quantity exactly equals the full order quantity. A shipment scheduled on day d arrives on day d+1. Payment is credited on the later of the due date and arrival day.
- Late penalties accrue daily after the due date, stop at five charges, and cancel the order on the fifth charge. Final settlement applies remaining charges up to five.

### Explicitly unresolved source boundaries
1. Penalty quantity multiplier: Runtime formula is quantity × reserve × percentage / 100 (game.rs 3187–3210). The 2008 source specifies a penalty percentage/range but does not explicitly show the quantity multiplication. SICS 0.8.18's 2006 DefaultCustomer.java uses that multiplier (surimi-scm source audit lines 81–96); 2008 MinneTAC parity remains unverified. Keep this as a runtime carry-over, not a proven 2008 rule.
2. Terminal RFQ suppression: Runtime only creates RFQs with due day <=219 (game.rs 3211–3212), and rejects offers submitted on day219 (3871–3878). The 2008 source describes daily RFQ issuance but does not explicitly define this terminal-window policy. Treat it as a local end-of-game boundary.
3. Partial customer shipments: Runtime delivery validation requires one line with the exact full order quantity (game.rs 2489–2493). Section 3.2 describes sequential delivery schedules that stop when finished-PC inventory is exhausted, but does not unambiguously settle partial shipment of an individual customer order. Section 5.2 requires a full-quantity bid but not necessarily one full-quantity shipment. Keep the runtime one-line/full-quantity behavior as a stricter local protocol contract, not a proven 2008 rule.
4. First penalty boundary: Runtime charges when current day is strictly greater than due day (2757–2765), so the first charge is on the following day. The 2008 prose does not define the comparison boundary more precisely. Keep the day-after interpretation labeled as runtime behavior.

### Documentation outcome
- rules/RULES.md already states the full-quantity, exact-due-date, reserve-price, lowest-price, random-tie, next-day award, daily-penalty, five-day-cancellation, and payment rules. No confirmed normative mismatch was found, so it was not changed.
- rules/PROFILE.md already records the Table 7 customer ranges and demand equations without asserting the quantity multiplier. It was not changed.
- README.md now discloses the quantity-multiplier provenance, terminal RFQ boundary, full-quantity delivery behavior, and first-penalty boundary as runtime details.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md now contains the full customer-market source-to-code audit.
- No author rule decision was made; no decision ledger was created or changed.

### Verification
- Re-fetched and compared the source transcription and SICS audit sections noted above, the current RULES.md/PROFILE.md, and the exact game.rs code paths.
- No Rust code or tests were changed or run. This documentation update does not establish full TAC SCM-08 conformance.
- GitHub was the editing surface. Dropbox/local working-copy state was not inspected; no synchronization claim is made.
- Yomiyasu lint/check was not run. The Japanese handoff update was written manually; the target repository's skill script could not be executed in this environment.

### Next audit sequence
1. Finance: bank balance recurrence, deposit/loan rates, day basis, supplier/customer cash-flow ordering, storage cost, negative balance interest.
2. Production: factory capacity, product cycles/BOM, sequential scheduling, component availability and next-day use, shipping timing.
3. RNG/reproducibility: distributions, random draw boundaries, named-stream design, tie symmetry, seed/identity behavior; distinguish local deterministic choices from source rules.
4. Protocol compatibility: keep local CBOR/stdio/TCP adapter separate from original AgentWare claims.
5. Scoring/finalization: final bank balance, remaining orders, inventory valuation, terminal penalties and settlement.


### Commit record for the customer-market documentation update
- README.md: e49223fad82ac9fb4615a032fee75f93db645952.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 9afe5ea494491af74de07174cbca67583d91fd20.
- SESSION-HANDOFF-2026-12-04.md: 315408bda61adf28cae56547447f0f735dff1c4c.


## 2026-12-06 continuation: finance and storage source-to-code audit

### Repository and source state
- Repository: flashingwind/tacscm-rs, branch main.
- Code HEAD audited: 2c3d3db6d06599805872e3e6ec861f67bd047b22.
- Primary source: CMU-ISR-08-117 (May 2008), Sections 3.3–3.4 and Table 7. Source transcription: flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md, lines 137–163 and 763–765.
- No Rust code was changed.

### Code paths inspected
- game.rs blob 6460327f20ee32d7f892d0ff32069e6add3389a9:
  - GamePlan::materialize: lines 221–245.
  - open_day: lines 1407–1418.
  - finance_open: lines 2200–2258.
  - storage_open: lines 2260–2307.
  - inventory_value_microcredits: lines 3367–3409.
  - inventory_close: lines 3411–3471.
  - final-day transition and final_settlement: lines 1442–1478 and 4693 onward.
- historical.rs blob 0855831098acc5aba6a54b45576c145368efc980:
  - loan/storage percent mappings: lines 48–76.
  - daily bank balance rounding/update: lines 90–113.
  - storage daily charge and precision bounds: lines 115–190.

### Confirmed source alignment
- Negative opening balances use the daily loan-interest recurrence \(b_{d+1}=(1+\alpha/E)b_d+credits_d-debits_d\); positive balances use the deposit-interest recurrence with \(\alpha'\). E is 220 simulated days.
- Runtime applies interest to the opening balance before the day's storage charge, supplier deliveries, customer settlements, and other same-day credits/debits. This matches the source recurrence's order: interest on b_d, then credits_d and debits_d.
- Deposit rate is exactly half the loan rate, as in Table 7. Negative balances are permitted.
- Storage value includes component inventory at component base prices and finished PCs at the sum of the base prices of their four BOM components. This matches the source's component-base-price valuation basis.
- Table 7 parameter ranges are represented: loan rate 6–12%, deposit rate 0.5 × loan rate, storage rate 25–50%.

### Runtime-specific assumptions and unresolved boundaries
1. **Whole-credit interest rounding:** historical_finance_balance rounds the resulting balance to whole credits using floor(x + 0.5)-style behavior; negative half ties move toward zero. The source gives the daily recurrence but no rounding/precision rule.
2. **Rate distribution:** loan sampling uses an integer sample 0..=11 mapped to [6,7,7,8,8,9,9,10,10,11,11,12]%. Storage sampling uses 0..=49 mapped to [25,26,26,27,27,...,49,49,50]%. Deposit rate is loan_rate/2. The source gives the ranges but not the discrete mapping or endpoint weights.
3. **Storage daily formula:** runtime uses r=(1+S)^(1/220)-1, not S/220. Daily rates at 25% and 50% annual storage are approximately 0.001014803434523334 and 0.001844722629823463. The source says annual storage cost over 220 days but does not specify the conversion formula. Treat the root conversion as a runtime assumption.
4. **Storage rounding:** daily charges are rounded to whole credits with half-up rounding and directed 24-decimal bounds. A precision ambiguity is returned if the bounds do not agree. The source does not define this.
5. **Storage timing:** storage_open runs before supplier_fulfillment and factory_execution. It values inventory already present at day opening, i.e. stock from the previous inventory close. Current-day receipts and production enter inventory at inventory_close and are charged at the next day's opening. The source says to charge inventory held at the end of every day; the runtime assesses the prior close at the next open. There is no storage_open after final-day inventory_close, so terminal closing stock is not charged. The source does not explicitly define this terminal boundary.

### Documentation changes
- rules/RULES.md now includes the end-of-day inventory storage basis and bank Equations (1) and (2) with E=220.
- rules/PROFILE.md was not changed because its Table 7 ranges and source/runtime distinction were already correct.
- README.md records the runtime-specific sampling, rounding, storage conversion, and timing choices without promoting them to official 2008 rules.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md contains the detailed source-to-code audit.
- No author rule decision occurred; no decision ledger change was made.

### Verification
- Re-fetched the source transcription, rules, profile, game.rs, and historical.rs sections. The daily storage root values at 25% and 50% were independently recalculated from the runtime formula.
- No Rust source or tests were changed or run. This is a documentation update, not a CI or conformance result.
- Yomiyasu lint/check was not run; the English technical documents were edited directly. Dropbox/local working-copy state was not inspected.

### Next audit sequence
1. Production: factory capacity, BOM/cycle requirements, sequential production, component availability and next-day use, delivery schedule ordering.
2. RNG/reproducibility: distribution sampling, random draw boundaries, named-stream design, symmetry/tie behavior, seed and participant identity.
3. Protocol compatibility: local CBOR/stdio/TCP adapter versus the original AgentWare interface.
4. Scoring/finalization: final bank balance, inventory valuation, final-day deliveries, penalties, and terminal settlement.


### Commit record for the finance/storage documentation update
- rules/RULES.md (end-of-day storage basis and bank equations): 30607fc018dc7f93dbf506ac669fa07e0e5440f6.
- rules/RULES.md (interest-rate disclosure sentence): a6a578df1ea733670eb322b60a4a96c18d5c7182.
- README.md: 2eff64248d6d6048e80f0735883d71cdb13fc69b.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 8daa0a0a1aa4fda45b30efe2f07d343e0097c0f1.
- SESSION-HANDOFF-2026-12-04.md: f10e7dc7da983f59d29709b8be8fe5c4d2338cb9.


## 2026-12-06 continuation: production and factory source-to-code audit

### Source and code
- Source: CMU-ISR-08-117 Sections 3.1–3.2, 4.3–4.4, 5.3, Tables 5–7; transcription lines 99, 121–139, 237–239, 269–280, 675–719.
- Code HEAD: 2c3d3db6d06599805872e3e6ec861f67bd047b22.
- game.rs blob 6460327f20ee32d7f892d0ff32069e6add3389a9:
  - FACTORY_CYCLES and product/component catalogs: 28–196.
  - open_day: 1407–1418.
  - supplier_fulfillment: 2309–2472.
  - factory_execution: 2474–2747.
  - inventory_close: 3411–3471.
  - action schedule validation: 3912–3975.

### Confirmed alignment
- Factory capacity is 2,000 cycles/day.
- All 16 BOM rows (four components, required cycles, market segment) match Table 5. All ten component variants, base prices, and supplier mappings match Table 6.
- Each PC consumes one unit of each of its four components; cycle consumption is product cycles × quantity.
- Components delivered by suppliers enter pending inventory and become usable after inventory_close, on the following day. The source transcription explicitly states that components can be used for production the day following delivery (line 99).
- Production is executed in the next day's factory phase; newly produced PCs enter finished-goods inventory at inventory_close and cannot be shipped in the same factory phase.
- Delivery uses finished PCs already in inventory and arrives one day after the delivery schedule day. Delivery processing precedes production processing.

### Local semantics and unresolved source boundaries
1. Both schedules are sorted by ascending (priority, line_id). The source says schedules are processed sequentially but does not define priority or this tie-break.
2. Production lines are atomic: all requested units must fit in remaining cycles and all four component inventories. Otherwise the entire line is rejected and later lines are still evaluated. The source does not define line-level partial production or failure handling.
3. Delivery lines are atomic, must equal the order's full quantity, and are rejected if inventory is insufficient. Section 3.2 says schedules specify products and quantities and process sequentially until inventory is exhausted; it does not unambiguously state whether an individual order may be partially shipped. The one-full-quantity-line contract is a stricter local behavior.
4. Protocol limits of 256 production lines, 4,096 delivery lines, and one delivery line per customer order are local adapter/engine constraints.
5. Day-219 production/delivery actions are rejected because they cannot enter a later usable inventory/shipment day. This terminal cutoff is not spelled out in the source using the same action semantics.

### Documentation outcome
- sdk/PROTOCOL.md now documents ascending priority/line_id ordering, atomic line execution, delivery-before-production order, and next-day availability.
- README.md records source-matching BOM/capacity and labels local schedule semantics.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md adds the detailed production audit and refines the customer partial-shipment caveat using Section 3.2.
- rules/RULES.md and rules/PROFILE.md were not changed; their source-level production descriptions and values were already aligned.
- No author game-rule decision occurred; no decision ledger change.

### Verification and limits
- Re-fetched source transcription, RULES.md, PROFILE.md, PROTOCOL.md, and game.rs.
- Compared all 16 BOM rows and ten component catalog entries against the code.
- No Rust code or tests were changed or run. This is not a claim of original Java factory equivalence.
- Next: RNG/reproducibility, protocol compatibility beyond the local adapter contract, then scoring/finalization.


### Commit record for the production/factory documentation update
- sdk/PROTOCOL.md: 6e919e2bae278f3650ef7f4ad77b933e4299b35b.
- README.md: c9849da1e929521513e3511b9cf004f83d692cb3.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 9d4ca9e3ddfd822f50d39102abe1a12f68d49329.
- SESSION-HANDOFF-2026-12-04.md: 4cf7fd05ae52af6c57f67c604d2505ab15483f40.


## 2026-12-06 continuation: RNG and reproducibility audit

### Source and code
- Source: CMU-ISR-08-117 Sections 4.3, 5.1–5.2, Equations (3), (25)–(27), Table 7. It defines random variables/distributions but no PRNG, seed derivation, or replay protocol.
- Code: engine-core random.rs blob 0be322dbdfd98b45e7d260ddceeed0a6619d0273; crypto.rs blob 5c437cf5df9a8f4b10a234e18398c1ccd02fc648; game.rs blob 6460327f20ee32d7f892d0ff32069e6add3389a9.
- Root seed is a caller-supplied 32-byte value to GamePlan::materialize. Profile ID is tac-scm-08. sdk/PROTOCOL.md only describes --block-index as a seed source; the mapping to root_seed is not specified in that protocol.

### Confirmed implementation
- Named stream keys use HMAC-SHA256(root_seed, profile_id || NUL || stream_name), with ChaCha20 output and a zero 96-bit nonce. Each stream has its own key and byte position.
- Inclusive uniform integer ranges use rejection sampling, avoiding modulo bias. Signed ranges are mapped through the same sampler.
- Poisson counts use inverse-CDF sampling with directed Q448 fixed-point intervals and no floating-point state.
- Uniform permutations sort candidate IDs and use independent rank streams. Tie selection traces include candidates, selected index, and winner.
- Dynamic random-draw events include stream name, ordinal, raw u64, and result. State snapshots include active stream byte positions and retired-stream SHA-256 commitment/count.
- Initial plan and supplier capacity draws are consumed during setup and are not emitted as individual random-draw events; materialized parameters, initial supplier state, seed commitment, and retired-stream commitment preserve deterministic state identity.

### Source/runtime differences
- The source does not prescribe PRNG or seed algorithms; ChaCha20/HMAC-SHA256 named streams are local implementation.
- Q0 source intervals are sampled as inclusive integer means by runtime; trend epsilon is quantized to integer nanounits at 1e-9 steps.
- RFQ attributes use separate named streams and inclusive integer samplers. Supplier initial capacity uses inclusive 357..=743 for nominal 550 although the source only says typically ±35%. Supplier daily capacity random(-0.05,+0.05) uses raw-u64 mapping and truncation toward zero; distribution/rounding are unspecified by source and already recorded in the supplier formula audit.
- Customer ties are uniform seeded permutations; source only says random selection.
- --block-index to 32-byte root seed derivation remains outside the local agent protocol and was not verified.

### Verification and limits
- Existing unit tests cover HMAC/ChaCha vectors, a named-stream vector, Poisson boundaries, permutation replay, and exchangeability across roots. No tests were run during this documentation-only audit.
- No Rust source or tests were changed. Deterministic replay for the local engine is not proof of original Java server RNG parity.
- Next audit: protocol compatibility against the original AgentWare interface, then scoring/finalization.


### Runner seed boundary clarification
- game-runner planned mode takes ROOT_SEED_HEX separately from BLOCK; the block index is passed to agents as --block-index and is not used to derive the engine root seed in that path.
- The seed manifest publishes SHA-256(root_seed), seed_reference=runner-secret, derivation_id=hmac-sha256-named-stream/v1, prng_id=chacha20-rfc8439/v1, and sampler IDs. The raw root seed is not in the public manifest.
- batch mode derives local seeds as SHA-256(ordinal.to_be_bytes()).
- This narrows the earlier open question: the planned runner does not map block-index to root_seed; the engine root seed is an independent explicit input.


### Commit record for the RNG/reproducibility documentation update
- sdk/PROTOCOL.md (agent block index versus engine root seed): 85649d0116ca5ba4f615363bff8c7c0e8d0b9e8b.
- README.md: d14d21bcc9faae5853472eceaf981d93329c8c1a.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 6e4598f74195e0557d22bacd915b9680c66433e4.
- SESSION-HANDOFF-2026-12-04.md: c24b1233553f1eba8fcf0334da54279f6e5b02a2.


## 2026-12-06 continuation: local protocol and AgentWare boundary audit

### Findings
- The 2008 source says message formats/content are available in the software documentation, but does not include the wire schema. Separately, the 2006 SICS paper identifies Java AgentWare and says the compact-binary Internet protocol remains unspecified; the AAAI-08 page confirms a TCP-based agent-programming interface.
- The local Rust runner's CBOR/stdio/TCP protocol is not an AgentWare implementation. No original AgentWare message schema, Java API mapping, or framing source was found in the inspected repository. Exact interoperability remains unverified.
- Local stdio mode starts six agent processes, one per game, and communicates through stdin/stdout. The no-network statement applies only to this mode.
- The local frame is a 4-byte big-endian length plus canonical CBOR. Schema IDs, 2 MiB agent-to-runner limit, 16 frames/window, 250 ms startup grace, 15 s action deadline, 64 KiB stderr capture, message sequence, receipts, revisions, defaults, and schema/economic rejection split match sdk/PROTOCOL.md and rules/TIMING.md.
- Optional remote mode uses tac-scm-session/1 over TCP, per-seat authentication, one read-only spectator, TLS for non-loopback binds, and replay of bootstrap/last commit/current observation/receipt on reconnect. These are local harness features.
- sdk/PROTOCOL.md was clarified so the no-network statement is scoped to local stdio mode and remote spectator/recovery behavior is documented.
- No code or tests changed; no AgentWare interoperability test was performed.

### Next audit
- Scoring and finalization: final bank balance, inventory valuation, terminal customer/supplier orders, final-day penalty and storage boundaries, score ordering, and any tie-break.


### Commit record for the local protocol/AgentWare boundary audit
- sdk/PROTOCOL.md: 51bf9a1c4cdbd6a097079d1b192c1971f535ed64.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 1bed064d2b5fe81d8c7e22eed9ec751429bcedd9.
- SESSION-HANDOFF-2026-12-04.md: 1141e4850d031f680a6ffe97e6689b3de3dc5790.


## 2026-12-06 continuation: scoring and finalization audit

### Findings
- Source Sections 2 and 7 declare the winner as the agent with the highest bank balance at game end; no tie-break is specified.
- Runtime scores are post-final_settlement agent cash only. No inventory or other economic-summary metrics are added.
- GameFinished and GameResult expose six cash_microcredits entries sorted by agent_id, not by score. The runner does not choose a winner or break ties.
- Section 5.3 explicitly requires all remaining penalties, up to five days, to be charged to pending customer orders after the last day. Runtime does this and cancels on the fifth penalty.
- Section 4.4 explicitly requires suppliers to ship as much as possible for late unshipped orders on the final day. Runtime allocates remaining inventory by due_day then ordinal; ordinal is a local tie-break.
- Runtime retains supplier down payments even if no quantity is delivered. The source does not specify refund behavior for unshipped orders; no-refund remains a local assumption already noted.
- Runtime's normal customer settlement pays on the later of due day and delivery day. A final-settlement fallback pays any remaining DeliveredPending order; under standard day/action limits, valid shipments should already settle by day 219.
- Final-day closing inventory is not charged by a later storage_open; this terminal storage boundary is already documented as unresolved.
- Updated RULES.md, sdk/PROTOCOL.md, README.md, and DOCUMENTATION-ALIGNMENT-REVIEW. No code or tests changed.


### Commit record for the scoring/finalization documentation update
- rules/RULES.md: fab99f2357fb1947007b07cd10e9bab41b107f0e.
- sdk/PROTOCOL.md: 7c4aeccebab48c7d1ab264e3e83d18106e78489d.
- README.md: bb4c00786f173f3d0545265364fc128a70834979.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 138def0f5a45e05f5e295465c929c5cbebd6c0d0.
- SESSION-HANDOFF-2026-12-04.md: 83c63646b9ed333276aa61f36aafbcb6577a95da.


## 2026-12-06 consolidated documentation audit status

Completed source-to-code documentation areas:
- Customer market and RFQ bidding/penalties/payment.
- Supplier market capacity, allocation, pricing, reputation, and settlement.
- Finance, interest, and storage-cost timing.
- Production BOM, component availability, factory capacity, and shipment scheduling.
- RNG/reproducibility and seed provenance.
- Local protocol implementation and the boundary with original AgentWare.
- Scoring and terminal settlement.

Remaining external verification:
- Original 2008 AgentWare software documentation/source was not available in the inspected repository; exact wire-level interoperability remains unverified.
- No Rust code or tests were changed/run in these documentation passes.
- Yomiyasu lint/check and Dropbox synchronization were not verified.


### Commit record for the consolidated audit status
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 1119f945f6378914b374559d22903a798a8dfbf8.
- SESSION-HANDOFF-2026-12-04.md: 2d7854eb3b91a0190a3bfc7063c3bd1b4e48460e.


### External AgentWare reference check
- The 2008 source transcription says message formats/content are in the software documentation (line 722), but does not include the wire schema.
- The AAAI-08 page confirms a TCP-based agent-programming interface: https://www.aiinternational.org/Conferences/AAAI/2008/aaai08trading.php.
- Eriksson, Finne, and Janson (AI Communications 19(1), 2006), Section 4.2, p. 7, describes Java AgentWare and says the compact-binary Internet protocol remains unspecified: https://citeseerx.ist.psu.edu/document?doi=6bf53da509fe789d460643a64bb4a89ecdd7a436&repid=rep1&type=pdf#page=7.
- SourceForge describes a Java-based server and agent library, but the Browse Code endpoint was inaccessible. A later 0.9.2 API-doc page was not treated as proof of the exact 2008 API.
- The exact 2008 wire mapping remains unverified; no AgentWare source was inspected.


### Commit record for the external AgentWare reference clarification
- sdk/PROTOCOL.md: 770c035f81f23d6c62f8dfff970bdd606cac50d3.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 33198a8a6c1fac2d56553306890407a4e35e6215.
- SESSION-HANDOFF-2026-12-04.md: 99598e504af44a669273f28b380036998f83dba3.


## 2026-12-06 continuation: recovered AgentWare client evidence

- Park (2010), §4, p. 4287, documents DAUTAC2008 using TAC SCM AgentWare, Java 1.4+, scmaw.jar, aw.conf, and local scmserver.jar. Figure 8 shows localhost:6582. The paper does not name the AgentWare version.
- The public chadac/tacscm2015 mirror at commit ed0b18008a4649fa8f454731d1248f29cff88997 is AgentWare 0.9.6 beta with TAC05 support, source updated in 2005. It is not proven to be the 2008 tournament package.
- 0.9.6 beta client code sends an 8-byte TACT header and 4-byte big-endian int-length frames containing BinaryTransport messages. Main defaults to localhost:6502 but allows serverPort override, so the paper's 6582 does not by itself prove a different version.
- The client sends AdminContent.AUTH with name/password/client.version and registers the SCM Transportable set in SCMInfo. SCMAgent supplies market/order/inventory/factory/bank/daily lifecycle callbacks.
- Exact 2008 AgentWare archive/version, official User Guide/Javadoc, and server-side registry remain unverified. No code or tests changed.
- Detailed record: surimi-scm/research/agentware-2008-documentation-audit.md.


### Commit record for the recovered AgentWare client evidence
- sdk/PROTOCOL.md: 47a9bbf307e8eadc17fbc4213e4073109c6982ea.
- reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md: 8b70d8565a09f6e2364cea84ac2dc6a5a332f758.
- SESSION-HANDOFF-2026-12-04.md: a0c3f6875d50c38b2d4576d81f3663e1b30bd3e3.


## 2026-12-06 continuation: RFC 8949 protocol direction and CBOR implementation check

### Author direction confirmed in conversation
- The project needs a clearly specified client/server communication standard and a game that can execute the 2008 TAC SCM rules. Historical AgentWare wire compatibility is not a requirement.
- The current CBOR standard is acceptable. The local agent protocol is therefore an independently specified modern protocol; it is not intended to reproduce the 2008 AgentWare wire protocol.
- This is a project direction confirmed by the author in this conversation. No separate decision-register file exists in this repository (the earlier handoff's repository survey also found none); no new decision-register convention was introduced.

### Existing design and source files inspected
- Main before this documentation update: `21c1a9f68a12bd16ae0c2186c03dc19670bfa956`.
- `sdk/PROTOCOL.md` already specified deterministic CBOR under RFC 8949 §4.2.1, 4-byte big-endian framing, and a local stdio/TCP adapter distinct from AgentWare.
- `sdk/tac_scm_sdk/cbor.py` encodes preferred integer/length arguments, sorts map keys by encoded length then bytes, and rejects non-NFC text, duplicate/out-of-order map keys, indefinite/reserved arguments, tags, floats, unsupported simple values, and trailing bytes.
- `server/crates/engine-core/src/cbor.rs` emits preferred integer/length arguments and deterministic length-first map-key order. The runner's `decode_canonical` re-encodes and compares the full item, and rejects duplicate map keys.
- Implementation gap found: the Rust text encoder/decoder does not independently enforce NFC normalization, while the Python SDK does. The protocol's NFC rule is an application-profile restriction, not a requirement of RFC 8949 itself. The Rust-side NFC check remains to be implemented and tested; until then, do not claim full cross-implementation enforcement of the stated profile.
- The CDDL schema remains the normative message shape; the CBOR profile and application schema are separate layers. No AgentWare compatibility work is required for this project goal.

### Documentation changes
- `sdk/PROTOCOL.md`: renamed the CBOR section to an RFC 8949 deterministic CBOR profile; clarified that RFC 8949 is the normative base, the profile is a restricted application subset, map-key order is length-first then bytewise, and NFC is an application restriction. Recorded the Rust NFC enforcement gap explicitly.
- `README.md`: stated that the agent transport is an independently specified local protocol based on RFC 8949, not a reconstruction of the 2008 AgentWare protocol.
- No game rules, engine behavior, schema IDs, message fields, framing, or wire encoding were changed.
- No Rust or Python source files were changed.

### Commits
- `sdk/PROTOCOL.md`: `c24e9cf468fb5e673123935a91e63173611264c9`.
- `README.md`: e65f177514f2ee2ed18f7966c36fde180d61914a.
- This handoff update is being committed after the two documentation updates.

### Verification and limits
- Re-fetched the protocol and README after their updates to verify the committed wording.
- Inspected Python CBOR encoder/decoder and Rust CBOR encoder/runner decoder source.
- No local build, cargo tests, Python tests, Clippy, or interoperability tests were run in this documentation-only update.
- Remaining next step: implement and test the Rust-side NFC policy (or explicitly remove that application restriction from the shared profile and align both SDKs); then add cross-language CBOR vectors covering preferred encodings, map ordering, duplicate keys, UTF-8/NFC, forbidden types, and frame boundaries. Separately continue TAC SCM-08 game-rule conformance work.


## 2026-12-06 continuation: Rust/Python NFC enforcement

### Purpose and decision boundary
- This was an implementation follow-up to the already documented local RFC 8949 deterministic CBOR profile.
- The profile's NFC text restriction was retained. No game rule, TAC SCM-08 interpretation, message schema, or wire format was changed.
- This repository has no decision-register convention/file; this work is a technical conformance fix, not a new game-design author decision.

### Changes
- Added exact dependency `unicode-normalization = 0.1.25` to `server/crates/engine-core/Cargo.toml`.
- Updated `server/Cargo.lock` with the locked `unicode-normalization 0.1.25`, `tinyvec 1.11.0`, and `tinyvec_macros 0.1.1` packages and checksums.
- `server/crates/engine-core/src/cbor.rs`:
  - Added public `is_nfc(&str)` using Unicode NFC iteration.
  - Encoder fails fast if a `Value::Text` or text map key is not NFC.
  - `decode_one` rejects non-NFC text values and map keys.
  - Added tests for NFC predicate, text-value and map-key encoding rejection, text-value and map-key decoding rejection, and precomposed UTF-8 vector `63 c3 a9`.
- `server/crates/game-runner/src/lib.rs`:
  - The inbound runner decoder now calls the shared `is_nfc` predicate and rejects non-NFC text, including map keys.
  - Extended the canonical decoder test with decomposed-text value and map-key cases.
- `sdk/tests/test_sdk.py`:
  - Added Python regression tests for rejecting non-NFC text on encode/decode and accepting the precomposed `é` vector.
- `sdk/PROTOCOL.md`: removed the earlier Rust NFC gap statement and documented matching serialization-boundary enforcement.
- Python and Rust share the same positive byte vector for precomposed `é`: CBOR text `63 c3 a9`.

### Relevant commits
- Dependency manifest: `2bc4e30aef14589daecade10b0d4840620142970`.
- Lockfile: `80da1093ee9f97ab8510c07657f3dc4940496e8f`.
- Engine CBOR codec: `c39a6b918081e37640fba341750e98fd539c1b63`.
- Runner inbound decoder: `11b0cb4d1645d7a24ccedf293f1f03e4cf8a3510`.
- Python SDK regression tests: `5b5e385ea8f4ebe8dd5122e9a081784f0d45eac9`.
- Protocol conformance text: `2c5869fcb0c3405206965f3b0fadb77eb086631e`.
- Shared positive-vector assertion: engine `f04e5530bf4f706ec33299555349423bb8d16ffb`; Python `a348ad7b4710913a62cd078c5ca19e0476f266e3`.
- Corrected test literals and added predicate/map-key coverage: final engine commit `7a42b0312d6e914c4d74a9ecfc3a828403ec833b`; final Python test commit `154c16ba5e4b202c6fd6a74676aadd78978d7707`.
- The current main HEAD at this handoff update is `7a42b0312d6e914c4d74a9ecfc3a828403ec833b`.

### Verification status
- Re-fetched the changed Rust source, Python tests, Cargo manifest/lockfile, and protocol text from GitHub and checked the resulting contents.
- Confirmed the Rust and Python regression cases use actual decomposed Unicode input and the same precomposed CBOR byte vector.
- The repository workflow `.github/workflows/rust.yml` runs Python SDK unittest discovery, frozen baseline generation, `cargo fmt --check`, `cargo test --workspace --locked`, and Clippy.
- GitHub Actions runs for intermediate server commits were cancelled by subsequent pushes. A workflow run was not returned for final engine commit `7a42b0312d6e914c4d74a9ecfc3a828403ec833b` at the time of this check. Therefore no CI pass is claimed.
- No local Rust build, Cargo test, Clippy, or Python unittest execution was performed in this session. These remain unverified until a non-cancelled CI run completes.
- No runtime interoperability test between an independently running Python SDK agent and Rust runner was performed.

### Remaining work
1. Obtain a non-cancelled CI result for the current main HEAD and resolve any build, lockfile, formatting, Python, or test failures.
2. If CI passes, add/retain a cross-language fixture test that sends the exact same set of valid and invalid CBOR byte vectors through both decoders, not just the shared NFC positive vector.
3. Keep the distinction between RFC 8949 requirements and this application's NFC restriction explicit. NFC is an application-profile restriction, not a general RFC 8949 requirement.
4. The Rust `Value::Encoded` variant still represents pre-encoded canonical subtrees by invariant; its construction sites should continue to be restricted to bytes produced by the canonical encoder or validated before use.


## 2026-12-08 追記: AGENTS.mdの重複整理と公開

### 目的と範囲

- 作業開始時のブランチ・コミット・対象ファイル確認と、作業中のブランチ先端確認を一か所にまとめ、重複していた確認手順を整理した。
- TAC SCM-08のゲーム規則・数値・数式、実装コード、設定は変更していない。仕様上の新たな作者決定も追加していない。
- READMEの既存のセッション引き継ぎリンクは変更していない。

### 変更と検証

- `AGENTS.md` を53行・9,201バイトから50行・8,653バイトに整理した。変更は作業前後の確認手順の統合、重複したGitHub `main` の確認項目の削除、関連する文の集約である。
- Yomiyasuの `run` と `verify` を実行し、最終稿のハッシュ一致を確認した。`run` は `meaning_risk=1` を報告した。対象は重複項目の整理に伴うインラインコード表記で、`main` が唯一の正本であることと最新状態の確認は本文に残している。検査結果は意味保持や内容の正しさの合格判定ではない。
- Markdownの差分とREADMEのリンク先を確認した。文書のみの変更のためコードテストは実行していない。

### GitHubの状態

- 作業開始時のGitHub `main`: `7f943dfccd5cead74f0610e5a377f1fecac2d2c1`。
- `AGENTS.md` の公開コミット: `66dab6197db0018fb336d9b0c3d9d2cc810b5bb0`。
- この引き継ぎ追記は、上記コミットの後続としてGitHub `main` に反映する。最終HEADのSHAは作業報告に記載する。


### Follow-up verification correction (after the initial NFC handoff entry)
- The first corrected-format CI attempt was run #195 and passed formatting but failed in the Python SDK tests: the expected CBOR text header for the UTF-8 string `é` was written as `0x63`, but the UTF-8 payload is 2 bytes and the correct definite text header is `0x62`. This was a test-vector expectation error, not a codec failure.
- Corrected the shared positive vector in both languages to `62 c3 a9`:
  - Python test commit: `15663d8fcc466f7e1c2883c3c5692aadd0f65ab2`.
  - Rust test commit: `a1dcb1aef9004c1cdfd036f754ce5cc36c6df44f`.
- The preceding formatting-only correction is `6414ea3e922c9135b6565a08208c510c08a3e906`.
- CI run #197 for Rust commit `a1dcb1aef9004c1cdfd036f754ce5cc36c6df44f`: formatting, Python SDK tests, and frozen baseline generation have passed. At the time of this handoff update, `cargo test --workspace --locked` is still in progress and Clippy has not started. Do not claim the complete workflow has passed.
- The current main HEAD at this update is `a1dcb1aef9004c1cdfd036f754ce5cc36c6df44f`.


### NFC predicate test failure and correction (2026-12-06)
- CI run #197 (`47652625360`) completed with failure on commit `a1dcb1aef9004c1cdfd036f754ce5cc36c6df44f`.
- Formatting, Python SDK tests (19 tests), and frozen baseline generation passed. `cargo test --workspace --locked` failed only in `cbor::tests::nfc_predicate_distinguishes_precomposed_and_decomposed_text`: 93 passed, 1 failed. Clippy was skipped because the workspace test step failed.
- Root cause was a test-literal typo, not the NFC predicate implementation: the assertion contained two literal backslash characters before `u{301}`. Rust therefore treated that sequence as escaped backslash plus ordinary text, not as U+0301 COMBINING ACUTE ACCENT. The test supplied NFC ASCII text to `is_nfc`.
- Corrected the assertion to use the actual Rust Unicode escape `"e\\u{301}"` in `server/crates/engine-core/src/cbor.rs`.
- Fix committed to `main`: `5ec802bf36418af18bd2f9fe24daeb5591244e09` (`test: fix decomposed Unicode NFC literal`).
- CI run #198 for that commit: `47654636300`, completed successfully; see the final verification entry below.
- The code fix changes only the regression test input; the NFC implementation, wire format, protocol schema, and game rules are unchanged.

- CI run #198 (`47654636300`) for code fix commit `5ec802bf36418af18bd2f9fe24daeb5591244e09` completed successfully on 2026-12-06.
- All workflow steps passed: formatting, Python SDK tests, frozen Python baseline generation, `cargo test --workspace --locked`, and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- This confirms the corrected NFC predicate regression test and the Rust workspace checks pass. Run URL: https://github.com/flashingwind/tacscm-rs/actions/runs/47654636300.
- The handoff-only documentation update does not change code and is not part of the tested code commit.
