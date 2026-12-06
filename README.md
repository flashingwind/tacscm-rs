# TAC SCM-08の再現

このリポジトリはCMU-ISR-08-117（2008年5月）に記載された、2008年版Trading Agent Competition - Supply Chain Management（TAC SCM）の2008年版の再現を目的として、同ゲームの既存実装`rekrevs/tacscm-challenge` v1.1 (2007年版ベース)をもとに変更を加えたものです。

現在書いている小説にTAC SCM-08を改変したゲームを登場させるにあたり、オリジナル版の仕様を調べ、確定することを目的としています。

そのため、旧チャレンジ由来のルール切替、サプライヤーの提示価格経路、重み付きサプライヤー割当、按分によるサプライヤー精算を削除し、財務・保管計算を2008年版原典に基づく形へ改修しました。各項目の適合状況は検証途中です。

このリポジトリは公式TAC SCMサーバー・クライアントではなく再実装の改造版です。

このエンジンは再構築中です。TAC SCM-08の規則の一部は実装済みですが、原典への完全な適合はまだ確認できていません。
2008年版MinneTACサーバーや、AgentWareワイヤープロトコルとの互換性を示すものではありません。

エージェント通信のCBOR表現は、現行標準RFC 8949（2020年）に基づく決定的エンコーディングの制限付きプロファイルです。これは2008年当時の通信方式の再現ではなく、本プロジェクト独自のローカル通信規格です。詳細と実装上の適合状況は [SDKプロトコル仕様](sdk/PROTOCOL.md) を参照してください。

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

実行時プロファイルは `tac-scm-08` に固定されています。エンジンはTAC SCM-08の再構成であり、原典への完全適合や公式サーバーとの同等性は確認されていません。

### サプライヤー市場

- 供給能力の予測・意思決定には、式(4)・(5)のexpected/willing capacityを使用します。式(6)・(7)の累積供給・既存コミットメント対応は実装し、式(7)の直接計算と累積予算表現の合成テストを追加しています。式(7)の在庫 `I` を翌日納期の既存コミットメント控除後の可用在庫と解釈する点は、原典が明示していない実装上の対応付けです。
- 価格計算は式(10)〜(14)を実行時経路へ接続済みです。価格適格数量 `q'_r` は、レピュテーション階層ごとに式(18)〜(21)の予約価格制約を満たすよう共同最適化します。
- winning-set選択は、各納期の累積低予約価格閾値除外を単独および異なる納期間のペアで探索します。固定選択集合の数量最適化には小規模整数全探索オラクルとの一致テストがあります。ただしwinning-set探索は有界な局所探索であり、3納期以上にまたがる組合せや予約価格無制約RFQの除外を探索しないため、大域最適性は未証明です。
- 生産能力割当（式(22)〜(24)）には、作者が許可した累積予算制約付き `fork-derived-fallback` を使用します。これは原典の競合集合・個別上限制約をそのまま実装したものではなく、曖昧さが残る容量割当段階に限ったプロジェクト独自の補完です。式(24)の参照ヘルパーはテスト用で、本番割当経路ではありません。
- 最早完了オファーは、OnDate部分数量を納期の累積予算に予約し、追加残量だけを後続日へ割り当てます。Completeオファーの提示数量は `q'_r` 全量で、対応するOnDateオファーと同じ単価です。
- サプライヤーのレピュテーションは、初期2,000単位・日次回復100単位と単一／複数供給元別の許容購入比率を使って正規化します。Section 4.5のオファー露出量には、予約価格調整後の `q'_r` を渡します。

### その他の確認済み事項

- 顧客RFQはゲーム0日目にも発行されます。
- 顧客RFQのペナルティ額は、現行runtimeでは quantity × reserve price × penalty percentage（百分率）で算出します。5〜15%という範囲はTAC SCM-08 Table 7にありますが、数量を乗じる式そのものは2008年原典に明記されていません。数量乗算はSICS TAC SCM Server 0.8.18（2006年版）の DefaultCustomer.java で確認した式を引き継いだ実装上の対応であり、2008年公式実装との一致は未確認です。
- 顧客市場の終局境界として、runtimeは納期がゲーム最終日（day 219）を超えるRFQを発行せず、day 219に提出された応札も翌日に落札処理できないため受け付けません。2008年原典は日次発行と220日間のゲームを定めていますが、このRFQ抑止境界の詳細は明記していません。
- 顧客への出荷指示は、runtimeでは注文数量と一致する全量を1行で指定し、在庫不足時は行全体を拒否します。原典Section 3.2は出荷数量と在庫切れまでの順次処理を定めますが、注文単位の部分出荷可否は明示していません。Section 5.2の全量応札条件だけでは出荷粒度まで確定できないため、全量出荷はruntimeの厳格な実装契約として扱います。
- 遅延ペナルティはruntimeでは納期日の翌日から日次で計上し、5回目の計上時に注文を取り消します。原典は日次計上・最大5日・5日後の取消しを定めていますが、最初の計上日を日付比較演算子まで含めて明示していないため、境界日の扱いは実装上の解釈です。
- 銀行利息は原典の式(1)・(2)に従い、日次開始時の残高に年率/220を適用してから当日の入出金を反映します。runtimeは更新後残高を整数クレジットへ丸めますが、丸め規則は原典にありません。
- ローン金利は6〜12%、預金金利はその半分です。runtimeは整数百分率を離散抽選し、端点の出現確率を内側の値の半分にしています。原典は範囲を示しますが、この離散抽選方式は指定していません。
- 保管費はruntimeで日次率 \(r=(1+S)^{1/220}-1\) に換算します。原典は年率と220日間の適用を示すだけで、日次換算式を指定していません。保管価値は部品在庫の基準価格と、完成品のBOM部品基準価格合計で算出します。
- 保管費の評価は各日の開始時に行い、前日の在庫締め後に残った在庫を対象とします。当日中に納入・生産された在庫は翌日の評価対象となり、最終日の在庫締め後には次の評価処理がありません。原典は毎日の終了時点の在庫を対象としますが、日次処理境界と最終日の評価方法は明示していません。
- 製品16種のBOM・必要サイクル・市場区分、部品10種の構成と基準価格、およびメーカー工場の2,000サイクル／日容量はTable 5〜7と一致します。部品納入・当日生産品を在庫締めで反映し、翌日から使用可能にする順序も原典の記述に対応します。
- runtimeの生産・出荷スケジュールはpriority、line_idの昇順で処理し、各行を全量実行または全量拒否します。これはローカルプロトコルの実行契約であり、原典は行単位のatomicityやpriority／line_idの並べ替えを明示していません。詳細はsdk/PROTOCOL.mdに記録しています。
- 乱数はrunnerから別途渡されるroot seed（32 bytes）・profile ID・名前付きstreamから決定論的に生成します。stream keyはHMAC-SHA256、出力はChaCha20です。一様整数抽選はrejection sampling、Poisson抽選はQ448固定小数点の逆CDFを使います。planned runnerではROOT_SEED_HEXとagentへ渡すblock-indexは別引数です。原典はPRNG・seed方式を指定していないため、これはローカル実装であり公式サーバーとの乱数列一致は主張しません。
- 動的な乱数イベントはstream名・ordinal・raw u64・結果を記録し、状態スナップショットには未終了stream位置と終了済みstreamのSHA-256 commitment/countを保持します。初期パラメーターと初期supplier capacityの抽選は個別random-drawイベントにはせず、plan値・初期状態・stream commitmentで追跡します。
- 最終スコアは終局精算後の銀行残高のみです。GameFinishedは各agent_idとcash_microcreditsを返し、agent_id順に並べます。runnerは勝者や同点順位を決めず、原典にも同点時の規則はありません。
- サプライヤーRFQはサプライヤー・部品の組合せごとに1日最大5件で、数量0の価格照会もこの上限に含みます。
- 最終日の未出荷注文は、納期の早い注文を優先し、同一納期では受注順に部分出荷します。未出荷残量に対する前払金返金の有無は原典に明記されておらず、現行の返金なし処理はローカル実装上の仮定です。
- runnerのセマンティックID・ブートストラップIDは08専用です。CBOR/stdioおよび任意のTCPトランスポートはローカル開発アダプターであり、元のJava AgentWare通信インターフェースとの互換性を示しません。

実装と原典の対応、未解決の数式解釈、テスト範囲は[サプライヤー市場の数式監査](reproduction/SUPPLIER-MARKET-08-FORMULAS.md)と[実装計画](reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md)を参照してください。過去の状態・CI checkpointは[セッション引き継ぎ](SESSION-HANDOFF-2026-12-04.md)に時系列で記録しています。

## 原典の矛盾に対するRust版補完方針

2008年原典に明確な規定がある場合は原典を優先します。原典内部の矛盾が残る場合は、現在のRust版の実装・設計文書・回帰テストに一貫した補完があるか確認します。それがない場合、作者が明示的に認めた範囲に限り、フォーク元から必要最小限を `fork-derived-fallback` として取り込みます。いずれも公式の2008年ルールとは区別し、無関係な2026年仕様は取り込みません。詳細と個別判定は[サプライヤー市場の数式監査](reproduction/SUPPLIER-MARKET-08-FORMULAS.md)を参照してください。

## ライセンス

MIT。上流のライセンス表示と著作権表示を保持してください。

## 最新のコード検証

- コードHEAD: `2c3d3db6d06599805872e3e6ec861f67bd047b22`。
- GitHub Actions CI #174（run `47512955536`）は成功し、format、Python SDKテスト、frozen-baseline生成、Rust workspace tests、Clippyがすべて通過しました。
- このCIは当該コードとテストスイートの検証結果です。TAC SCM-08原典への完全適合、未検証のwinning-set大域最適性、元のAgentWareプロトコル互換性を証明するものではありません。
