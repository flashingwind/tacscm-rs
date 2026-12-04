# TAC SCM-08 supplier market: indexed-text re-audit (2026-12-04)

- Primary document: John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008, 26 pages.
- Official source PDF: http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf
- Original evidence in this audit: searchable text extracted from the 2008 report. A later user-provided screenshot shows page 10 of the PDF and has been used to verify Equations (12)–(14).
- This audit retains the indexed-text findings and earlier implementation snapshots. Its equation-transcription caution is superseded for Equations (12)–(14) by the page-image check recorded below.

## Confirmed from the indexed 2008 text

### Supplier pricing and winning-RFQ stage (Sections 4.6–4.7.1)

1. The price for an RFQ due on day d+i+1 is based on the projected availability C'_{d,i}^{avl}, current actual capacity C_d^{ac}, lead time i, component base price, and discount factor: P'_{d,i} = P_c^{base}(1 - delta C'_{d,i}^{avl}/(i C_d^{ac})). The standard discount factor is 0.5.
2. Price availability is split into prior and post terms. The text explicitly says that pricing uses projected actual capacity, not expected capacity; existing inventory is applied to existing demand, and all RFQs being priced are assumed to become commitments.
3. The RFQ set is processed from highest reputation to lowest. RFQs with equal reputation are considered together. Prices for the same reputation and due date are equal, and lower-reputation demand does not affect the prices set for a higher-reputation tier.
4. Pricing cannot be solved RFQ-by-RFQ because the price formula depends on both prior and future demand. For each reputation tier, the supplier jointly chooses reduced quantities q'_r to maximize sum(q'_r), subject to q'_r <= q_r and the reserve-price constraint P_{d,i_r} <= rho_r.
5. For the pricing calculation at reputation threshold rep, the future RFQ quantity C^{rfq}_{d,j} is the sum of q'_r due on day d+j+1 from agents whose reputation is at least rep. This means higher-reputation tiers already processed remain in the demand projection for lower tiers.
6. The specification says that capacity constraints are ignored during the price-setting stage; capacity is handled in the subsequent offer-allocation stages. Thus reserve-price quantity reduction and capacity shortage are distinct causes of a partial offer.

### Partial offers (Section 4.7.2)

1. After the reserve-price stage, the supplier checks the availability constraint for every future day g in [d+1, E].
2. If capacity is insufficient, it identifies conflict sets and computes the excess demand C_conflict. The worked example identifies RFQs 8, 3, 6, and 1 as one conflict set with excess 1,026 units.
3. The conflict-set reduction is proportional to q'_r / reputation_r^m, with m=3.0 in the standard game. The published example yields partial quantities 100, 958, 1,660, and 876 for RFQs 8, 3, 6, and 1 respectively.
4. The text also requires reducing an individually impossible request to physically producible capacity before distributing a shared shortage. The indexed equation's superscripts are not reliable enough to freeze the exact capacity term without checking the PDF page image.
5. The 2008 text says conflict sets can be identified from negative availability on day d+1. The exact general procedure for partitioning multiple overlapping shortages still needs to be turned into explicit golden tests, rather than inferred only from the single worked example.

### Earliest-complete offers (Section 4.7.3)

1. Only conflict-set RFQs caused by capacity shortage are candidates for an earliest-complete offer. An RFQ whose quantity was reduced solely to meet its reserve price does not receive an earliest-complete offer.
2. Process candidate RFQs in descending reputation order. Allocate remaining daily available capacity to complete the full reduced request and set its earliest completion date.
3. RFQs tied on reputation share equally the capacity available on each day while requests remain unsatisfied. The text notes this usually gives smaller requests earlier completion dates.
4. The worked example gives RFQ 1 an earliest-complete date of day 20 and RFQs 3, 6, and 8 a date of day 21.

## Runtime comparison at the initial audit snapshot (before the 2026-12-04 integration)

- `server/crates/engine-core/src/game.rs::clear_supplier_rfqs` still prices each RFQ with `historical_supplier_price(base, supply, committed, batch_requested_quantity, reputation)`.
- It then admits requests by checking the reserve price against that approximation and allocates offers sequentially using `maximum_cumulative_quantity` and a shared shadow array.
- Alternative/earliest offers are currently searched with an empty shadow per request. This is not the tier-wise shared-capacity algorithm described above.
- `server/crates/engine-core/src/supplier_market_08.rs` contains isolated helpers for the Eq. (10) price expression, candidate Eq. (11)–(14) availability, Eq. (24) conflict allocation, and earliest-complete scheduling. The Eq. (11)–(14) candidate remains explicitly provisional; neither allocation helper is connected to `clear_supplier_rfqs`.
- The conflict allocator reproduces the worked example's four partial quantities. Its largest-remainder tie fallback (earlier due date, then input order) is not stated by the indexed specification and must remain marked provisional.

## Earlier screenshot-only evidence checkpoint (historical; superseded)

At this checkpoint, the available evidence consisted of user-provided screenshots:

- The page 10 image verified the layout, terms, and summation bounds of Equations (12)–(14).
- Screenshots of pages 11–14 verified Equation (23), Equation (24), and Tables 1–4, including intermediate columns and row ordering. Equation (23) uses cumulative free capacity (C^{fr}_{d,j}), not actual capacity (C^{ac}_{d,j}).
- The source-backed intermediate values had not yet been implemented as Rust regression tests.

**Superseding verification:** the complete original PDF was subsequently attached, rendered and inspected across all 26 pages. Equations (1)–(27) and Tables 1–7 were visually checked against the original page images. The PDF SHA-256 is `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`; the official CMU report archive is the authority. The current Markdown transcription is maintained in the private `flashingwind/surimi-scm` repository at `original-specifications/tac-scm-08-source-transcription.md`. See the final verification section below.

This closes the source-transcription evidence gate, not the implementation gate. Do not wire `candidate_price_available_capacity` or `offer_price` into production `clear_supplier_rfqs` until the runtime algorithm and the worked-example intermediate values have regression tests.

## Acquisition lead (historical; superseded)

At the time of the initial audit, availability of CMU-ISR-08-117 through the CMU library catalog had not been confirmed. This was only a retrieval lead; it is not the current source status. The official CMU report PDF has since been inspected as described above.

- CMU technical report search guidance: https://guides.library.cmu.edu/infosys/reports
- CMU library catalog: https://www.library.cmu.edu/find

## Decision

No author decision was made. This is an evidence/audit note only. It does not change the TAC SCM-08 scope, the independent `tacscm-rs` repository, or any decision-register entry.


## Runtime mismatches at the pre-integration snapshot (subsequently partly fixed)

The current `clear_supplier_rfqs` flow has two additional conformance gaps beyond the approximation of the price and allocator:

- Each alternative/earliest-complete candidate is tested independently with an empty shadow allocation. There is no shared reservation across candidate alternatives, so two or more such offers can each be judged feasible against the same capacity.
- The resulting `SupplierOfferKind::Complete` is created with the original `rfq.quantity`, not a retained reserve-price-adjusted `q'_r`. The runtime does not currently retain the joint price-stage quantity decision because it does not implement the tier solver.
- The offer-exposure calculation uses `rfq.quantity / 5` (20% of the original RFQ) rather than 20% of the reserve-price-adjusted quantity `q'_r` described in the specification's reputation/offer-exposure rule.
- The runtime therefore cannot distinguish an RFQ reduced solely by its reserve-price limit from one reduced by a supplier-capacity conflict. The specification explicitly excludes reserve-price-only reductions from the earliest-complete stage.

These are code-inspection findings against the indexed-text algorithm, not claims that a verified original server has been executed. They should become regression cases when the PDF-backed formula transcription is complete.

## Further indexed extraction obtained later on 2026-12-04

A second search extraction returned substantially more of the report, including the OCR-rendered text for Equations (10)–(14), the surrounding explanation, Table 7 settings, and the change note in Appendix A. At the time, it did not remove the visual-verification gap. The page-10 screenshot resolves Equations (12)–(14); later screenshots of pages 11–14 resolve Equations (23)–(24) and Tables 1–4.

The indexed text explicitly states:

- Section 4.5: `quantityOffered_r` for an RFQ that cannot satisfy its reserve price is the reduced `q'_r`. For reputation exposure, use the greatest of the partial-offer quantity, quantity actually ordered when earliest-complete is accepted, or 20% of the possibly reduced `q'_r`.
- Section 4.6: the price uses projected actual capacity, not expected capacity; price availability is split into prior and post terms; the post term is non-positive; remaining inventory after the prior interval is defined by Equation (14).
- Section 4.7.1: the objective is `sum(q'_r * P_{d,i_r})`, approximated by maximizing `sum(q'_r)`, subject to `q'_r <= q_r` and the reserve-price constraint. Same-reputation RFQs are processed together; lower-reputation RFQs do not affect prices for higher-reputation tiers.
- Section 4.7.2: the offer allocation uses the subsequent capacity check, not the price stage. The 2008 document says existing supply capacity remains non-negative by adjusting shipment dates as actual capacity changes, and discusses overbooking/negative availability for the RFQ offer calculation.
- Section 4.7.3: when the reserve-price constraint alone causes a reduction, no earliest-complete offer should be generated for that RFQ.
- Appendix A: no technical changes from 2007 to 2008, but several formulas in Section 4 were corrected; an earlier version had incorrect summation indices (the report cites Equation 7 as an example). This is another reason not to substitute an earlier PDF or formula transcription for the 2008 source.

### Equation transcription caution

The indexed text alone did not preserve enough layout to distinguish whether the inventory-shortfall term was applied once or per production-day summand. The user-provided screenshot of PDF page 10 resolves this for Equations (12)–(14): the RFQ-quantity sum is subtracted directly, and the `min(0, inventory - committed quantity)` term is added once. The corrected equations are recorded in `SUPPLIER-MARKET-08-FORMULAS.md`. This check does not resolve Equation (23) or validate the Rust helper's arithmetic, rounding, or runtime integration.

The same extraction confirms standard values in Table 7: E=220 days; supplier nominal capacity 550 components/day; initial actual capacity C_nom ±35%; discount factor delta=0.5; down payment 10%; acceptable purchase ratios 0.75 (single-source) and 0.45 (two-source); initial reputation endowment 2,000; daily recovery 100; short horizon 20 days; willingness reduction z=0.5% per day; conflict allocation exponent m=3.0.

## Worked-example distinction: request quantity, reserve-adjusted quantity, capacity partial quantity

The fuller indexed extraction exposes an important three-stage distinction that must be represented explicitly in the future runtime:

- `q_r`: quantity requested in the original RFQ.
- `q'_r`: quantity remaining after the joint reserve-price optimization in Section 4.7.1.
- `q_r^partial`: on-date partial-offer quantity after the capacity/conflict-set stage in Section 4.7.2.

The published example demonstrates why these are not interchangeable. At day d=16, the indexed Table 2 contains RFQs #1–#9; after reserve-price optimization, the 2008 text reports #8 at q'=120 (requested 1,000) and #7 at q'=520 (requested 600). The later conflict-set partial allocation includes RFQ #8 at 100, alongside RFQs #3, #6 and #1 at 958, 1,660 and 876. Thus RFQ #8 has a capacity-reduced partial offer of 100 and an earliest-complete offer for the reserve-adjusted amount 120. RFQ #7 has q'=520 due to its reserve-price constraint and gets no earliest-complete offer because there is no further capacity-shortage reduction.

At the time of this earlier snapshot, the runtime collapsed q_r, q'_r, and q_r^partial into `rfq.quantity` and the allocator's `quantity`. The later `SupplierRfqQuantityStages` integration separates these values structurally and uses q'_r for Complete quantity and reputation exposure. However, the production price optimizer still does not calculate reduced q'_r: currently eligible RFQs continue to use the temporary assumption q'_r=q_r, so the RFQ #8/#7 reserve-price examples are not yet reproduced end to end.

The indexed Table 2/3 values are transcribed for audit and test-design purposes, not yet promoted as visually verified golden fixtures. The supplied screenshot covers page 10, not the tables' pages; their intermediate columns and row ordering remain unchecked.


## Page-image verification update (2026-12-04; user-provided screenshots)

- Page 11–12 image: visually checked Table 1 (existing commitments), Table 2 (agent RFQs), and the surrounding example setup.
- Page 13 image: visually checked Table 3 (final price setting), its intermediate columns, and Equation (22).
- Page 14 image: visually checked Table 4 (allocation data), Equation (23), and Equation (24).
- Equation (23) reads \\(\\forall r\\in R_{rep},\\ q'_r\\leq\\sum_{j=1}^{i_r}C^{fr}_{d,j}\\). The superscript is fr, denoting free capacity. The previous audit wording that the capacity term was still visually uncertain is superseded.
- Equation (24) subtracts the conflict excess in proportion to q'_r(1/rep_r^m), normalized by the sum of those weights over R_conflict. Standard m=3.0.
- Tables 1–4 and the equations are reflected in the source transcription and formula comparison. This is document-level visual verification only; no Rust code or golden tests were changed or run in this update.
- Evidence consists of two user-uploaded screenshots, not an independently acquired PDF binary. Verification is limited to the visible portions of printed pages 11–14.


## Final source-transcription verification (2026-12-04)

The earlier notes above are historical snapshots and describe the evidence available at those earlier checkpoints. They are superseded for transcription status by the later full-PDF check:

- The original CMU-ISR-08-117 PDF was attached to the conversation, rendered to images across all 26 PDF pages, and inspected page by page. The report body is printed pages 1–22; the PDF also contains four front-matter pages.
- Equations (1)–(27) and Tables 1–7 in the Markdown transcription were visually checked against the corresponding original page images. The worked-example table layouts and intermediate values were included in the check.
- The source PDF SHA-256 is `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`.
- This verifies the Markdown transcription only. It does not establish that the Rust runtime implements the equations or worked example.
- The transcription is now maintained in the private repository at [`original-specifications/tac-scm-08-source-transcription.md`](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md). The former public-repository path is obsolete.
