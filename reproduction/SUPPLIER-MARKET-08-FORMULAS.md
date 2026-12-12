# TAC SCM-08 supplier market: formula transcription and code-level comparison

- Target: CMU-ISR-08-117, May 2008, Sections 4.2–4.8
- Full Markdown transcription: [TAC SCM-08 source transcription](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md) (private repository; access is controlled there)
- Public specification: http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf
- Current code: `server/crates/engine-core/src/game.rs`, `arithmetic.rs`, `historical.rs`, `supplier_market_08.rs`
- Status: former challenge posted-price and sequential allocator paths have been removed. The fixed TAC SCM-08 runtime calculates Equation (10) prices from Equations (11)–(14), runs the tier-wise reserve-price quantity optimizer from Equations (18)–(21), and uses the owner-authorized cumulative-budget `fork-derived-fallback` for production allocation in the irreducibly ambiguous Equations (22)–(24) stage. Complete alternatives use the jointly-feasible remainder reservation clarification. These project-level choices are not official 2008 rules.

## 1. Corrections to the initial gap audit

The initial audit overstated the difference in capacity planning. The current `clear_supplier_rfqs` already computes a 99/1 expected-capacity recurrence, a 20-day short-term horizon, and a linearly declining long-term willingness factor. These correspond closely to equations (4) and (5) and the standard parameters in the 2008 specification.

The main known differences are more specific:

- **Pricing:** the former runtime `historical_supplier_price` approximation has been removed from `clear_supplier_rfqs`. Runtime now builds per-lead-time existing commitments, solves reserve-adjusted quantities by reputation tier, and calculates prices using the checked Equation (10) helper with the Equation (11)–(14) availability calculation. The optimizer is covered by synthetic tests; the inconsistent published tables are not treated as golden outputs.
- **RFQ selection and allocation:** reserve-price-adjusted quantities are optimized jointly within reputation tiers under the Equation (20) constraints. On-date allocation now uses the explicitly labeled cumulative-budget `fork-derived-fallback`, not sequential action order; see the implementation checkpoint at the end of this audit.
- **Capacity planning:** expected/willing capacity remains integrated. The due-day offset mapping was corrected so a due date at offset 2 uses lead-time index 1 (the first future production day), with a dedicated regression test. The full cumulative free/available-capacity calculation in Equations (6)–(7) still needs worked-example verification.
- **Actual capacity:** `arithmetic::supplier_capacity` implements Equation (3) with nominal capacity 550. A raw uniform u64 is mapped linearly to the stated `random(-0.05,+0.05)` interval, and the final rational capacity is truncated toward zero before applying the lower bound of 1. The source does not specify the random distribution or integer rounding. Initial capacity is described only as typically `C^nom ±35%`; runtime uses an inclusive uniform integer draw from 357 through 743. These uniform-sampling, integer-range, and truncation choices are local deterministic assumptions, not source-proven details.
- **Reputation:** the runtime uses `supplier_market_08::reputation_ppm`, including the initial 2,000-unit endowment, daily 100-unit recovery, and separate single-/multi-source acceptable ratios. The Section 4.5 exposure calculation now receives the actual reserve-price-adjusted `q'_r` from the tier optimizer through `SupplierRfqQuantityStages`. Zero-quantity probes contribute zero reputation exposure.
- **Terminal settlement:** final-day partial shipments now prioritize earlier due dates, then acceptance ordinal for equal due dates. The 2008 report requires earlier-due orders to be shipped first and allows partial shipments on the final day. It does not explicitly state whether the down payment for an unshipped remainder is refunded; the current no-refund behavior is a local assumption supported only by the separate SICS 0.8.18 cross-check, not a proven 2008 rule.

This correction supersedes broader wording in the initial audit wherever it implied that all future-capacity planning was absent or wholly different. The 2026 supplier pricing and weighted-allocation code paths have since been removed; see [ENGINE-RESET-TAC-SCM-08.md](ENGINE-RESET-TAC-SCM-08.md).

## 2. Equations transcribed from the 2008 specification

Notation below follows the 2008 document. (d) is the current day; (i) is a lead-time index; (E=220); (C^{nom}) is nominal line capacity; (C_d^{ac}) is actual capacity; (I) is current supplier inventory; (C^{cm}) is existing committed capacity; (C^{rfq}) is RFQ quantity considered for the current reputation tier; and (C^{fr}) is free capacity.

### Bank balance — equations (1) and (2)

When the agent's balance is negative, the daily balance is updated as:

[
b_{d+1}=\left(1+\frac{\alpha}{E}\right)b_d+credits_d-debits_d
]

When the agent's balance is positive, the daily balance is updated as:

[
b_{d+1}=\left(1+\frac{\alpha'}{E}\right)b_d+credits_d-debits_d
]

The source defines (b_d) as the balance for day (d), (α) as the annual loan interest rate, (α') as the annual savings interest rate, and (E) as the game length in simulated days. Typical values are (α=10\%) and (α'=5\%).

### Actual capacity — equation (3)

[
C_d^{ac} = \max\left(1, C_{d-1}^{ac}
+ U(-0.05,0.05) C^{nom}
+ 0.01(C^{nom}-C_{d-1}^{ac})\right)
]

Standard profile: (C^{nom}=550), start capacity typically (C^{nom}\pm35\%). Existing orders have priority if actual capacity is insufficient; missed orders queue with most-overdue priority. Complete orders ship on/after due date; only final-day shipments may be partial.

### Expected capacity — equation (4)

[
C_{d,i}^{ex} =
\begin{cases}
C_d^{ac} & i=0\\
0.99 C_{d,i-1}^{ex}+0.01 C^{nom} & i>0
\end{cases}
]

### Willing capacity — equation (5)

[
C_{d,i}^{w} =
\begin{cases}
C_{d,i}^{ex} & i\le T_{short}\\
(1-z\max(0,i-T_{short}))C_{d,i}^{ex} & i>T_{short}
\end{cases}
]

Standard values: (T_{short}=20), (z=0.005).

### Free capacity — equation (6)

[
C_{d,i}^{fr}=C_{d,i}^{w}-C_{d,i}^{cm}
]

A commitment due for shipment on day (d+i+1) consumes production capacity no later than day (d+i).

### Available capacity — equation (7)

[
C_{d,i}^{avl}=I+\sum_{j=1}^{i}C_{d,j}^{fr}
+\min_{k\in\{d+i+1,\ldots,E\}}
\left(0,\sum_{j=i+1}^{k-d}C_{d,j}^{fr}\right)
]

The last term reserves capacity needed for later commitments. The inventory (I) is measured after that day's supplier shipments.

### Reputation — equations (8) and (9)

[
\zeta_a=\frac{quantityPurchased_a}{quantityOffered_a}
\qquad
rep_a=\frac{\min(apr,\zeta_a)}{apr}
]

The initial nominal endowment is 2,000 offered and 2,000 purchased; each day adds 100 to both. Standard acceptable ratios: (apr_1=0.75) for single-source CPU suppliers and (apr_2=0.45) for multi-source components.

For each RFQ, offered quantity for reputation purposes is the greatest of: partial-offer quantity; actual quantity ordered when accepting earliest-complete; or 20% of the possibly reserve-price-reduced quantity. The exact interaction when both alternatives are generated must be tested.

### Supplier price — equations (10)–(14)

[
P_{d,i}=P_c^{base}\left(1-\delta
\frac{C_{d,i}^{avl\prime}}{i C_d^{ac}}\right)
]

[
C_{d,i}^{avl\prime}=C_{d,i}^{prior}+C_{d,i}^{post}
]

[
C_{d,i}^{prior}
=i C_d^{ac}
-\sum_{j=1}^{i}C_{d,j}^{rfq}
+\min\left(0,I-\sum_{j=1}^{i}C_{d,j}^{cm}\right)
]

[
C_{d,i}^{post}
=\min_{k\in\{d+i+1,\ldots,E\}}
\left(
0,
(k-d-i)C_d^{ac}
-\sum_{j=i+1}^{k-d}C_{d,j}^{rfq}
+\min\left(0,I_{d,i}^{post}-\sum_{j=i+1}^{k-d}C_{d,j}^{cm}\right)
\right)
]

[
I_{d,i}^{post}=\max\left(0,I-\sum_{j=1}^{i}C_{d,j}^{cm}\right)
]

Equations (12)–(14) were visually checked against page 10 of the PDF. In (12) and (13), RFQ quantities are subtracted directly and the inventory shortfall is added once through the `min(0, ...)` term; it is not multiplied by each commitment quantity. The summation bounds are `1..i` in (12), `i+1..k-d` in (13), and `1..i` in (14). Pricing demand includes RFQs from agents whose reputation is at least the tier currently being priced, plus unsatisfied existing commitments. Pricing uses projected actual capacity, not expected capacity. Standard (delta=0.5).

### Offer processing — equations (15)–(24)

The supplier's first-stage objective is to maximize expected revenue:

\[
\max\sum_{r\in R_c}q'_rP_{d,i_r}
\tag{15}
\]

Here \(q'_r\leq q_r\) is the offered quantity for RFQ \(r\), and \(i_r\) is its production lead-time index. The overall problem is constrained by cumulative expected capacity:

\[
\forall k\in\{d+1,\ldots,E\},\quad
\sum_{j=1}^{k-d}\left(C_{d,j}^{ex}-C_{d,j}^{cm}\right)\geq0
\tag{16}
\]

Because price is a monotonically increasing function of committed capacity on a given day, the specification uses maximizing total offered quantity as a practical approximation:

\[
\max\sum_{r\in R_c}q'_r
\tag{17}
\]

For each equal-reputation tier \(R_{rep}\), the supplier jointly maximizes:

\[
\max\sum_{r\in R_{rep}}q'_r
\tag{18}
\]

subject to the request-quantity bound

\[
\forall r\in R_{rep},\quad q'_r\leq q_r
\tag{19}
\]

and the reserve-price constraint

\[
\forall r\in R_{rep},\quad
\rho_r\geq
P_c^{base}\left(1-\delta\frac{C_{d,i_r}^{avl\prime}}{i_rC_d^{ac}}\right)
\tag{20}
\]

For a reputation threshold \(rep\), the RFQ quantity used in the price projection is the sum of adjusted quantities due on that day from agents whose reputation is at least the threshold:

\[
C_{d,j}^{rfq}
=\sum_{r\in R^*_{rep,d+j}}q'_r
\tag{21}
\]

**Stage-order distinction:** although Equation (16) states the cumulative capacity constraint for the overall offer problem, Section 4.7.1 explicitly disregards capacity constraints while selecting winning RFQs and setting prices. That stage enforces the reserve-price constraint; capacity is applied in the subsequent partial-offer and earliest-complete stages (Sections 4.7.2–4.7.3).

**Equation (22), visually checked against PDF page 13:**

\[
\forall g\in\{d+1,\ldots,E\},\quad C_g^{avl}\geq0
\tag{22}
\]

**Equation (23), visually checked against PDF page 14:**

\[
\forall r\in R_{rep},\quad q'_r\leq\sum_{j=1}^{i_r}C^{fr}_{d,j}
\tag{23}
\]

The superscript is \(fr\) (free capacity), not \(ac\) (actual capacity). The printed left-hand side is \(q'_r\), which Section 4.7.1 has already defined as the reserve-price-adjusted quantity. However, the surrounding Section 4.7.2 prose says it is generating partial-offer quantities \(q_r^{partial}\), and Equation (24) uses \(q'_r\) as the pre-conflict quantity. The source does not explain whether Equation (23) intentionally re-bounds \(q'_r\) or contains a notation error for \(q_r^{partial}\). This source ambiguity remains unresolved; TACSCM-RS resolves production allocation with the cumulative-budget runtime rule documented below and in `rules/RULES.md`.

**Equation (24), visually checked against PDF page 14:**

\[
\forall r\in R_{conflict},\quad
q_r^{partial}=q'_r-C^{conflict}
\frac{q'_r(1/\mathrm{reputation}_r^m)}
{\sum_{r'\in R_{conflict}}q'_{r'}(1/\mathrm{reputation}_{r'}^m)}
\tag{24}
\]

The request quantity \(q'_r\) is part of the weight; the exponent is applied to reputation in the denominator. Standard \(m=3.0\). The source text reports partial quantities 100, 958, 1,660 and 876 for RFQs 8, 3, 6 and 1 respectively. Those printed values are retained here as source transcription only; they are not used as regression expectations because the worked-example tables conflict with the displayed equations.

The objective is to maximize (sum_r q'_r P_{d,i_r}), approximated by maximizing (sum_r q'_r), subject to capacity and reserve-price constraints.

1. Group RFQs by equal reputation; process reputation groups from highest to lowest. Solve the reserve-price constraints jointly within each group because each RFQ changes prices for other RFQs in the group. Respect (q'_r\le q_r) and (P_{d,i_r}\le\rho_r). Resolve remaining ties in favor of earlier due dates.
2. Reduce individually impossible requests to the quantity physically producible by the due date. Then identify conflict sets from negative available capacity and distribute excess demand according to:
[
q_r^{partial}=q'_r-
C^{conflict}
\frac{q'_r/rep_r^m}{\sum_{r'\in R^{conflict}}q'_{r'}/rep_{r'}^m}
]
Standard (m=3.0). The request quantity q'_r is part of the weight. `allocate_conflict_set` is an isolated helper and now has a synthetic equation-based regression test; it is not integrated into the runtime. It uses largest-remainder apportionment; exact remainder ties currently prefer earlier due dates, then input order. The 2008 text does not specify this integer tie rule, so it remains a provisional deterministic fallback. The helper is no longer tested against the printed Table 4 vector.

3. For conflict requests, process highest reputation first and allocate remaining capacity to earliest complete offers. Tied reputations receive equal quantities on each day with non-zero available capacity while requests remain. Earliest-complete offers retain the partial offer's unit price. Do not create an earliest-complete offer if the partial quantity was reduced solely by the reserve-price constraint.

A zero-quantity RFQ is a price probe. An RFQ due date is at least two days in the future and at most the game end; requested delivery day is (d+i+1).

### Payment — Section 4.8

The agent pays a down payment (typically 10%) when placing an order. The remainder is charged on shipment. Complete orders ship on or after due date, respecting earlier due-date orders. On the last game day, late outstanding orders are shipped partially as possible and billed. The document does not specify a pro-rata down-payment refund for undelivered quantity.

### Customer demand — equations (25)–(27)

The number of customer RFQs issued in each market segment on day (d) is Poisson distributed:

[
N=\operatorname{poisson}(Q_d)
]

The target average RFQ count changes according to:

[
Q_{d+1}=\min(Q_{max},\max(Q_{min},\tau_d Q_d))
]

The demand trend follows a bounded random walk:

[
\tau_{d+1}=\max(\tau_{min},\min(\tau_{max},\tau_d+\operatorname{random}(-0.01,0.01)))
]

The source states that (Q_0) is selected uniformly from ([Q_{min},Q_{max}]), (τ_0=1.0), and the trend resets to 1.0 when the updated target mean would exceed either boundary.

## 3. Current code mapping

`server/crates/engine-core/src/supplier_market_08.rs` exposes deterministic helpers for expected/willing capacity, cumulative supply, Equation (10) pricing, Equations (11)–(14) price availability, reserve-price tier optimization (18)–(21), normalized reputation, the isolated Equation (24) reference helper, the cumulative-budget fallback, and earliest-complete scheduling. `clear_supplier_rfqs` calls the reserve-price optimizer and then the `fork-derived-fallback` for production allocation. The fallback maps the 2008 reserve-adjusted q'_r, reputation, due date, and existing 2008 cumulative supply/commitment budgets to fork v1.1 §10.6 feasibility and weighted progressive filling. The Complete scheduler retains the 2008 reputation tiers and now schedules only the additional remainder beyond the reserved OnDate partial. Exact Equation (23) notation and conflict-set construction remain source-level ambiguities; the fallback is a project-level resolution, not official 2008 conformance. Capacity uses integer rational arithmetic to avoid floating-point nondeterminism. Passing helper tests does not establish that the complete RFQ market conforms to the 2008 algorithm.

### Rule-to-code mapping

| 2008 rule | Current code | Preliminary disposition |
|---|---|---|
| Equation (3), actual capacity | `arithmetic.rs::supplier_capacity` and `game.rs` supplier-line initialization | Daily scalar transition is integrated and has arithmetic tests. Uniform raw-u64 mapping and truncation are local choices; the source leaves the draw distribution/rounding unspecified. Initial `357..=743` uniform integer sampling is also a local interpretation of the `C^nom ±35%` description |
| Equation (4), expected capacity | `game.rs::clear_supplier_rfqs` via `supplier_market_08::expected_capacity` | Integrated; 99/1 recurrence is tested with synthetic vectors. The printed worked-example table has indexing conflicts, so full table indexing/rounding remains unverified |
| Equation (5), willing capacity | `game.rs::clear_supplier_rfqs` via `cumulative_willing_supply_by_due_offset` and `willing_capacity` | Integrated; the 20-day full-willingness horizon, 0.5% daily decline, and first-future-production-day to due-offset-2 mapping are tested. Per-day whole-unit rounding is an implementation choice; full table verification remains blocked by source indexing conflicts |
| Equations (6)–(7), commitments and available capacity | `game.rs::clear_supplier_rfqs` builds cumulative supply/commitment prefixes and passes them to `allocate_cumulative_budget_fork_fallback`; `supplier_market_08::available_capacity` remains the direct Equation (7) helper | A synthetic regression test verifies that suffix minima of cumulative budgets equal Equation (7) for commitments due on d+1 through d+4, including the next-day reservation mapping. A game-level regression now checks pre-existing orders due d+1 and d+2. The source does not explicitly define whether I is net of d+1 commitments; the runtime interprets it as divertable inventory after that reservation. Printed Table 1/4 values remain unusable as end-to-end goldens because of source indexing conflicts |
| Equations (8)–(9), reputation | `game.rs::reputation_ppm` and `SupplierRfqQuantityStages::reputation_exposure` | Integrated; actual `q'_r` from the tier optimizer feeds reputation exposure; zero-quantity probes have zero exposure |
| Equations (10)–(14), price | `supplier_market_08::candidate_price_available_capacity` and `offer_price`, called from `game.rs::clear_supplier_rfqs` | Integrated in runtime; synthetic formula tests are added. CI #143 (`47407568645`) passed for code HEAD `6760124f567085d724f757dac9129f83f20f5be6`: formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all succeeded. This verifies the code/test suite, not full TAC SCM-08 conformance; no conflicting table value is used as a golden expectation |
| Equations (18)–(21), winning RFQs | `supplier_market_08::select_winning_reserve_price_quantities`, called from `game.rs::clear_supplier_rfqs` | Tier-wise prefix caps plus pairwise threshold-exclusion search are integrated. The search evaluates cumulative low-reserve exclusions at each lead time individually and in pairs across distinct lead times, maximizing total q' and then preferring earlier-due quantities. Synthetic tests cover the same-lead RFQ #2/#4 distinction and a cross-lead pair exclusion. This remains bounded local search, not an exhaustive global optimizer; combinations requiring three or more distinct lead times and exclusions of unconstrained RFQs are not searched |
| Equations (22)–(24), partial offers | `game.rs::clear_supplier_rfqs` calls `supplier_market_08::allocate_cumulative_budget_fork_fallback`; `supplier_market_08::allocate_conflict_set` remains an isolated Eq. (24) reference helper | Production no longer allocates sequentially by agent/action order. It uses the owner-authorized `fork-derived-fallback`: exact weighted progressive filling under every cumulative due-date budget. The mapping uses 2008 reserve-adjusted q'_r, 2008 reputation and due dates, and the existing 2008 supply/commitment budgets. This is a project-level fallback, not an official 2008 rule. Multi-agent/multi-RFQ, due-date bottleneck, reputation weighting, exact ties and input-order independence have focused tests; latest CI result is recorded below |
| Section 4.7.3, earliest complete | `game.rs::clear_supplier_rfqs` via `residual_daily_capacity` and `supplier_market_08::earliest_complete_days` | Candidate set is the RFQs whose on-date allocation is below q'_r because of capacity. The scheduler preserves the 2008 reputation-first/equal-tier sharing rule. It reserves existing on-date partial quantities and schedules only the additional completion remainder, while the Complete offer itself retains the full q'_r. This applies the owner-authorized jointly-feasible alternative clarification; it does not import the fork's allocation priority or price rules |
| Section 4.8, final shipment/payment | `game.rs::final_settlement`; historical terminal factor | Final-day partial shipment now sorts by due day then acceptance ordinal; refund treatment for undelivered down payment remains unspecified by the 2008 report |



**Winning-set limitation:** Section 4.7.1 defines the winning RFQ set by a joint reserve-price-constrained quantity objective. The runtime now evaluates cumulative low-reserve threshold exclusions at each reputation-tier/lead-time group, both individually and in pairs across distinct lead times. Candidate sets are compared first by total q' and then lexicographically by earlier-due quantities. Synthetic tests cover the RFQ #2/#4 same-lead distinction and a cross-lead pair whose joint exclusion improves the total from 3 to 5. The search is still bounded local search: it does not enumerate combinations across three or more distinct lead times, and unconstrained-RFQ exclusions are not candidates. Exact global maximization remains unproven.

## 4. Published worked example: source values and consistency limits

Section 4.7 supplies a complete example. The initial conditions include (d=16), (P^{base}=100), (C^{nom}=2000), (C_d^{ac}=2100), (I=100), (T_{short}=5), and nine RFQs. The RFQ rows are:

| RFQ | Reputation | Quantity | Reserve price | Due day |
|---:|---:|---:|---:|---:|
| 1 | 1.0 | 1000 | 85 | 19 |
| 2 | 0.9 | 900 | 70 | 21 |
| 3 | 0.7 | 1500 | 0 (unconstrained) | 17 |
| 4 | 0.9 | 500 | 95 | 21 |
| 5 | 1.0 | 200 | 90 | 23 |
| 6 | 0.9 | 2000 | 95 | 18 |
| 7 | 0.6 | 600 | 90 | 21 |
| 8 | 0.9 | 1000 | 90 | 17 |
| 9 | 1.0 | 0 (probe) | 0 | 20 |

Published price-setting results include:
- RFQ 1: price 80.3, quantity 1000
- RFQ 5: price 71.7, quantity 200
- RFQ 2: no quantity due to reserve-price constraint
- RFQ 4: price 80.6, quantity 500
- RFQ 6: price 94.7, quantity 2000
- RFQ 8: price 90.0, quantity reduced to 120
- RFQ 3: price 121.3, quantity 1500
- RFQ 7: price 90.0, quantity reduced to 520
- RFQ 9: zero-quantity probe

After capacity allocation, RFQs 8, 3, 6 and 1 form a conflict set with excess demand 1,026. Published partial quantities for that conflict set are 100, 958, 1,660 and 876 respectively. Earliest-complete offers are then generated for RFQ 1 (day 20) and RFQs 3, 6 and 8 (day 21); no earliest-complete offer is generated for RFQ 7 because its reduction was caused by the reserve-price constraint.

## Source interpretation policy confirmed by the project owner

When the report's prose/equations and worked-example table values conflict, follow the prose and displayed equations. Preserve the conflicting table values as source transcription, but do not use them as implementation truth or regression golden values. Record unresolved notation or indexing contradictions instead of silently reconciling them. This policy was explicitly confirmed by the project owner on 2026-12-05. No separate decision ledger exists in this repository; this audit and the session handoff carry the record.

**Source-text boundary:** The report contains internal indexing mismatches between its prose, equations and worked example:
- Section 4.2 says RFQs due fewer than two days in the future are not considered. Table 2 uses \(d=16\) but lists due day 17 for RFQs 3 and 8. Under the Section 4.2/4.6 definition \(due=d+i+1\), this gives \(i=0\), which also makes the denominator \(iC_d^{ac}\) in Equation (10) zero. If the table's due-day labels instead mean \(d+i\), the price equation is defined, but that conflicts with the prose definition.
- Table 1's first row is labelled \(d+i=16\), with \(C^{fr}=200\) and \(C^{avl}=300\), while the example states \(I=100\). Equation (7) at \(i=0\) gives \(I\) when the later cumulative-free-capacity suffix is non-negative; it does not give \(I+C^{fr}=300\). The table therefore appears to use a different index origin from the displayed equation.
The Section 4.7.2 Equation (23) text also does not numerically reconcile with Table 4 as printed: the listed free-capacity rows around RFQs 8/3/6/1 do not make their reserve-adjusted quantities (120/1500/2000/1000) satisfy the displayed cumulative-free-capacity bound under either obvious day-offset reading. For RFQ 6, for example, the relevant Table 4 free-capacity sum is -21 or 77 depending on whether the table's due-day labels are read as d+i or d+i+1, both below q'_6=2000. The Eq. (24) partial quantities do match the printed example and the isolated helper, but that does not resolve the Eq. (23) mismatch. These are source-report inconsistencies, not transcription changes. The implementation follows the explicit Section 4.2 eligibility sentence and the displayed equation lead-time definition; it does not silently shift the source's table labels. The published example values remain useful as reference data, but a direct end-to-end runtime fixture requires the index convention to be resolved first.



## Source interpretation policy confirmed by the project owner

When the report's prose/equations and worked-example table values conflict, follow the prose and displayed equations. Preserve the conflicting table values as source transcription, but do not use them as implementation truth or regression golden values. Record unresolved notation or indexing contradictions instead of silently reconciling them. This policy was explicitly confirmed by the project owner on 2026-12-05. No separate decision ledger exists in this repository; this audit and the session handoff carry the record.

## Rust-version supplement policy confirmed by the project owner

The project owner further confirmed on 2026-12-05 that the current Rust version of this repository, `flashingwind/tacscm-rs`, is the supplement source for unresolved contradictions. This is **not** permission to replace clear TAC SCM-08 rules or to label Rust-specific behavior as an official 2008 rule.

Apply the following order:

1. Follow an unambiguous rule in CMU-ISR-08-117.
2. If the 2008 report remains internally contradictory after applying the confirmed prose/equation-over-table priority, inspect the current Rust implementation, its design documentation, and its regression tests.
3. Adopt a Rust behavior as a project-level supplement only when those sources define the same behavior consistently. Record it as `rust-supplement`, cite the code path and tests, and keep it visibly separate from the official 2008 rule.
4. If the runtime is explicitly an approximation, the helper is not wired into production, or the implementation/docs/tests disagree, do not promote it to a supplement. Keep the issue `unresolved` until the behavior is made coherent and tested.
5. Do not use 2005–2007 rules as the default supplement source. They are not substitutes for the current Rust implementation under this owner decision.

### Initial disposition of known supplier-market contradictions

| Issue | Current Rust evidence | Disposition |
|---|---|---|
| Worked-example Tables 1–4 conflict with prose/equations | Runtime follows the explicit RFQ eligibility and equation-based indexing; table values are not runtime goldens | Resolved by the already-confirmed source priority, not by importing another year's rule |
| Equation (23) individual cap and conflict-set membership | Production now uses the fork-derived cumulative-budget feasibility fallback over post-price-adjusted RFQs. Each request is capped by q'_r and each unit increment must fit every cumulative budget from its due day onward | `fork-derived-fallback` for production allocation; the fallback replaces the ambiguous individual-cap/conflict-set construction with one all-due-date feasibility test. This is not an official 2008 rule |
| Equation (24) proportional reduction | `supplier_market_08::allocate_conflict_set` remains tested as an isolated transcription of the displayed equation; production uses the authorized progressive-filling fallback | `fork-derived-fallback` supersedes Equation (24) only in the production allocator because the source capacity/conflict-set constraints do not yield a coherent production procedure. Keep the equation helper as a source reference; do not claim production implements Equation (24) |
| Complete-offer candidate set and residual capacity | Runtime considers requests whose on-date allocation is below q'_r due to capacity. It reserves the OnDate partial and schedules only the completion remainder; the Complete offer remains for full q'_r | `clarified` under the owner-authorized jointly-feasible alternative principle. The partial is not counted twice; the 2008 reputation-first/equal-tier scheduler is retained |
| Actual-capacity random draw and initial-capacity distribution | Runtime has deterministic uniform-draw/truncation choices and arithmetic tests, but the 2008 source does not specify these distributions or rounding rules | Runtime implementation details; not established as 2008 source rules |
| Final down-payment refund for undelivered quantity | Runtime retains the original down payment and has a helper test; the 2008 report is silent on refund treatment | Runtime behavior for a source omission; not established as a 2008 rule |

**Current TACSCM-RS policy:** implement CMU-ISR-08-117 as faithfully as the available source permits. An explicit, unambiguous 2008 rule takes precedence over current runtime behavior; if the runtime differs, record it as a conformance gap rather than an alternate rule. Only where the source is internally contradictory or silent may the current Rust implementation provide a local supplement, and only when its production path, design notes, tests, and explicit owner decision support the same behavior. Keep every such supplement narrowly scoped and clearly distinguished from official 2008 rules.

The 2026-12-05 implementation checkpoint below records the origin and implementation of the supplier-allocation fallback and Complete-remainder rule. The fallback addresses the unresolved 2008 supplier-allocation equations; it does not change the general source-priority policy or make unrelated runtime behavior normative.

**Visual verification:** the original 26-page PDF was rendered and inspected page by page. Equations (1)–(27) and Tables 1–7 were checked against their corresponding original page images. Tables 1–4, including column order and intermediate values, match the source transcription. Their values remain reference data only where they conflict with the report's prose/equations; they are not implementation goldens. This verifies the transcription against the PDF, not runtime conformance.

## Fork-derived fallback for irreducible 2008 contradictions (owner decision, 2026-12-05)

Historical decision, 2026-12-05: when (a) the 2008 source was internally contradictory or under-specified, (b) the conflict could not be resolved from the 2008 source itself, and (c) the current Rust implementation/design/tests did not provide a coherent supplement, the unresolved behavior could be filled only at the narrow point of conflict from `rekrevs/tacscm-challenge` v1.1. This was not permission to import the fork's 2026 rules wholesale or replace unambiguous 2008 rules. The 2026-12-12 clarification reaffirms this narrow exception and the general priority of clear 2008 rules.

This is a project-level, fork-derived fallback, not a claim that the imported detail is an official TAC SCM-08 rule. Record the exact source section, the 2008 contradiction it addresses, the minimal imported behavior, and the excluded surrounding 2026 mechanics. Keep the imported behavior isolated behind a clearly named rule/helper and add focused tests for the contradiction boundary.

### Classification and scope

- `preserved`: may be used as a strong cross-check for behavior retained from the 2007 rules, subject to consistency with the 2008 source.
- `clarified`: may supply a narrow missing operational detail where the 2008 text does not settle it.
- `changed`: not eligible for routine adoption. It may be used only under this explicit irreducible-contradiction exception, and only if that specific changed mechanism is the minimal workable resolution. Label it `fork-derived-fallback`, never `preserved` or `clarified`.
- `new`: do not import unless a separate project decision explicitly authorizes it.

These labels describe provenance relative to the 2008 source. They do not authorize a runtime behavior to override a clear 2008 rule; any adopted supplement is limited to the specific contradiction or omission it addresses.

### Supplier-market application

The fork's `rules/CHANGES.md` classifies supplier allocation as `changed`: deterministic weighted progressive filling by request size and reputation cubed. Its supplier alternatives are classified `preserved, clarified`: a partial offer plus an earliest-complete alternative, jointly feasible. The detailed fallback algorithm is in fork `rules/RULES.md` §§10.6–10.7.

For the unresolved 2008 Section 4.7.2 / Equations (22)–(24) production allocation, the weighted progressive-filling rule is the owner-authorized, fork-derived supplement implemented by `allocate_cumulative_budget_fork_fallback`. It supplies a coherent production procedure only for this unresolved allocation conflict. Its exact mapping to the existing 2008 cumulative supply/commitment budgets is documented in the implementation checkpoint below. It imports no fork posted-price mechanism, 2026 capacity equations/rounding, batch timing, random tie-breaking details, order protocol, or other changed/new mechanics. The 2008 price and RFQ-selection stages remain unchanged.

For Section 4.7.3 earliest-complete alternatives, the fork's jointly-feasible alternative principle may be used as a `clarified` interpretation only for the unresolved candidate/residual-capacity semantics, while retaining all explicit 2008 eligibility, pricing, and due-date rules.

## 5. Immediate implementation sequence

1. Use synthetic equation-derived fixtures for independently testable formulas. Keep contradictory worked-example values as transcription/reference data, not regression goldens. Where a source contradiction remains, assess the current Rust behavior under the owner-confirmed supplement policy before changing production code.
2. Continue using the dedicated `tac-scm-08` supplier-market module and fixed profile; do not reintroduce legacy challenge or research profile paths.
3. Implement scalar capacity, expected/willing capacity, reputation and price helpers with checked rational arithmetic and unit tests.
4. Implement reputation-tier price optimization and reserve-price quantity reduction.
5. Eq. (23)/(24) production allocation is now connected through the owner-authorized fork-derived cumulative-budget fallback; Complete candidates and remainder reservation are also connected. Continue auditing the mapping and preserve the explicit distinction from official 2008 rules.
6. Add synthetic regression tests for the equations and separately retain Tables 1–4 as source-transcription reference data. Do not use values that conflict with the prose/equations as regression goldens.
7. Implement the 2008 supplier delivery and payment/terminal rules.
8. Run the Rust workspace test suite and Clippy in GitHub Actions before claiming implementation conformance.

Further production changes must be preceded by source-to-code review and focused tests. Current CI status must be checked for the exact code commit before reporting validation; local Cargo execution is not claimed.


## 2026-12-05 implementation checkpoint: cumulative-budget allocation fallback

### Mapping from the 2008 procedure to the authorized fallback

- The 2008 price-selection stage (Section 4.7.1, Equations 18–21) remains unchanged. Section 4.7.1 explicitly says capacity constraints are disregarded at this stage; q'_r is adjusted for reserve-price feasibility, not already capacity-limited. Only requests with positive reserve-adjusted quantity enter the subsequent capacity allocation.
- Each request's fallback cap and weighting quantity are the 2008 reserve-price-adjusted q'_r produced by the existing price stage. Upstream v1.1 §10.6 writes its weight denominator using its request quantity q_r; this mapping deliberately treats the 2008 capacity-stage request quantity q'_r as that input, because reserve-price adjustment is completed before 2008 capacity allocation and Equation (24) also weights by q'_r. The original RFQ quantity, reserve-price rules, posted 2008 offer price, and RFQ eligibility logic are not replaced by fork rules.
- Define F(t) as current inventory plus cumulative willing capacity through production day t, less existing commitments due by shipment day t. In the runtime this is supply(t) - committed(t), using the existing 2008 capacity/commitment calculations. From 2008 Equation (7), available capacity for a due date with lead index i can be rewritten as C_avl(i) = min_{k >= i} F(k): the suffix minimum of cumulative free-capacity prefixes. This is the capacity constraint in Equation (22) expressed over all due dates.
- The fallback budget is B(t) = max(0, F(t)). An allocation increment for an RFQ due on day d is allowed only if every B(t), for t >= d, remains non-negative after adding that unit. Equivalently, the increment must preserve the suffix-minimum availability in Equation (7) for every requested due date. This is the fork v1.1 §10.6 cumulative-budget feasibility condition mapped onto the existing 2008 budget vector; no fork capacity equation or rounding rule is imported.
- Among feasible increments, the exact rational priority is (x_r + 1) / (q'_r * rho_r^3). Fraction comparisons use checked integer cross multiplication. The production helper uses a suffix range-add/minimum segment tree to enforce all later due-date constraints.
- Exact ties are resolved by earlier due day and then stable RFQ id. This is a local deterministic tie-break, not a rule stated by the 2008 report and not the fork's random-rank tie-break. It is intentionally not presented as an imported 2026 rule.
- This is `fork-derived-fallback` for the irreducible production-allocation ambiguity. It is not official TAC SCM-08 behavior. The isolated `allocate_conflict_set` helper still tests the displayed Equation (24), but it is no longer the production allocator.

### Earliest-complete joint feasibility

- A capacity-partial request is a request whose on-date allocation x_r is below q'_r. Reserve-price-only quantity reduction does not create a Complete alternative.
- The on-date partial allocation remains reserved in the original due-date cumulative budget. For the Complete alternative, only the additional remainder q'_r - x_r is scheduled against residual capacity. The Complete offer presented to the agent is still for the full q'_r.
- This avoids counting the already reserved partial twice while ensuring that, for each RFQ, either its OnDate partial or its Complete alternative can be selected without exceeding the cumulative capacity plan.
- The existing 2008 scheduler order—higher reputation first and equal sharing within a tied reputation tier—is retained. The fork's weighted allocation priority is not reused for the Complete stage.

### Code and regression coverage

- `supplier_market_08.rs`: added `allocate_cumulative_budget_fork_fallback`, with exact fraction comparison and suffix cumulative-budget feasibility. The Equation (24) helper remains as a separate source-reference helper.
- `game.rs::clear_supplier_rfqs`: replaced sequential agent/action-order allocation with the fallback; Complete candidates now schedule only the completion remainder while offers retain full q'_r.
- Helper tests cover a later due-date bottleneck, reputation weighting, exact-tie stability, and input-order independence.
- An engine integration test submits two RFQs from each of six agents to one scarce supplier line and checks identical allocations when action input order is reversed, positive allocation to every RFQ, and equal-share behavior for equal requests.
- A focused Complete test verifies that a 10-unit Complete offer with a 5-unit OnDate reservation schedules only the remaining 5 units on the later available day.

### Exclusions

No fork posted-price mechanism, same-batch price behavior, fork capacity equations/rounding, random rank tie-break, batch protocol, supplier order protocol, or unrelated 2026 rules were imported. No conflicting worked-example Table 1–4 value was used as a regression golden.


### Allocation performance and equivalence check (2026-12-05)

The production fallback now uses a BinaryHeap priority queue with exact rational ordering. A uniquely best request is batched until its next score reaches the next candidate or a cumulative-budget/request limit binds. Equal-score requests with the same due day and denominator are batched in full rounds only while their next score remains strictly ahead of the next outside candidate; the heap resolves the boundary tie. Other equal-score groups are processed in stable tie order. This preserves the unit-step weighted progressive-filling order. Tests compare the batched result against a simple unit-step reference and cover the equal-score boundary against an outside candidate. The suffix range-add/minimum segment tree remains the feasibility guard.

Current code HEAD: `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0`. CI #157 (`47463411506`) has passed formatting, Python SDK tests, and frozen baseline generation; workspace tests are in progress. Do not claim full CI success until workspace tests and Clippy finish.


### Why the fallback is necessary after the 2008 price stage

Section 4.7.1 explicitly disregards capacity constraints while selecting reserve-price-feasible q'_r. Section 4.7.2 then imposes Equation (22) and gives Equation (23) as an individual capacity cap, but the displayed cap and the Table 4 free-capacity values do not form a coherent executable procedure. Equation (24) gives a clear reputation-weighted reduction formula, but it depends on the unresolved conflict-set/individual-cap result. The owner-authorized fallback therefore begins after the unchanged 2008 price stage and replaces only the production capacity-allocation/conflict-set resolution. It is not a replacement for the price optimizer, and it is not claimed to implement the displayed Equation (24).


### Latest verification checkpoint

Latest code HEAD: `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`. CI #169 (`47493734110`) completed successfully: formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all passed. This verifies the implementation and tests, not complete conformance to the 2008 source.


### Equation (6)–(7) capacity mapping clarification

The production state stores total physical supplier inventory. For the cumulative-budget form, existing orders due on or before each shipment day are subtracted from cumulative willing supply. This is equivalent to the Equation (7) helper when its I is interpreted as divertable inventory after reserving the d+1 commitment (total physical inventory minus C_cm at offset 0). The report says I is computed after the day's orders are shipped, but does not explicitly spell out this reservation. Treat the equivalence as the runtime's documented mapping, not as an independently proven wording detail. The synthetic test covers a negative future free-capacity day so the suffix minimum, not merely the current prefix, binds.


### Latest Equation (6)–(7) test checkpoint

Latest code HEAD: `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`. CI #169 (`47493734110`) completed successfully. The corrected Equation (7) fixture uses the helper's five-entry due-offset horizon; formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all passed.


The Equation (7) synthetic fixture uses the helper's actual horizon: expected-capacity input length 5 yields due-offset supply `[100, 100, 150, 210, 280]`. Existing commitments due d+1 through d+4 are `[30, 20, 70, 40]`, giving cumulative commitment prefixes `[0, 30, 50, 120, 160]`. The suffix availability for due offsets 2, 3, and 4 is `[90, 90, 120]`, matching Equation (7) lead-time indices 1, 2, and 3. There is no offset-5 sample in this fixture.


## 2026-12-05 reserve-price optimizer verification update

- The source equations (11)–(14) were visually checked against the original CMU-ISR-08-117 PDF (printed page 10). The stale code comment claiming glyph/summation-limit verification was pending has been corrected.
- Added `reserve_price_optimizer_matches_exhaustive_small_integer_oracle`, which enumerates all integer q' vectors for a small multi-lead fixture with an existing commitment and compares the prefix optimizer's result against the maximum feasible total and earlier-due tie priority. This validates the optimizer over a fixed selected set; it does not independently validate the pricing equations or the global winning-set search.
- Added `winning_set_search_finds_cross_lead_pair_exclusion`. It covers a synthetic case where either exclusion alone does not improve total q', but a pair of exclusions at different lead times raises the result from 3 to 5.
- The winning-set search now checks cumulative positive-reserve thresholds at each lead time and their pairs across distinct lead times. It also uses earlier-due quantity priority for equal totals. It remains a bounded local search, not an exhaustive solution of the full combinatorial problem.
- CI #172 (run `47511906431`, code head `67207366c6556ba5f30f015b787930097baf2a38`) passed formatting, Python SDK tests, frozen-baseline generation, workspace tests, and Clippy.
- CI #174 (run `47512955536`, code head `2c3d3db6d06599805872e3e6ec861f67bd047b22`) passed formatting, Python SDK tests, frozen-baseline generation, workspace tests, and Clippy after the cross-lead search change.
