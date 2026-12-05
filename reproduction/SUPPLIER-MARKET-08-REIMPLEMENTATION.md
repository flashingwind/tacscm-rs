# TAC SCM-08 supplier market reimplementation design

- Date: 2026-12-03
- Target source: TAC SCM-08, CMU-ISR-08-117, May 2008, Sections 4.1–4.8
- Official source PDF: http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf
- Related gap audit: [TAC-SCM-08-GAP-AUDIT.md](TAC-SCM-08-GAP-AUDIT.md)
- Status: the runtime integrates Equations (10)–(14), the tier-wise reserve-price quantity optimization (18)–(21), and an owner-authorized `fork-derived-fallback` for production allocation under cumulative due-date budgets. Complete alternatives now reserve only the additional remainder beyond the OnDate partial. These are project-level fallback/clarification choices, not official 2008 rules; the supplier market remains a partial reconstruction.

## Why this subsystem is first

The supplier market is one of the most consequential remaining implementation gaps. The 2008 specification describes a specific dynamic pricing and multi-stage offer allocation algorithm. The former 2026 posted-price path and the sequential maximum-cumulative-quantity approximation have been removed. For the irreducible 2008 capacity/conflict-set contradiction only, the production allocator now uses the owner-authorized `fork-derived-fallback` described below; it is not an official 2008 rule.

The supplier market should therefore be implemented as a target-specific subsystem with tests, rather than by changing a few constants in the existing allocator.

## 2008 algorithm, decomposed

Implementation started in `server/crates/engine-core/src/supplier_market_08.rs`. This module provides deterministic, integer-arithmetic helpers for expected capacity, willingness, free capacity, available capacity, and reputation. Expected/willing capacity and the reputation calculation are integrated into the runtime. The engine has now moved reputation storage to one supplier-agent account shared across that supplier's component lines; observations, events, and state commitments use the same supplier-level scope. A regression test covers the two CPU lines for pintel. This matches the 2008 paper's agent-supplier wording and the SICS 0.8.18 source; 2008 MinneTAC-specific source confirmation remains open. Free/available capacity helpers remain to be integrated into the exact multi-request allocation procedure. The supplier-agent reputation-scope refactor passed CI #89 on 2026-12-04. Its tests are not evidence of full TAC SCM-08 reproduction.

### A. Per-line state and daily production

For every supplier/component production line, retain:

- nominal capacity and current actual daily capacity;
- on-hand supplier inventory;
- outstanding orders and their due dates / undelivered quantities;
- per supplier-agent offered and purchased quantities used for reputation, shared across that supplier's component lines;
- expected future capacity and willing future capacity for planning.

The specification's Section 4.3 defines actual capacity as a mean-reverting random walk with lower bound 1, based on previous actual capacity, a random perturbation around ±5% of nominal capacity, and a 1% reversion toward nominal capacity. This is distinct from the expected-capacity recurrence in Section 4.4.

Existing orders have priority when actual capacity falls short. Suppliers produce to the day's capacity and ship complete orders on or after their due dates, subject to earlier orders. Only on the final game day are partial shipments made to exhaust available inventory.

### B. Expected capacity and willing capacity

Section 4.4 distinguishes:
- expected capacity: a 99% carry-over of the previous expected value plus 1% of nominal capacity;
- willing capacity: all expected capacity within the short-term horizon, with an increasing reserve beyond that horizon;
- free capacity: willing capacity less outstanding commitments;
- available capacity for an RFQ due date: current inventory plus cumulative free capacity, adjusted for future commitments.

These arrays are horizon-wide and cumulative. `clear_supplier_rfqs` contains the expected-capacity recurrence, willingness reduction and cumulative budgets. The due-day offset mapping has been corrected: shipment due at offset 2 uses production lead-time index 1, and a regression test covers that mapping. The complete inventory/commitment/suffix-minimum treatment in Equations (6)–(7) is still not verified. A per-request independent capacity check is insufficient because accepting one RFQ changes the capacity available to all other due dates.

### C. Reputation

Section 4.5 defines each agent's order ratio as purchased quantity divided by offered quantity. Initial offered and purchased endowments are equal (2,000 in the standard profile), and both quantities recover by 100 per day.

The reputation value is capped by the acceptable purchase ratio. The acceptable ratio differs for single-source CPUs and components with multiple suppliers. The offer exposure for an RFQ is not always the final quantity ordered: the specification defines how partial offers, earliest-complete offers and 20% of the reserve-price-adjusted quantity contribute. The former challenge code used 20% of the original requested quantity and applied the acceptable-ratio multiplier differently to the initial endowment and daily recovery. The Rust engine now uses the normalized-reputation helper and passes the actual q'_r from the Section 4.7.1 optimizer into the q'_r-based offer-exposure rule.

**Account scope correction:** reputation is an agent-supplier relationship, not an independent account for every supplier/component line. The SICS 0.8.18 source audit identifies one ReputationManager per manufacturer within a supplier instance, shared by that supplier's component lines. The 2008 paper's wording is also supplier-level. The Rust engine has been refactored to a supplier-agent account shared across all lines for that supplier; the per-line reputation map and component_id in reputation records have been removed. A regression test checks shared counts and a single observation record across pintel's two CPU lines. The SICS code is 2006 evidence, so exact 2008 MinneTAC source confirmation remains open; the Rust shared-account refactor passed CI #89 on 2026-12-04.

This is materially different from treating reputation as a static score or simply multiplying a request's priority by a reputation power.

### D. Price computation

Section 4.6 computes prices from demand-to-supply pressure and reputation. For each reputation tier, demand includes current RFQs from agents at least as reputable as that tier plus existing unsatisfied commitments. Supply uses projected **actual** capacity for pricing, not expected capacity. The formula separates prior availability and the negative effect of commitments due later in the horizon.

The 2008 source formulas are authoritative. The original 26-page PDF has been rendered and inspected page by page. Equations (1)–(27) and Tables 1–7 have been visually checked against the original page images. Equation (23) uses cumulative free capacity \\(C^{fr}_{d,j}\\), not actual capacity; the table columns and worked-example intermediate values are recorded in `SUPPLIER-MARKET-08-FORMULAS.md`. This confirms the transcription, not runtime conformance.

### E. Offer processing: three stages

Section 4.7 explicitly orders the work:

1. **Select winning RFQs and set prices (4.7.1).**
   - Process reputation tiers from highest to lowest.
   - For each tier, solve the reserve-price constraints jointly because an RFQ changes the price of other RFQs.
   - Respect each RFQ's requested quantity and reserve price.
   - Deliberately disregard capacity constraints in this stage; capacity is applied only in the following partial-offer and earliest-complete stages.
   - For remaining ties, prefer earlier due dates.
   - A zero-quantity price probe is supported.

2. **Allocate capacity for partial offers (4.7.2).**
   - Enforce horizon-wide available-capacity constraints.
   - First cap each reserve-adjusted request by cumulative free capacity through its due-date lead-time index, \(q'_r\leq\sum_{j=1}^{i_r}C^{fr}_{d,j}\) (Eq. 23); this is the physical-feasibility pre-reduction before shared conflict allocation.
   - Identify conflict sets where aggregate offers overcommit capacity.
   - The displayed 2008 Equation (24) distributes the conflict excess in proportion to `q'_r / reputation_r^m`, with m = 3.0 in the standard tournament. The isolated allocate_conflict_set helper retains this equation as a source-reference implementation.
   - Production uses the separately authorized fork-derived cumulative-budget fallback instead, because the 2008 individual-cap/conflict-set capacity constraints do not yield a coherent runtime procedure when reconciled with the worked example. The fallback is not represented as the 2008 Equation (24) algorithm.

3. **Allocate earliest-complete offers (4.7.3).**
   - The capacity-partial requests produced by the fallback are the Complete candidates; reserve-price-only reductions do not qualify.
   - Keep the OnDate partial reserved at its original due date and schedule only the additional remainder (q'_r - x_r) against residual cumulative capacity. The Complete offer itself remains for the full q'_r.
   - Process conflict requests in decreasing reputation order.
   - For equal reputation, allocate equal quantities across days with available capacity while requests remain.
   - Keep the unit price from the corresponding partial offer.
   - Do not create earliest-complete offers for partial quantities caused solely by reserve-price constraints.

The worked example in Tables 1–4 is source reference data. Use only values that are consistent with the report's prose and displayed equations as regression expectations. The owner has explicitly ruled that conflicting table values remain transcription references, not golden test values; synthetic fixtures must cover the equation behavior without silently reconciling those conflicts.

### F. Payment and delivery

Section 4.8 specifies a down payment (typically 10%) when an order is placed and the remainder when components ship. Orders ship complete on or after due date, in due-date priority order. On the last game day, late outstanding orders are partially shipped to the extent possible and billed. The current challenge's pro-rata down-payment refund for undelivered final quantities is explicitly a changed rule and must not be reused without contrary 2008 evidence.

## Mapping to the current Rust engine

Initial source inspection points to these areas:

| Current source | Current responsibility | Planned treatment |
|---|---|---|
| `server/crates/engine-core/src/game.rs` supplier fulfillment | Produces and ships supplier orders | Due-day priority is applied to final-day partial shipments, with acceptance ordinal as the same-day tie-break. Equation (3) daily transition is integrated; initial-capacity distribution, random-draw distribution and integer rounding remain local assumptions. Clarify the source's unspecified down-payment refund treatment |
| `game.rs` `clear_supplier_rfqs` | Builds capacity arrays, prices RFQs, allocates offers | Equations (10)–(14) and (18)–(21) are integrated. Production allocation now uses the owner-authorized cumulative-budget `fork-derived-fallback` for the irreducible Eq. (22)–(24) contradiction; Complete alternatives schedule only the completion remainder. This is not official 2008 behavior |
| `server/crates/engine-core/src/arithmetic.rs` | Fixed-point math and current allocators | Add exact helpers for 2008 equations; do not silently reuse changed rounding |
| `server/crates/engine-core/src/random.rs` | Named deterministic streams | Isolate target RNG adapter; current stream namespace is not proof of original RNG |
| `server/crates/engine-core/src/historical.rs` | 2008 finance, storage, and supplier-settlement helpers | Keep evidence-backed finance/storage/settlement helpers; supplier pricing now resides in `supplier_market_08.rs` |
| `rules/PROFILE.md` | Fixed TAC SCM-08 standard parameters | Keep one fixed profile and verify each parameter against Table 7 |

The runtime now has one fixed `tac-scm-08` profile. Do not reintroduce selectable challenge profiles or research-only factor switches. Production-to-due-date offset mapping, final-day due-date priority, Equation (10)–(14) pricing, Equation (18)–(21) tier optimization with pairwise cross-lead threshold exclusions, the narrow cumulative-budget allocation fallback, and Complete-remainder scheduling are implemented with regression coverage. The winning-set search remains bounded rather than globally exhaustive; the allocation fallback is a project-level exception, not a claim of exact 2008 conflict-set conformance.

## Test strategy

1. **Scalar equation vectors:** actual-capacity transition, expected capacity, willing capacity, free capacity, available capacity, reputation, price and down-payment calculations.
2. **Source-derived fixtures:** test prose and equations independently. The project owner has decided that conflicting Table 1–4 values are transcription references only, not implementation truth or regression golden values; use synthetic vectors for equation behavior until source contradictions are resolved.
3. **Boundary cases:** zero-quantity probe, zero reserve price (unconstrained), reserve-price reduction, exact tie, due-date priority, no capacity, final-day partial shipment.
4. **Cross-request coupling:** verify that a new RFQ changes prices and allocations for the same reputation tier according to the documented joint optimization.
5. **Reputation tiers:** verify lower-reputation RFQs do not alter prices already determined for higher-reputation tiers.
6. **Capacity conservation:** no schedule overcommits any due date/horizon; earlier commitments retain priority.
7. **Settlement ledger:** down payment, shipment balance, final partial shipment and no unsupported refund.
8. **Determinism:** same initial state, random draws and action batch produce byte-identical market outputs. This is an internal test property; it does not by itself establish the original server's random stream.

## Decisions required from evidence, not guesswork

- The original PDF transcription has been visually checked in full: Equations (1)–(27) and Tables 1–7. Figure images are not embedded; the original captions are retained.
- Tie-breaking when the 2008 specification leaves implementation latitude.
- The printed Equation (23) left-hand symbol q'_r conflicts with the Section 4.7.2 prose about partial-offer quantity q_r^partial. Do not infer a correction without further source evidence.
- The precise mapping of random draws and process seeds to supplier capacity.
- Exact rounding semantics at each formula boundary.
- Whether any TAC SCM-08 server source or reference trace is available to validate implementation details omitted from the specification.

Equations (12)–(14) are no longer provisional at the glyph/index level: the user-provided image of page 10 was checked and the transcription was corrected. This resolves the transcription question, but does not make the pricing path implemented or verified. The candidate pricing helpers remain isolated; integrate them only after the remaining pricing algorithm, rounding behavior, and worked examples are checked and tested. Equation (23) is no longer a transcription uncertainty: the image shows \(C^{fr}_{d,j}\), the cumulative free-capacity bound. The production implementation and its rounding behavior remain unverified.


## Implementation update (2026-12-03)

- Added isolated `candidate_price_available_capacity` and `offer_price`
  primitives with arithmetic tests in `supplier_market_08.rs`.
- These helpers are **not integrated** into `clear_supplier_rfqs`; the runtime
  still calls `historical_supplier_price`, which is an approximation and is
  not TAC SCM-08 compliant.
- The complete original PDF was subsequently visually checked; Equations (1)–(27) and Tables 1–7 are confirmed in the formula transcription. The exact runtime implementation and rounding behavior remain unverified.
- The Equation 10 helper uses the engine's microcredit half-even rounding.
  The original server's exact price-rounding precision remains unconfirmed.


## Supplemental SICS 0.8.18 source cross-check (2006)

The separate SICS 0.8.18 source audit provides useful carry-over evidence,
but it is not direct proof of the 2008 MinneTAC implementation:

- Supplier time-unit processing updates line dates and reputation, expires
  promises, recovers manufacturer reputation, delivers previous-day orders,
  processes current RFQs, processes offers for prior RFQs, then performs
  current production/capacity notifications.
- A down payment is 10% of unit price × quantity (using the configured rate);
  the balance is charged on shipment.
- Normal due-date delivery requires enough inventory for the complete order.
  At simulation termination, remaining inventory may be shipped partially;
  the unfilled remainder disappears. The inspected code has no pro-rata
  down-payment refund path.
- The source uses reputation exponent 2.0, while the TAC SCM-08 specification
  states 3.0. Keep 3.0 for the 08 profile; do not import the 2006 parameter.

Use these points as cross-checks only. Confirm any 2008-specific difference
against the 2008 rules or server source before treating it as normative.

## Implementation update (2026-12-04; supersedes earlier pending notes)

### Verified changes

- CI #89 (`47247633783`, commit `186d9105b477ba035906d4f5cc60eebf7f9cd602`) passed format, Python frozen-baseline generation, all 100 Rust tests, and Clippy. This includes the runner schema-v3 compatibility fix and shared supplier-agent reputation-account refactor.
- CI #94 (`47250076437`, commit `3fdbd39df4eb7a857515abecad8094179a0928d3`) passed the isolated RFQ quantity-stage model and its validation tests.
- `SupplierRfqQuantityStages` explicitly models original request q_r, reserve-price-adjusted q'_r, and capacity-limited on-date partial quantity. The helper determines Complete eligibility only when capacity, not reserve price alone, caused a reduction.
- `reputation_exposure` implements the Section 4.5 maximum of partial-offer quantity, accepted Complete quantity, and 20% of q'_r. The current runtime uses it at offer creation; accepted Complete orders continue to raise the recorded exposure to the accepted quantity.

### Current runtime wiring (CI #102 passed)

- `clear_supplier_rfqs` now uses the quantity-stage model for currently price-eligible requests. Because the joint reserve-price optimizer is not implemented, accepted requests still use the temporary assumption q'_r=q_r; this is not the full Section 4.7.1 behavior.
- The prior per-RFQ empty-shadow Complete checks have been replaced by a shared daily-capacity scheduler using `residual_daily_capacity` and `earliest_complete_days`. The shared scheduler processes reputation tiers and shares daily capacity among equal-reputation requests.
- Complete alternatives now retain the unit price of their corresponding on-date offer, as required by Section 4.7.3, rather than recalculating a price for the later due date.
- Code commit `424ce7ee130db4167d7b9870a2d66fb01b400f5c` passed CI #101 (`47268207744`): format, Python baseline generation, workspace tests (73 + 1 + 15 + 16 tests), and Clippy all succeeded. CI #98 and #100 were superseded/cancelled.
- Test-only commit `86476f73f04c6232fe9aceb02d4835239213337a` asserts `complete.unit_price == on_date.unit_price`; CI #102 (`47278036085`) passed format, frozen baseline generation, all workspace tests, and Clippy.

### Still not implemented / not verified

- Exact joint reserve-price tier optimization and positive q'_r reduction under reserve-price constraints.
- Exact conflict-set detection, Eq. (23) individual free-capacity pre-reduction and Eq. (24) partial-offer allocation in the production RFQ path. The current on-date allocation remains sequential and is not the specified reputation-weighted conflict allocation.
- The shared Complete scheduler currently treats all capacity-partial RFQs as its candidate set; exact conflict-set membership remains to be implemented. The runtime subtracts all on-date allocations from the capacity budget before Complete scheduling, while the helper contract specifies reserving existing orders and non-conflict partial offers. Whether this double-counts the candidate RFQs' partial alternatives has not been resolved against the source algorithm. Its residual daily capacity construction and integer remainder behavior still need worked-example verification.
- Equations (1)–(27) and Tables 1–7 are visually checked against the complete original PDF and transcribed in the formula document. This does not verify the runtime pricing/offer algorithm.
- The runtime still uses `historical_supplier_price`; it does not yet use `candidate_price_available_capacity` and `offer_price` for actual supplier RFQs.

### Source-version warning

- The TAC SCM-08 source is the May 2008 report CMU-ISR-08-117. Similar CiteseerX reports CMU-ISRI-04-139 (2005) and CMU-ISRI-05-132 (2006) are not substitutes; their worked examples and formulas differ. See `SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`.

Full implementation/evidence log: [SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md](SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md).


## Runtime correction checkpoint (2026-12-05)

- `cumulative_willing_supply_by_due_offset` maps a shipment due at offset 2 to expected/willing production lead-time index 1. `clear_supplier_rfqs` now uses this helper instead of indexing willingness by the shipment offset itself. A unit regression test covers a non-nominal capacity sequence.
- Final-day partial shipments now sort outstanding orders by `(due_day, acceptance_ordinal)`. A regression test verifies that an earlier-due order wins over a later-due order even when its acceptance ordinal is later, and that acceptance ordinal remains the deterministic tie-break for equal due dates.
- The current GitHub connector did not return a workflow run or status check for the commits in this correction sequence. The tests have been added/updated but are not reported as CI-passing.
- Remaining supplier-market gaps are unchanged: Equations (10)–(14), tier-wise optimization (18)–(21), production-path individual cap/conflict allocation (23)–(24), and exact conflict-set/Complete candidate construction.
- Source boundary recorded: Section 4.2's minimum two-day RFQ eligibility conflicts literally with Table 2's day-17 RFQs when d=16. The implementation continues to follow the explicit Section 4.2 sentence; the worked-example labels are not silently reinterpreted.


## Implementation checkpoint (2026-12-05; current source-based work)

### Integrated

- `supplier_market_08::candidate_price_available_capacity` and `offer_price` are now called from `game.rs::clear_supplier_rfqs`. Existing commitments are passed by exact due-lead-time bucket; pricing uses actual current capacity, current inventory treatment, and all q'_r from the current and higher reputation tiers.
- `optimize_reserve_price_quantities` derives cumulative-prefix caps from Equations (11)–(14), applies a common strictest-positive-reserve cap for each tier/lead time using half-even microcredit rounding, and fills earlier due dates first. `select_winning_reserve_price_quantities` wraps it in a greedy exclusion search: it removes a lowest-reserve group only when doing so increases that tier's total q'. A synthetic test covers the Section 4.7.1 prose distinction where RFQ #2 is excluded and RFQ #4 at the same reputation/due date wins. This is a deterministic local search, not an exhaustive global optimizer; joint exclusions across multiple lead times may still be missed.
- Synthetic tests cover cumulative-prefix constraints across due dates, independence of reputation tiers, existing commitments, the rho=0 unconstrained convention, and low-reserve winning-set exclusion. The Eq. (24) helper test uses synthetic values, not Table 4's inconsistent printed vector.
- The 2026-12-05 owner-confirmed source policy is recorded in `SUPPLIER-MARKET-08-FORMULAS.md`: prose/equations take precedence over conflicting table values; those table values are not regression golden expectations. The source transcription is not modified.

### Source limitation at the pre-fallback checkpoint (historical snapshot)

- Equation (23) is printed with q'_r on the left, but Section 4.7.1 defines q'_r as reserve-adjusted quantity and Section 4.7.2 describes generating q_r^partial. Equation (24) again uses q'_r as the pre-conflict quantity. The report does not resolve whether Equation (23) intentionally re-bounds q'_r or has a notation error. The implementation does not silently change the symbol.
- Conflict-set membership is described through negative available capacity, but the source's printed worked example does not reconcile numerically with the equations. The isolated Eq. (24) helper remains synthetic-tested and is not connected to production allocation.
- The Complete scheduler remains connected, but its exact conflict-set candidate input and residual-capacity construction are not yet source-verified.

### CI status at this checkpoint

- CI run #121 on the initial integration commit failed at rustfmt only; no tests ran.
- CI run #123 passed formatting, Python SDK tests, and baseline generation, then failed workspace tests: 74 passed and 3 failed. Two optimizer expectations were updated to reflect half-even rounding; the final-settlement test was updated for earlier-due priority.
- CI run #126 failed at formatting because of one synthetic Eq. (24) test line; that line was formatted in a later commit. A fresh run for the latest commit is still required. Do not report the new implementation as CI-passing until that run completes.


### Equation (3) actual-capacity clarification (2026-12-05)

- The daily scalar transition in `arithmetic::supplier_capacity` matches Equation (3) with `C^nom=550`; arithmetic tests cover the exact rational mapping for representative draws.
- The source does not define the distribution of `random(-0.05,+0.05)` or how fractional capacity is converted to integer components. Runtime interprets the raw u64 as a uniform draw over that interval and truncates the resulting rational toward zero before applying `max(1, ...)`.
- Table 7 says initial capacity is typically `C^nom ±35%`; it does not specify a distribution. Runtime uses an inclusive uniform integer draw `357..=743`. This and the daily draw stream names are local deterministic choices, not source-proven random semantics.


## Owner-confirmed Rust-version supplement policy (2026-12-05)

The project owner initially selected the current Rust version of `flashingwind/tacscm-rs`—not the 2007 specification—as the supplement source for unresolved contradictions in CMU-ISR-08-117. A later owner decision adds a narrow exception: if the Rust implementation/design/tests do not provide a coherent resolution, import only the minimum necessary detail from upstream v1.1 and label it `fork-derived-fallback`. The current Eq. (22)–(24) implementation below uses that exception.

- Clear 2008 rules remain authoritative.
- When the 2008 report is internally contradictory, inspect current Rust production code, design documentation, and regression tests together.
- A consistent, tested Rust behavior may be adopted as a project-level `rust-supplement`; it must not be described as an official 2008 rule.
- An approximation, an isolated helper, or conflicting code/documentation/test evidence is not sufficient. Such a point remains unresolved until made coherent and tested.
- Older-year specifications are not the default supplement source.

Initial assessment at that checkpoint (superseded for Eq. (22)–(24) by the later implementation update): Eq. (23)'s notation, production conflict-set allocation, and Complete-offer candidate/residual-capacity construction were not resolved by the Rust runtime. The sequential allocation and broad Complete candidate set were documented approximations; the isolated Eq. (24) helper was not called from production. Actual-capacity sampling and down-payment refund behavior are unspecified by the 2008 report rather than contradictory, so they remain outside this narrow supplement decision.


## 2026-12-05 implementation update: production allocation and Complete alternatives

The production path now calls `supplier_market_08::allocate_cumulative_budget_fork_fallback` instead of sequential `maximum_cumulative_quantity` allocation. This removes the accidental dependence on sorted agent/action order when scarce capacity is allocated. The helper maps the already computed 2008 reserve-adjusted q'_r, reputation, due day, and current 2008 cumulative supply-minus-commitment budgets to the fork v1.1 §10.6 feasibility/priority rule. It does not import fork price eligibility, posted prices, capacity equations, rounding, batch semantics, or random tie ranks.

The fallback enforces every cumulative due-date constraint, not merely the current request's due day. A suffix range-add/minimum segment tree updates all affected future budgets. Exact ties use earlier due date then stable RFQ id as a local deterministic implementation tie-break.

For Complete alternatives, the scheduler now receives only the additional completion remainder beyond the already reserved OnDate partial. The agent-facing Complete offer remains the full q'_r. The 2008 reputation-first/equal-tier daily allocation rule remains in place. This is the narrow jointly-feasible alternative clarification authorized by the owner.

Regression coverage now includes a later due-date cumulative bottleneck, reputation weighting, exact-tie stability and input-order independence, a six-agent/two-RFQ-per-agent production integration test with reversed action input order, and Complete-offer remainder reservation.

CI status for the current code commit must be read from the corresponding GitHub Actions run before claiming verification. The first CI attempt on the initial code commit failed at formatting only; later formatting corrections and the Complete remainder fix are included in the current checkpoint.


## 2026-12-05 implementation update: cumulative-budget fallback and Complete remainder

The production on-date allocator now calls `supplier_market_08::allocate_cumulative_budget_fork_fallback` instead of sequential allocation by validated action order. It receives only positive reserve-adjusted requests from the unchanged 2008 price stage. The request quantity maps to q'_r; the due day and reputation are the existing 2008 runtime values; B(t) is the existing cumulative willing supply less existing commitments, floored at zero. A unit is feasible only if every B(t) for t at or after the request due day remains non-negative. The priority score is the fork v1.1 §10.6 exact rational (x_r + 1)/(q'_r * rho_r^3), compared with checked integer cross multiplication.

The helper uses a suffix range-add/minimum segment tree. Exact ties use earlier due day then stable RFQ id as a local deterministic tie-break. The fork's random-rank tie-break, price eligibility, posted-price rules, capacity equations/rounding, batch protocol, and order protocol are excluded. The production behavior is labeled `fork-derived-fallback`, not an official TAC SCM-08 rule. The Equation (24) proportional-reduction helper remains isolated for source-reference testing.

Complete candidates are requests whose on-date allocation is below q'_r because of capacity. The OnDate partial stays reserved at its due date; only q'_r - x_r is scheduled as additional capacity, while the agent-facing Complete offer remains full q'_r. The existing 2008 reputation-first/equal-tier daily scheduler remains in use.

Regression tests cover later due-date cumulative bottlenecks, reputation weighting, exact ties, input-order independence, six agents with two RFQs each in the production path, and Complete-remainder reservation. CI #150 exposed missing test imports and an inferred budget-array length; these were fixed. CI #152 then exposed a rustfmt-only import-layout difference, fixed in the latest code commit. CI #153 is the verification run for that latest code and must be checked before reporting success.


### Allocation performance update (2026-12-05)

The weighted fallback uses an exact-rational BinaryHeap priority queue rather than scanning every request for every unit. Equal next-score candidates are processed as one tie group; a uniquely best candidate is allocated in a batch up to its request limit, the minimum suffix headroom, or the next candidate's score. This preserves the unit-step ordering. A test compares the batched implementation with a unit-step reference on mixed quantities, reputations, and due dates. CI #157 for code HEAD `03e9d6bf55f960643aa8fb26d9bd0e4cf37dbfd0` has passed formatting, Python SDK tests, and frozen baseline generation; workspace tests are still running.


### Explicit mapping to 2008 Equation (7)

Let F(t) be current inventory plus cumulative willing capacity through production day t, less existing commitments due by shipment day t. The runtime's supply(t) - committed(t) is this cumulative free-capacity prefix under its existing due-offset mapping. Equation (7) can be rewritten as C_avl(i) = min over k >= i of F(k): available capacity for a due date is the suffix minimum of the cumulative free-capacity prefixes. The fallback's cumulative-budget feasibility check tests every F(t) from the request's due day onward, so a new allocation cannot make any such suffix minimum negative. The budget clamp B(t) = max(0, F(t)) follows the narrow fork fallback; it does not import the fork's capacity-generation equations or rounding.


The fork's §10.6 score names its request quantity q_r. For this 2008 mapping, that input is q'_r after the unchanged Section 4.7.1 reserve-price adjustment, not the original pre-adjustment RFQ quantity. This preserves the 2008 stage boundary and the 2008 Equation (24) convention of using q'_r in conflict allocation. The same q'_r is the maximum allocation cap.


### Latest verification checkpoint

Latest code HEAD: `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`. CI #169 (`47493734110`) completed successfully: formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all passed. This is code/test verification, not proof of full conformance to the 2008 source.


### Equation (6)–(7) verification update

A synthetic test now cross-checks the production cumulative-budget representation against the direct Equation (7) helper. It uses physical inventory 100, next-day commitment 30, later commitments 20/70/40, and future willing capacities 50/60/70/80. The runtime prefix budgets for due offsets 2–5 are 100/90/120/200; the direct Equation (7) helper returns the same suffix-minimum availability when I is interpreted as divertable inventory 70 after reserving the d+1 commitment. A game-level regression also checks that commitments due d+1 and d+2 both affect a new RFQ due d+2. The source does not explicitly define the d+1 reservation in I, so this remains an implementation mapping. The contradictory worked-example tables are not used as regression goldens.


### Latest capacity-mapping verification checkpoint

Latest code HEAD: `b45f3190f9f7a6d0a86ada6f0e38aa30f0fc9737`. CI #169 (`47493734110`) completed successfully after the Equation (7) fixture horizon correction; formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy all passed.


The fixture horizon is three valid RFQ due offsets (d+2 through d+4): the due-offset supply vector is `[100, 100, 150, 210, 280]`, the cumulative commitment prefixes are `[0, 30, 50, 120, 160]`, and the matching Equation (7) suffix availability is `[90, 90, 120]` for lead-time indices 1–3.


### 2026-12-05 reserve-price selection follow-up

- The fixed-selected-set tier optimizer now has an exhaustive small-integer oracle regression test with an existing commitment and earlier-due tie preference.
- The winning-set selector now evaluates cumulative positive-reserve threshold exclusions individually and in pairs across distinct lead times. A synthetic regression test covers a pair-only improvement that the previous single-group search missed.
- This is an improvement to the deterministic local search, not a proof of global optimality. Three-or-more-lead combinations and unconstrained-RFQ exclusions remain outside the search.
- Code HEAD `2c3d3db6d06599805872e3e6ec861f67bd047b22`; CI #174 (`47512955536`) passed formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy.
