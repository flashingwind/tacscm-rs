# TAC SCM-08の再現

このリポジトリはCMU-ISR-08-117（2008年5月）に記載された、2008年版Trading Agent Competition - Supply Chain Management（TAC SCM）の2008年版の再現を目的として、同ゲームの既存実装`rekrevs/tacscm-challenge` v1.1 (2007年版ベース)をもとに変更を加えたものです。

現在書いている小説にTAC SCM-08を改変したゲームを登場させるにあたり、オリジナル版の仕様を調べ、確定することを目的としています。

そのため、旧チャレンジ由来のルール切替、サプライヤーの提示価格経路、重み付きサプライヤー割当、按分によるサプライヤー精算を削除し、財務・保管計算を2008年版原典に基づく形へ改修しました。各項目の適合状況は検証途中です。

このリポジトリは公式TAC SCMサーバー・クライアントではなく再実装の改造版です。

このエンジンは再構築中です。TAC SCM-08の規則の一部は実装済みですが、原典への完全な適合はまだ確認できていません。
2008年版MinneTACサーバーや、AgentWareワイヤープロトコルとの互換性を示すものではありません。

## セッション引き継ぎ(私のAI AGENT向け)

- [AGENTS.md](AGENTS.md)
- [2026-12-04](SESSION-HANDOFF-2026-12-04.md)
- [TAC SCM-08 文書の原典整合性レビュー（2026-12-04）](reproduction/DOCUMENTATION-ALIGNMENT-REVIEW-2026-12-04.md)

## リポジトリと出典

### 仕様書

- John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne, and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, Technical Report **CMU-ISR-08-117**, May 2008. The Markdown transcription is maintained in the private [`flashingwind/surimi-scm`](https://github.com/flashingwind/surimi-scm) repository at [`original-specifications/tac-scm-08-source-transcription.md`](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md). It is not included as a submodule in this repository; access the private source repository directly.
- [CMU-ISR-08-117 — 公開版・本文](http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf)

### 元にしたソースコード

- [rekrevs/tacscm-challenge — 元リポジトリ](https://github.com/rekrevs/tacscm-challenge)
- [使用したv1.1のソースコード — commit 3362f983](https://github.com/rekrevs/tacscm-challenge/commit/3362f983429fbe579be5a5a2b88a7bca9cc8a289)
- 元リポジトリには2007年版仕様を改変した仕様と書いてある。

### この再実装

- [flashingwind/tacscm-rs — GitHub](https://github.com/flashingwind/tacscm-rs)

## ビルドとテスト

Rust 1.96以降が必要です。

```sh
git clone https://github.com/flashingwind/tacscm-rs.git
cd tacscm-rs/server
cargo build --release --locked
python3 scripts/build-test-baselines
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

GitHub Actionsは `server/` 以下の変更に対して、フォーマット、ワークスペーステスト、Clippyを実行します。

標準パラメーターと根拠の状況は [`rules/PROFILE.md`](rules/PROFILE.md) にあります。ルールの出典と転記方針は [`rules/RULES.md`](rules/RULES.md) にあります。

## 実装状況

実行時プロファイルはTAC SCM-08に固定されています。エンジンには2008年の仕様との一致をまだ確認できていない独自の再構成が残っています。サプライヤー市場の実装は進行中です。

- TAC SCM-08における顧客RFQの発行日入札（0日目を含む）。
- 顧客需要トレンドの再帰処理には、ソース由来の回帰テストがあります。数量スケーリングされた遅延ペナルティ計算はSICS 0.8.18のソース挙動と一致しますが、2008年版MinneTAC固有の確認は未了です。ブートストラップ時のトレンド最大値は1/0.95と一致します。
- TAC SCM-08では、エージェント・サプライヤー・部品の組み合わせごとに、サプライヤーRFQは1日5件までです。数量0の問い合わせも数えます。
- `expected/willing capacity` と正規化レピュテーションに加え、式(10)〜(14)の価格計算、式(18)〜(21)の階層別累積数量上限制約と、同一納期内で低予約価格RFQを除外するgreedy探索を接続しました。これは局所探索で、複数納期にまたがるwinning-set選択の大域最適性は未証明です。式(6)・(7)全体の照合と、同日複数RFQの競合集合・按分処理も未完了です。
- サプライヤーの累積供給量は、納期日オフセット2日目に最初の将来生産日（式(4)・(5)のリードタイム1）を対応させるよう修正しました。対応関係の回帰テストを追加しましたが、式(6)・(7)全体の適合は未検証です。
- 最終日の未出荷注文への部分出荷は、納期の早い注文を優先し、同一納期では受注順に処理します。未出荷分に対する前払金の返金有無は2008年原典に明記されていないため、現行の返金なし処理はローカル実装上の仮定として扱います。
- サプライヤーのレピュテーション状態はそのサプライヤーに対する1つのサプライヤー・エージェント口座に統合され、すべての部品ラインで共有されます。この共有口座の回帰テストはCI #89で成功しました。
- サプライヤー価格は式(10)〜(14)に基づいて計算し、式(18)〜(21)の階層別数量最適化で予約価格を適用します。合成テストを追加し、コードHEAD `6760124f567085d724f757dac9129f83f20f5be6` はCI #143でフォーマット、Python SDKテスト、ベースライン生成、ワークスペーステスト、Clippyがすべて成功しました。これはコードのCI検証であり、2008年原典への完全適合を示すものではありません。式(23)の左辺 `q'_r` はSection 4.7.1の定義と4.7.2の部分オファー説明の間で意味が確定しないため、実装には接続していません。
- 旧チャレンジ由来のサプライヤー提示価格処理と重み付き割当コードを削除しました。
- 式(24)の競合集合割当ヘルパーは、表4の数値を正解値にせず、式に基づく合成データでテストしています。ただし競合集合の検出・個別容量上限・按分処理は同日市場の割当処理に未統合です。数量段階とレピュテーションの反映はRFQオファーに接続済みです。
- 最早完了オファーは日次容量とレピュテーション階層を共有するスケジューラーを使い、対応する同日オファー価格を保持します。CI #101（コードコミット `424ce7e`）でフォーマット、ベースライン生成、全ワークスペーステスト、Clippyが成功しました。価格一致の回帰アサーションを追加した `86476f7` はCI #102で全工程が成功しました。
- 予約価格の階層最適化は実装しましたが、Eq. (23)の記号解釈、競合集合の検出・反復、同日部分割当、Complete候補の厳密な構成は未実装・未検証です。本文・数式と表の数値が矛盾する場合は本文・数式を優先し、矛盾する表の値は回帰テストの正解値に使いません。
- runnerのセマンティックIDとブートストラップIDは08専用です。CBOR/stdioと任意のTCPトランスポートはローカルアダプターであり、元のJava AgentWare通信インターフェースではありません。

[エンジンリセット記録](reproduction/ENGINE-RESET-TAC-SCM-08.md)、[互換性監査](reproduction/TAC-SCM-08-GAP-AUDIT.md)、[サプライヤー市場の実装計画](reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md)も参照してください。

## 原典の矛盾に対するRust版補完方針

2008年原典に明確な規定がある場合は原典を優先します。原典内部の矛盾が残る場合は、過年度の仕様書ではなく、現在のRust版の実装・設計文書・回帰テストを照合します。これらが一貫して定義する動作は、公式の2008年ルールとは区別したプロジェクト独自の `rust-supplement` として採用できます。近似実装、未接続ヘルパー、資料間で不一致のある動作は補完規則にせず、未解決として残します。詳細と個別判定は[サプライヤー市場の数式監査](reproduction/SUPPLIER-MARKET-08-FORMULAS.md)を参照してください。

## ライセンス

MIT。上流のライセンス表示と著作権表示を保持してください。

## 以前のCI検証（#89）

GitHub Actionsの[#89](https://github.com/flashingwind/tacscm-rs/actions/runs/47247633783)は2026年12月4日にコミット `186d9105b477ba035906d4f5cc60eebf7f9cd602` で成功しました。

- `cargo fmt --all -- --check`: 成功。
- `python3 scripts/build-test-baselines`: 成功。
- `cargo test --workspace --locked`: 成功（Rustのユニットテスト・統合テスト100件。6エージェント・220日間のライフサイクルテストとrunnerのschema-v3回帰テストを含む）。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: 成功。

## サプライヤー市場の追加検証状況

サプライヤー市場の共有Completeスケジューラーまでを含むコードコミット `424ce7ee130db4167d7b9870a2d66fb01b400f5c` は、CI #101で全工程が成功しました。価格一致アサーションを追加したコードHEAD `86476f73f04c6232fe9aceb02d4835239213337a` はCI #102で全工程が成功しました。

- CI #101: [実行結果](https://github.com/flashingwind/tacscm-rs/actions/runs/47268207744)。format、Pythonベースライン生成、workspace tests、Clippyがすべて成功。
- CI #102: [実行結果](https://github.com/flashingwind/tacscm-rs/actions/runs/47278036085)。CompleteとOnDateの単価一致アサーションを含むコードで、format、ベースライン生成、workspace tests、Clippyがすべて成功。
- 数量段階モデルとSection 4.5の `reputation-exposure` ヘルパーは `clear_supplier_rfqs` に接続済みです。
- `complete alternatives` は、残余容量を共有するスケジューラー、レピュテーション階層、対応する同日価格を使います。ただし候補は厳密な競合集合ではなく容量不足で部分提示になったRFQ全体であり、残余容量からは同日割当をすべて差し引いています。この予約方法が原典の「非競合部分提示のみ予約」と一致するかは未解決です。
- 実行時処理には従来の価格近似が残り、価格適格RFQでは `q'_r=q_r` と仮定し、同日割当は逐次処理です。競合集合の厳密な割当は未統合です。
