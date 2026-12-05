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
- `expected/willing capacity` と正規化レピュテーションに加え、式(10)〜(14)の価格計算、式(18)〜(21)の階層別累積数量上限制約と、同一納期内で低予約価格RFQを除外するgreedy探索を接続しました。これは局所探索で、複数納期にまたがるwinning-set選択の大域最適性は未証明です。
- サプライヤーの累積供給量は、納期日オフセット2日目に最初の将来生産日（式(4)・(5)のリードタイム1）を対応させています。式(7)の直接計算と本番の累積予算表現を照合する合成テスト、およびd+1/d+2の既存コミットメントを確認するゲームレベルの回帰テストを追加しました。原典は式(7)の在庫 I がd+1コミットメント控除後かを明示していないため、在庫予約は実装上の対応付けです。
- 最終日の未出荷注文への部分出荷は、納期の早い注文を優先し、同一納期では受注順に処理します。未出荷分に対する前払金の返金有無は2008年原典に明記されていないため、現行の返金なし処理はローカル実装上の仮定として扱います。
- サプライヤーのレピュテーション状態はそのサプライヤーに対する1つのサプライヤー・エージェント口座に統合され、すべての部品ラインで共有されます。この共有口座の回帰テストはCI #89で成功しました。
- サプライヤー価格は式(10)〜(14)に基づいて計算し、式(18)〜(21)の階層別数量最適化で予約価格を適用します。合成テストを追加し、コードHEAD `6760124f567085d724f757dac9129f83f20f5be6` はCI #143でフォーマット、Python SDKテスト、ベースライン生成、ワークスペーステスト、Clippyがすべて成功しました。これはコードのCI検証であり、2008年原典への完全適合を示すものではありません。式(23)の左辺 `q'_r` はSection 4.7.1の定義と4.7.2の部分オファー説明の間で意味が確定しないため、実装には接続していません。
- 旧チャレンジ由来の提示価格処理と旧割当経路は削除しました。原典の容量・競合集合制約に内部矛盾が残る部分に限り、作者判断に基づき、フォークv1.1の累積予算制約付き重み付きプログレッシブ・フィリングを `fork-derived-fallback` として本番割当に接続しました。これは公式の2008年ルールではありません。
- 式(24)の競合集合割当ヘルパーは、表示式の参照実装として合成データでテストしていますが、本番経路では使用しません。本番では `supplier_market_08::allocate_cumulative_budget_fork_fallback` が、予約価格調整後の q'_r、2008年のレピュテーション、納期、既存の2008年累積供給・コミットメント予算を使い、全納期の累積制約を満たすよう割り当てます。複数エージェント・複数RFQ、後続納期の容量ボトルネック、評判重み、同点・入力順序独立性をテストしています。詳細は数式監査を参照してください。
- 最早完了オファーは日次容量と2008年のレピュテーション階層を共有するスケジューラーを使い、OnDate部分数量を容量予約に残したうえで、追加の完成残量だけを日程化します。Completeオファー自体はq'_r全量で、対応するOnDate価格を保持します。CI #101（コードコミット `424ce7e`）でフォーマット、ベースライン生成、全ワークスペーステスト、Clippyが成功しました。価格一致の回帰アサーションを追加した `86476f7` はCI #102で全工程が成功しました。
- 予約価格の階層最適化と、累積予算制約付きの `fork-derived-fallback` 割当は実装済みです。Eq. (23)の個別上限と競合集合形成を原典の表と式から一意に再現できないため、fallbackでは全納期の累積予算制約へ置き換えています。これは2008年公式規則への適合を意味しません。Complete候補は容量不足で部分割当となったRFQとし、部分数量を二重予約しないよう追加残量だけを日程化します。本文・数式と表の数値が矛盾する場合は本文・数式を優先し、矛盾する表の値は回帰テストの正解値に使いません。
- runnerのセマンティックIDとブートストラップIDは08専用です。CBOR/stdioと任意のTCPトランスポートはローカルアダプターであり、元のJava AgentWare通信インターフェースではありません。

[エンジンリセット記録](reproduction/ENGINE-RESET-TAC-SCM-08.md)、[互換性監査](reproduction/TAC-SCM-08-GAP-AUDIT.md)、[サプライヤー市場の実装計画](reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md)も参照してください。

## 原典の矛盾に対するRust版補完方針

2008年原典に明確な規定がある場合は原典を優先します。原典内部の矛盾が残る場合は、まず現在のRust版の実装・設計文書・回帰テストに一貫した補完があるか確認します。それがない場合、作者が明示的に認めた範囲に限り、フォーク元から必要最小限を `fork-derived-fallback` として取り込みます。いずれも公式の2008年ルールとは区別し、無関係な2026年仕様は取り込みません。詳細と個別判定は[サプライヤー市場の数式監査](reproduction/SUPPLIER-MARKET-08-FORMULAS.md)を参照してください。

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
- `complete alternatives` は、容量不足で部分提示となったRFQを候補とし、OnDate部分数量を予約したうえで追加の完成残量だけを日程化します。Complete offer自体はq'_r全量です。2008年のレピュテーション優先・同一階層の均等配分を維持します。
- 価格適格RFQで `q'_r=q_r` とする従来の価格近似は残っています。部分割当は累積予算制約付きの `fork-derived-fallback` に置き換え、全納期の容量制約を満たします。これは2008年原典の公式規則ではなく、矛盾箇所だけに適用する作者承認済みの補完です。


### 2026-12-05 partial allocation fallback status

The production allocation path now uses the owner-authorized fork-derived cumulative-budget fallback. The exact mapping and exclusions are documented in `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`. The Equation (24) helper remains a reference test, not the production allocator. Complete alternatives reserve the OnDate partial and schedule only the remaining quantity; the offered Complete quantity remains q'_r.


## 2026-12-05 累積予算割当の追加実装

- 本番割当を、逐次的なagent/action順ではなく、作者が許可した `fork-derived-fallback` に置き換えました。予約価格調整後のq'_r、2008年のレピュテーション・納期、既存の2008年累積供給／コミットメント予算を入力し、全後続納期の累積制約を守る重み付きプログレッシブ・フィリングを行います。これは公式の2008年ルールではありません。
- Complete alternativeはOnDate部分数量を予約し、追加の完成残量だけを日程化します。提示するComplete数量はq'_r全量です。2008年のレピュテーション優先・同一階層均等配分は維持します。
- 回帰テストは、後続納期の容量制約、レピュテーション重み、同点・入力順序独立性、6エージェント×各2 RFQの本番経路、Complete残量予約を対象に追加しました。
- コードHEAD `4c41f6ffb352946d6c38a511a56f4f81e0e0a810` のCI #153（[実行結果](https://github.com/flashingwind/tacscm-rs/actions/runs/47462737607)）は、フォーマット、Python SDKテスト、ベースライン生成が成功し、ワークスペーステストを実行中でした。成功はまだ確認できていません。CI #150はコンパイルエラー、CI #152はrustfmt差分で失敗し、いずれもログに基づいて修正しています。


- 割当fallbackは、単位ごとの全要求走査を避けるため、厳密な有理数優先度を持つpriority queueと一括割当を使います。同一納期・同一重みの同点グループは、次の外部候補より優先度が高い間だけ全員分をまとめて割り当て、境界の同点はpriority queueに戻して処理します。単位刻み参照実装との一致テストと境界テストを追加しました。最新コードHEAD `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0` のCI #157は、format、Python SDK、ベースライン生成が成功し、workspace testsを実行中です。


### 最新の検証状態

最新コードHEAD `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737` のCI #169（[実行結果](https://github.com/flashingwind/tacscm-rs/actions/runs/47493734110)）は成功しました。format、Python SDKテスト、ベースライン生成、workspace tests、Clippyのすべてが通過しています。これはコードとテストのCI検証であり、2008年原典への完全適合を示すものではありません。


- Equation (7)の直接計算と本番の累積予算表現が一致する合成テストを追加しました。翌日分の既存注文を在庫から予約する解釈を含み、d+1/d+2の既存コミットメントがd+2納期の新規RFQに影響するゲームレベルのテストも追加しています。原典はこの在庫予約の表現を明示していないため、実装上の対応付けとして記録しています。


### 最新の容量計算テスト状態

CI #169（[実行結果](https://github.com/flashingwind/tacscm-rs/actions/runs/47493734110)）では、式(7)のテスト期待値をdue-offset horizonに合わせて修正したコードHEAD `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737` を検証し、format、Python SDKテスト、ベースライン生成、workspace tests、Clippyのすべてが成功しました。


- 式(7)の合成テストの対象範囲をdue offset d+2〜d+4に修正しました。期待値は `[90, 90, 120]` で、offset 5の値を含めないテスト範囲です。
