# TAC SCM-08 supplier market: indexed-text re-audit (2026-12-04)

- Primary document: John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008, 26 pages.
- Public indexed copy: https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition
- Evidence type: searchable text extracted from the listed PDF by web search. The page itself could not be opened by the current retrieval interface. No PDF bytes, checksum, or page-image verification were obtained in this pass.
- Use this note to refine the implementation plan, not to certify the transcription of equations (12)–(14) or the OCR-rendered subscripts as executable truth.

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

## Remaining evidence gate

- Obtain the actual May 2008 PDF or a dependable mirror, record its retrieval URL, size and SHA-256, and visually inspect the pages containing Sections 4.6–4.7 and Tables 1–4.
- Confirm equation (12)'s inventory/commitment term, equation (13)'s future summation bounds, equation (14)'s definition of post-prior inventory, and the superscript/index of the individual-capacity bound in equation (23).
- Confirm the intermediate columns and row ordering of Tables 1–4 from page images before promoting the worked-example figures into executable golden fixtures.
- Until that check is complete, do not wire `candidate_price_available_capacity` or `offer_price` into production `clear_supplier_rfqs`. Build only source-independent scaffolding and tests whose behavior is unambiguous from the text.

## Acquisition lead

CMU Libraries states that its technical-report collection includes more than 70,000 reports, that technical reports are searchable in the CMU library catalog by title with Material Type filtered to TECH-RPT, and that many are held offsite and requestable. This is a viable institutional retrieval route for CMU-ISR-08-117; availability of this specific item has not been confirmed.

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

A second search extraction returned substantially more of the report, including the complete OCR-rendered text for Equations (10)–(14), the surrounding explanation, Table 7 settings, and the change note in Appendix A. This improves textual inspection but does not remove the visual-verification gate.

The indexed text explicitly states:

- Section 4.5: `quantityOffered_r` for an RFQ that cannot satisfy its reserve price is the reduced `q'_r`. For reputation exposure, use the greatest of the partial-offer quantity, quantity actually ordered when earliest-complete is accepted, or 20% of the possibly reduced `q'_r`.
- Section 4.6: the price uses projected actual capacity, not expected capacity; price availability is split into prior and post terms; the post term is non-positive; remaining inventory after the prior interval is defined by Equation (14).
- Section 4.7.1: the objective is `sum(q'_r * P_{d,i_r})`, approximated by maximizing `sum(q'_r)`, subject to `q'_r <= q_r` and the reserve-price constraint. Same-reputation RFQs are processed together; lower-reputation RFQs do not affect prices for higher-reputation tiers.
- Section 4.7.2: the offer allocation uses the subsequent capacity check, not the price stage. The 2008 document says existing supply capacity remains non-negative by adjusting shipment dates as actual capacity changes, and discusses overbooking/negative availability for the RFQ offer calculation.
- Section 4.7.3: when the reserve-price constraint alone causes a reduction, no earliest-complete offer should be generated for that RFQ.
- Appendix A: no technical changes from 2007 to 2008, but several formulas in Section 4 were corrected; an earlier version had incorrect summation indices (the report cites Equation 7 as an example). This is another reason not to substitute an earlier PDF or formula transcription for the 2008 source.

### Equation transcription caution

The indexed text contains OCR-rendered forms of Equations (12)–(14), but the nesting of `min`, summation indices, and the superscripted commitment term is flattened in the text extraction. In particular, it is not safe to infer whether the candidate Rust helper's inventory-shortfall term is applied once or per production-day summand from this flattened extraction. Do not change the provisional arithmetic helper based on the OCR rendering alone.

The same extraction confirms standard values in Table 7: E=220 days; supplier nominal capacity 550 components/day; initial actual capacity C_nom ±35%; discount factor delta=0.5; down payment 10%; acceptable purchase ratios 0.75 (single-source) and 0.45 (two-source); initial reputation endowment 2,000; daily recovery 100; short horizon 20 days; willingness reduction z=0.5% per day; conflict allocation exponent m=3.0.

## Worked-example distinction: request quantity, reserve-adjusted quantity, capacity partial quantity

The fuller indexed extraction exposes an important three-stage distinction that must be represented explicitly in the future runtime:

- `q_r`: quantity requested in the original RFQ.
- `q'_r`: quantity remaining after the joint reserve-price optimization in Section 4.7.1.
- `q_r^partial`: on-date partial-offer quantity after the capacity/conflict-set stage in Section 4.7.2.

The published example demonstrates why these are not interchangeable. At day d=16, the indexed Table 2 contains RFQs #1–#9; after reserve-price optimization, the 2008 text reports #8 at q'=120 (requested 1,000) and #7 at q'=520 (requested 600). The later conflict-set partial allocation includes RFQ #8 at 100, alongside RFQs #3, #6 and #1 at 958, 1,660 and 876. Thus RFQ #8 has a capacity-reduced partial offer of 100 and an earliest-complete offer for the reserve-adjusted amount 120. RFQ #7 has q'=520 due to its reserve-price constraint and gets no earliest-complete offer because there is no further capacity-shortage reduction.

At the time of this earlier snapshot, the runtime collapsed q_r, q'_r, and q_r^partial into `rfq.quantity` and the allocator's `quantity`. The later `SupplierRfqQuantityStages` integration separates these values structurally and uses q'_r for Complete quantity and reputation exposure. However, the production price optimizer still does not calculate reduced q'_r: currently eligible RFQs continue to use the temporary assumption q'_r=q_r, so the RFQ #8/#7 reserve-price examples are not yet reproduced end to end.

The indexed Table 2/3 values are transcribed for audit and test-design purposes, not yet promoted as visually verified golden fixtures. The source page was still not directly retrievable and no source PDF page screenshot was available.

## Additional Academia attachment lead (2026-12-04)

The public Academia profile for co-author Norman Sadeh lists the exact 2008 report as a paper and exposes a Download link. The profile entry explicitly identifies the report as the 2008 TAC SCM specification and says the 2008 document corrects some Section 4 formulas relative to 2007.

- Author profile listing: https://independent.academia.edu/NormanSadeh (paper entry: The Supply Chain Management Game for the 2008 Trading Agent Competition).
- Download href exposed by the profile page: https://www.academia.edu/attachments/120306373/download_file?s=profile
- Retrieval status: the browser's click/open service returned an internal retrieval error for this attachment URL. No PDF bytes or checksum were obtained. Retain as an acquisition lead, not as evidence of a successful download.

## Clarification from the fuller 2008 indexed passage on offer types and reputation exposure

A later search extraction of the 2008 paper's Section 4.2 and Section 4.5 makes the intended distinctions explicit:

- A partial offer relaxes quantity because the supplier can deliver only part of the requested quantity on the RFQ's due date. It is distinct from the reduced offer quantity `q'_r` caused by the reserve-price constraint.
- An earliest-complete offer relaxes the due date and offers the entire reserve-adjusted quantity `q'_r`; it is generated only when the reserve price permits it and capacity cannot satisfy that quantity on the requested due date.
- For reputation impact, `quantityOffered_r` is the maximum of (1) the quantity in the capacity partial offer, (2) the quantity actually ordered if the agent accepts the earliest-complete offer, and (3) 20% of the possibly reserve-adjusted `q'_r`.
- An agent cannot successfully order both partial and earliest-complete alternatives for the same RFQ; only the earlier order is considered.

This means a future runtime model needs at least the original request `q_r`, reserve-adjusted `q'_r`, capacity partial offer quantity (if any), and actual accepted order quantity (if the agent chooses earliest-complete). The new `SupplierRfqQuantityStages` type currently models only the first three and earliest-complete eligibility; it does not yet implement the reputation-exposure calculation or order acceptance semantics.

Searchable source extraction: https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition (indexed passage includes Sections 4.2, 4.5 and Tables 1–7). The full PDF is still not directly retrievable in this environment; exact symbols and equation layout remain subject to the existing visual-verification gate.

## Similarity trap: the accessible CiteseerX PDF is the 2006 specification, not the 2008 one

A search for the report title surfaced a CiteseerX PDF titled *The Supply Chain Management Game for the 2006 Trading Agent Competition*, November 2005, report CMU-ISRI-05-132. It is not CMU-ISR-08-117 and must not be used as the TAC SCM-08 source. Its formulas and examples are not a substitute, even where the section names are similar.

- 2006 PDF locator: https://citeseerx.ist.psu.edu/document?doi=dd14827df45bb279506f81f850ffaf5d96bb0dc6&repid=rep1&type=pdf
- The PDF text itself identifies 2006/CMU-ISRI-05-132; its screenshot retrieval was unavailable in this pass. This reference is recorded only to prevent accidental substitution.

## Implementation checkpoint: explicit RFQ quantity-stage model (CI pending)

Added `SupplierRfqQuantityStages` in `server/crates/engine-core/src/supplier_market_08.rs`.

- Fields: `requested` (`q_r`), `reserve_adjusted` (`q'_r`), and optional `capacity_partial` (the on-date quantity after capacity shortage).
- `earliest_complete_quantity()` rejects impossible stage orderings and returns `q'_r` only if the capacity partial is strictly smaller than `q'_r`. Reserve-price-only reduction does not qualify.
- Regression tests encode the indexed example RFQ #8 (1000 → 120 → 100, earliest-complete 120) and RFQ #7 (600 → 520 reserve-price-only, no earliest-complete), plus invalid quantity ordering.
- `SupplierMarket08Error::InvalidQuantityStages` is mapped to the existing `GameError::ConfigurationInvalid("supplier RFQ quantity stages")` conversion.
- Code commits: `f032b9b22a60d5196f786824fe2b230196103a27` (model/tests), `ca14b66dee29497c6f13c707c658bca45e725cde` (final rustfmt wrapping), `3fdbd39df4eb7a857515abecad8094179a0928d3` (error mapping). Intermediate commits `d614d53d645f2f114edf344735a0ddf4f8b47a01` and `99c0badb8679d7cc407a12420e2edc2adfed977c` are formatting-only.
- CI run #94 (`47250076437`) is checking code commit `3fdbd39df4eb7a857515abecad8094179a0928d3`; it was still in progress at this checkpoint. CI #93 had compiled until the new error enum variant was found missing from the `GameError` conversion; #94 includes that mapping.

Scope note: this is isolated domain scaffolding and regression coverage only. It is not connected to the production supplier RFQ path, does not implement the 20% reputation exposure rule, and does not implement joint reserve-price tier pricing, conflict-set allocation, or earliest-complete scheduling. No runtime behavior change is claimed until the full pipeline is integrated and tested.

## Historical runtime checkpoint — quantity stages and reputation exposure (before shared Complete scheduling)

The quantity-stage model is now used by `clear_supplier_rfqs` for the currently supported full-quantity price-eligible path:

- The current approximation treats `q'_r = q_r` for RFQs whose posted on-date price passes the reserve price. A failed reserve-price check is not considered a capacity partial and cannot receive an earliest-complete alternative in this path.
- For an eligible RFQ, the allocated on-date quantity becomes `q_r^partial` when below q'. The stage model determines whether a complete alternative is eligible and supplies the quantity for that alternative.
- Complete alternatives now use the stage's reserve-adjusted quantity rather than reaching directly for the original request field. At this point those values are equal for accepted full-quantity requests; this is a structural safeguard for the future tier optimizer, not implementation of q'_r reduction.
- Reputation exposure is computed by the stage model as `max(q_r^partial, accepted_complete_quantity, floor(q'_r/5))`. At offer creation the accepted-complete term is absent; the existing expiry path raises exposure to the actual accepted Complete order quantity when one exists.
- Added unit tests for RFQ #8 (exposure 100 before Complete acceptance, 120 if the 120-unit Complete offer is accepted) and RFQ #7 (20% of q'=520 gives 104), plus invalid accepted quantity. Added runtime assertions to the existing partial/complete offer integration test.
- Code commits: exposure helper/tests `4cc59b5d79b45508e24f88f334975fd630cc7c35`; runtime quantity-stage wiring `3dc87278276ff83714e2d716c69ee3a86c55ff2a`; runtime exposure assertions `b31f87db27ef7bcbed1e0bbd0573908fef20c8a8`.
- CI #95 was superseded/cancelled after the subsequent push; CI #96 was likewise cancelled by #97. CI #97 (`47267404890`, head `b31f87db27ef7bcbed1e0bbd0573908fef20c8a8`) was queued/running at the time of this update. Do not call the runtime wiring verified until #97 succeeds.

Remaining limitation: q'_r is not yet reduced by a joint reserve-price optimizer. The algorithm still uses historical approximate prices, sequential on-date allocation, and independent empty-shadow searches for Complete alternatives. Therefore this checkpoint does not establish supplier-market conformance.
## Version discrimination: two similar CiteseerX PDFs are older specifications

Two search results surfaced CiteseerX PDFs with nearly identical titles and supplier-market sections. Their first pages identify them as older reports, so neither is the TAC SCM-08 source:

- DOI `e645eff2a7b3c1c7debca78fb812cd5bccbd05bc`: *The Supply Chain Management Game for the 2005 Trading Agent Competition*, December 2004, report CMU-ISRI-04-139. The opened PDF first page confirms the year and report number. Its worked example has q'_8=940 and a different partial-allocation formula/example; it must not be used as the 2008 specification.
- DOI `dd14827df45bb279506f81f850ffaf5d96bb0dc`: *The Supply Chain Management Game for the 2006 Trading Agent Competition*, November 2005, report CMU-ISRI-05-132. Also not the 2008 source.
- The matching 2008 document remains the Academia entry `https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition`, which identifies May 2008 and CMU-ISR-08-117. Its indexed text gives q'_8=120, q'_7=520, conflict excess 1,026, and partial quantities for RFQs #8/#3/#6/#1 of 100/958/1,660/876. The indexed 2008 Eq. (24) allocation weight is q'_r / reputation_r^m with m=3.0.

Do not infer 2008 formulas from the 2005/2006 PDFs, even where notation and section organization are similar. The 2008 PDF itself still has not been obtained as bytes or visually inspected; indexed text supports the algorithm outline and worked example but does not close the page-image verification gate for Eq. (12)–(14).
## Earlier explicit earliest-complete pricing gap (fixed by the later shared-scheduler change)

The indexed 2008 Section 4.7.3 passage states that an earliest-complete offer uses the same unit price as its corresponding on-date partial offer. At the time this mismatch was first recorded, `clear_supplier_rfqs` recalculated `historical_supplier_price` for each later candidate due day. The shared-scheduler change subsequently removed that behavior: Complete offers now carry the original posted OnDate price. CI #102 adds a direct equality assertion for this rule.

Source: 2008 CMU-ISR-08-117 Academia indexed text, Section 4.7.3; the PDF itself remains unavailable for visual verification.
> **Snapshot note:** The sections above titled “initial audit snapshot”, “pre-integration snapshot”, and “historical runtime checkpoint” preserve findings from earlier code states. They are not descriptions of the current branch where explicitly superseded below.

## Shared earliest-complete runtime scheduler checkpoint (CI #102 passed)

**Reservation caveat:** the helper contract says callers reserve existing orders and non-conflict partial offers before calling the shared scheduler. The current runtime instead passes `shadow`, which contains all on-date allocations, while its candidates are all capacity-partial RFQs rather than a source-derived conflict set. It is not yet established whether subtracting those candidate partial offers is correct; this is an explicit open conformance question, not a verified interpretation of Section 4.7.3.

- `clear_supplier_rfqs` now gathers all eligible capacity-partial RFQs, builds shared residual daily capacity after existing commitments and on-date allocations, and calls `earliest_complete_days` once for the whole candidate set.
- The scheduler prioritizes reputation tiers and shares each day's capacity equally among equal-reputation requests. This removes the previous bug where each Complete alternative was tested independently against an empty shadow and could reuse the same capacity.
- Complete offers now use the same unit price as their corresponding on-date offer, per Section 4.7.3. The old runtime recalculated a later-date historical price; that behavior has been removed.
- Residual daily capacity is derived from suffix minima of cumulative budgets after subtracting all on-date allocations. Helper unit test verifies `[6,0,3,5]` residual buckets for a small cumulative-budget example.
- Commits: `4a2ac91dca3861e571419a5f6827600b05bbf0ca`, `62db5251b0ea0a300dcdf3ca00164120e2c8b8c3`, `424ce7ee130db4167d7b9870a2d66fb01b400f5c`. CI #101 (`47268207744`) completed successfully: formatting, baseline generation, all workspace tests (73 + 1 + 15 + 16), and Clippy passed.
- Follow-up test commit `86476f73f04c6232fe9aceb02d4835239213337a` adds an explicit assertion that the Complete offer's unit price equals its OnDate counterpart. CI #102 (`47278036085`) passed format, baseline generation, all workspace tests, and Clippy.
- Remaining: exact conflict-set detection and Equation (24) partial allocation are still not wired into runtime; on-date allocation remains sequential. Reserve-price q'_r optimization is still not integrated, so eligible requests currently use q'_r=q_r. The shared Complete scheduler is a partial conformance improvement, not a full supplier-market implementation.