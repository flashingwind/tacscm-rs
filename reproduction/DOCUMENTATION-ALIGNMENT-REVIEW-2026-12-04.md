# TAC SCM-08 repository document alignment review

- Review date: 2026-12-04
- Repository: `flashingwind/tacscm-rs`
- Branch: `main`
- Review-start HEAD: `6598f145458944a31b8eeeed5929c8ef1ecc251d`
- Primary authority: John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008.
- Official PDF: http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf
- PDF SHA-256 recorded by the source-verification work: `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`
- Working transcription: private `flashingwind/surimi-scm` repository, `original-specifications/tac-scm-08-source-transcription.md`.

## Scope and method

The recursive Git tree contained 225 entries and 71 text/document-like files. Thirty-five files under `.agents/skills/yomiyasu/` are Yomiyasu writing-tool resources, not TAC SCM material, and were excluded. The remaining 36 project documents and text manifests were inventoried and classified below.

The review distinguishes:
- normative TAC SCM-08 rules and tournament parameters;
- implementation and conformance descriptions;
- local runner, SDK and evaluation-tournament procedures;
- legacy house-agent descriptions for the former 2026 challenge profile;
- historical audit checkpoints that describe an earlier state.

A statement that is not in CMU-ISR-08-117 is not automatically an inconsistency: local adapter behavior and agent strategies are classified as outside the source's scope. No repository document was treated as proof that the author reviewed or approved it, and no author-confirmed game-rule decision was inferred from document wording. This review makes no new game-rule decision.

## Corrections made

### Confirmed source/document mismatches or misleading statements

1. **`rules/RULES.md`, Section 4.4, stage 1 (Section 4.7.1).** The earlier text said price and quantity selection was subject to both reserve-price and capacity constraints. The source explicitly disregards capacity constraints while setting prices; only the reserve-price constraint is applied in this stage. Capacity is handled in the following stages. Corrected.
2. **`rules/RULES.md`, supplier RFQ rules (Section 4.2).** Added omitted source details: reserve price zero means unconstrained; a zero-quantity RFQ is a price probe and cannot be ordered; RFQs due fewer than two days ahead or beyond game end are not considered; reserve-price reductions and zero adjusted quantity are distinguished from capacity-driven partial offers; the two amended-offer types and their eligibility are described. Corrected for completeness.
3. **`rules/RULES.md`, partial-offer stage (Section 4.7.2).** Added the individual physical-feasibility cap in Equation (23), using cumulative free capacity through the RFQ lead-time index before conflict-set excess is distributed. Corrected for completeness.
4. **`rules/RULES.md`, customer fulfillment (Section 5.3).** Added the five-day penalty accrual, cancellation after the fifth day, and the remaining penalty charged to pending orders at game end. Corrected for completeness.
5. **`reproduction/SUPPLIER-MARKET-08-FORMULAS.md`.** The Section 4.7 formula summary skipped Equations (15)–(21). Added their expressions and the explicit distinction between the overall capacity constraint and the Section 4.7.1 procedure that deliberately disregards capacity.
6. **`reproduction/SUPPLIER-MARKET-08-FORMULAS.md`, current code mapping.** The text incorrectly said the earliest-complete scheduler remained isolated. Current `game.rs::clear_supplier_rfqs` calls the shared `residual_daily_capacity` / `earliest_complete_days` scheduler. Updated the mapping. The Eq. (24) conflict-allocation helper remains isolated; exact conflict-set detection and residual-capacity construction are still unresolved. Also clarified that reputation exposure is wired, but runtime still provisionally assumes `q'_r=q_r` until the joint reserve-price optimizer exists.
7. **`sdk/PROTOCOL.md` and `sdk/README.md`.** A 2 MiB local action-frame limit was incorrectly attributed to “the rules”. CMU-ISR-08-117 does not specify that byte limit. Both documents now identify it as a local runner limit.
8. **`reproduction/TAC-SCM-08-GAP-AUDIT.md`.** Corrected the primary report's author list to include John Collins and put the authors in the report's order. The Academia page is now explicitly described as a discovery-only mirror, not the authority. Added the later full-PDF verification status and official CMU archive as authority.
9. **`reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`.** The earlier screenshot-only evidence checkpoint still said the complete PDF had not been acquired, despite a later full-PDF check in the same document. Relabeled that material as a historical, superseded checkpoint and stated the subsequent full-PDF verification and current transcription location.
10. **`README.md`.** Replaced the overbroad statement that the engine conforms to no specification with the accurate status: some TAC SCM-08 rules are implemented, but full conformance has not been established. Corrected a duplicated-character typo and clarified that finance/storage work is still subject to verification.
11. **`reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`.** Made the Section 4.7.1 capacity-disregard rule explicit in the implementation sequence.
12. **`AGENTS.md`.** Clarified that repository documents and assistant summaries do not establish author confirmation or author decisions. Only a directly verifiable explicit author statement/instruction can support that attribution.

## Source alignment results

### Normative game rules and parameters

- `rules/RULES.md`: the summarized game model, agent daily tasks, factory timing, supplier model, reputation, pricing stages, customer bidding, products/BOM, component catalog and market reports were checked against CMU-ISR-08-117. The confirmed gaps above were corrected. The supplier-market stage order now follows Sections 4.2 and 4.7.1–4.7.3.
- `rules/PROFILE.md`: the listed standard values were checked against Table 7, including 220 days, 15-second TAC days, six manufacturers, eight suppliers, 2,000 factory cycles/day, 550 nominal supplier capacity, ±35% initial supplier capacity, δ=0.5, RFQ limit, reputation parameters, customer-demand ranges, interest/storage ranges and 20-day market reports. No confirmed value mismatch was found.
- `rules/README.md`: source hierarchy and the separation of normative rules from local implementation details are consistent.
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`: equations and worked-example data are organized against the 2008 source. Equations (15)–(21) were added in this review; the transcription's recorded full-PDF visual verification covers Equations (1)–(27) and Tables 1–7. This verifies the transcription, not the runtime.
- Product/BOM and component-catalog values summarized in `rules/RULES.md` match Tables 5 and 6. Customer-demand equations (25)–(27) and Table 7 values are represented in `rules/PROFILE.md`.

### Implementation and historical audit documents

- `reproduction/BASELINE.md`: initial-fork facts and later CI checkpoints are historical snapshots. Its earlier statement that the original PDF had not been obtained is explicitly superseded by the later full-PDF verification section.
- `reproduction/ENGINE-RESET-TAC-SCM-08.md`: describes the removal of the former 2026 runtime paths and the remaining gaps; it does not claim full conformance.
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`: describes the intended source algorithm separately from current runtime wiring. The implementation-status caveats remain applicable.
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`: earlier indexed-text and screenshot-only checkpoints are explicitly historical/superseded; the later full-PDF transcription check is the current evidence status.
- `reproduction/TAC-SCM-08-GAP-AUDIT.md`: explicitly records the pre-reset upstream v1.1 baseline. Its 2026-profile statements and compatibility table are historical, not claims about current runtime behavior.
- `SESSION-HANDOFF-2026-12-04.md`: chronological work log. Earlier paths, repository states and pending items are retained as historical checkpoints; they must not override later dated entries or the current files.

### Documents intentionally outside the 2008 game-rule comparison

These files describe local tools, benchmark agents or local evaluation policy. They are part of the TAC SCM repository but do not purport to restate CMU-ISR-08-117 game rules:

- Local process/transport/SDK: `rules/TIMING.md`, `runner/README.md`, `server/README.md`, `sdk/PROTOCOL.md`, `sdk/README.md`.
- Local evaluation tournament, not the official TAC SCM-08 tournament format: `tournament/FORMAT.md`, `tournament/SUBMISSION.md`, `tournament/README.md`.
- Former-2026-profile house-agent material, explicitly not historical TAC SCM agents and not trained for TAC SCM-08: `agents/README.md`, `agents/MODELS.md`, and the 13 `agents/*-inspired/INSPIRATION.md` files (Botticelli, Crocodile, DeepMaize, Iota, Mertacor, MinneTAC, NaRC, PackaTAC, PhantAgent, RedAgent, Socrates, SouthamptonSCM and TacTex).
- `agents/requirements.txt` is a dependency manifest, not a game-rule document.
- `AGENTS.md` is project operating guidance; `README.md` is the project overview.

These documents were classified as local/non-normative rather than marked inconsistent with the 2008 game rules.

## Remaining implementation gaps (not document mismatches)

The current documentation and code inspection still identify substantial runtime gaps:

- Runtime supplier pricing still calls `historical_supplier_price`, not the 2008 Equations (10)–(14).
- Joint reserve-price optimization by reputation tier (Equations (18)–(21)) is not implemented; runtime temporarily assumes `q'_r=q_r` for price-eligible requests.
- On-date partial allocation remains sequential rather than the complete conflict-set procedure; Equation (23) and the Eq. (24) conflict-allocation helper are not integrated into the production path.
- The shared earliest-complete scheduler is integrated, but its candidate set currently includes all capacity-partial RFQs rather than source-derived conflict-set membership. Residual-capacity construction and its relation to on-date allocations still require worked-example verification.
- Passing CI/tests and visually verifying the source transcription do not establish full TAC SCM-08 server equivalence or original AgentWare protocol compatibility.

## Files covered

The 36 TAC SCM project text/document files reviewed:

- `AGENTS.md`
- `README.md`
- `SESSION-HANDOFF-2026-12-04.md`
- `agents/MODELS.md`
- `agents/README.md`
- `agents/requirements.txt`
- `agents/botticelli-inspired/INSPIRATION.md`
- `agents/crocodile-inspired/INSPIRATION.md`
- `agents/deepmaize-inspired/INSPIRATION.md`
- `agents/iota-inspired/INSPIRATION.md`
- `agents/mertacor-inspired/INSPIRATION.md`
- `agents/minnetac-inspired/INSPIRATION.md`
- `agents/narc-inspired/INSPIRATION.md`
- `agents/packatac-inspired/INSPIRATION.md`
- `agents/phantagent-inspired/INSPIRATION.md`
- `agents/redagent-inspired/INSPIRATION.md`
- `agents/socrates-inspired/INSPIRATION.md`
- `agents/southampton-inspired/INSPIRATION.md`
- `agents/tactex-inspired/INSPIRATION.md`
- `reproduction/BASELINE.md`
- `reproduction/ENGINE-RESET-TAC-SCM-08.md`
- `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`
- `reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md`
- `reproduction/SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`
- `reproduction/TAC-SCM-08-GAP-AUDIT.md`
- `rules/PROFILE.md`
- `rules/README.md`
- `rules/RULES.md`
- `rules/TIMING.md`
- `runner/README.md`
- `sdk/PROTOCOL.md`
- `sdk/README.md`
- `server/README.md`
- `tournament/FORMAT.md`
- `tournament/README.md`
- `tournament/SUBMISSION.md`

## Execution and repository state

- This review changed documentation only; no Rust code, tests, CI configuration or original source transcription was changed.
- Rust tests, Clippy and documentation lint were not run because no code was changed.
- The review and corrections were performed against GitHub `main`. No local working-copy or synchronization state is asserted.
- This review report records findings and corrections. It is not an author approval or an author decision register.


## 2026-12-05 full-document follow-up and cross-repository source check

### Current repository state

- `flashingwind/tacscm-rs` branch `main`: HEAD `f6f29db78520c6a22c007278862093568f1c0588`.
- Compared with the review-start commit `6598f145458944a31b8eeeed5929c8ef1ecc251d`, 16 commits had advanced the branch. The changed-file set was inspected; the current versions of the affected normative, source-audit, README, operating-guidance, SDK and handoff documents were checked.
- Current recursive tree: 226 entries, 36 project Markdown/text documents outside the bundled Yomiyasu skill resources. The 36-document inventory above remains the TAC SCM-08 repository review scope. Local adapter, tournament and house-agent documents remain classified separately from normative game rules.

### Private source repository cross-check

The source repository `flashingwind/surimi-scm` was checked only for documents that publish, cite, or interpret the TAC SCM-08 original. Its current tree contains 49 Markdown documents; the source transcription, original-specification index, TAC SCM-08 supplier-market audits, reproduction plan, and API proposal were inspected. The rest concern the separate Kamaboko SCM design, experiments, or unrelated research and are not TAC SCM-08 rule summaries.

Corrections made in `surimi-scm`:

- `original-specifications/README.md`: corrected the 2008 bibliographic entry to Collins et al., CMU-ISR-08-117 (May 2008), and replaced the Academia mirror with the official CMU report archive. Clarified that clone source-code priority is a Kamaboko adaptation/engineering rule, not authority to override the 2008 game specification.
- `research/tacscm08-v1.1-difference-audit.md`: replaced the Academia mirror citation with the official CMU archive.
- `research/tacscm08-supplier-market-verification.md`: replaced both 2008 primary-source links with the official CMU archive.
- `specifications/player-api-design-proposal.md`: replaced the 2008 specification citation with the official CMU archive.
- `research/tacscm-reproduction-project-plan.md`: added a dated supersession note so historical statements that the PDF was unavailable or page-image checks were pending cannot be mistaken for current status.

The canonical transcription `original-specifications/tac-scm-08-source-transcription.md` records the complete-PDF inspection and the visual comparison of Equations (1)–(27) and Tables 1–7. The PDF SHA-256 remains `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`. The source transcription is not a replacement for the PDF; figures are represented by captions only.

### Cross-document consistency decisions

- The 2008 report CMU-ISR-08-117 is the primary authority for TAC SCM-08 game rules. The official CMU archive is the canonical public citation; Academia.edu copies are discovery mirrors only.
- `surimi-scm` is the Kamaboko SCM project. Its source-code-first rule concerns adaptation to the selected clone. It does not alter the TAC SCM-08 source hierarchy in `tacscm-rs/AGENTS.md` and `rules/RULES.md`.
- Old statements in chronological audit/handoff documents are retained as historical snapshots only where a later dated note explicitly supersedes them. Current status is stated in the current source transcription, formula audit, README and this review.
- No old public transcription path `references/CMU-ISR-08-117.md` was found in the current reviewed canonical docs. The private transcription path is the sole canonical Markdown source location.

### Result and remaining scope

The 36-document `tacscm-rs` inventory and the TAC SCM-08 source-bearing documents in `surimi-scm` have been reviewed for source authority, bibliography, source/transcription location, equation/table verification status, implementation-status wording boundaries, and historical supersession. The source/documentation consistency review is **PASS for the defined TAC SCM-08 documentation scope**. This is not a claim that every unrelated Kamaboko design, experiment, or historical handoff document restates the 2008 specification, nor that every historical checkpoint has been rewritten. Such materials are retained in their own project scope and classified as non-normative/history.

No Rust implementation review or runtime-conformance conclusion is part of this document review.


### Final re-fetch verification

- `tacscm-rs/main` after recording the final handoff: `6e91427f9d69930d86c90f699beb23f8621458ca`.
- `surimi-scm/main`: `dc8987cb8dacc20b4f64dd2793d0fb8404fce726`.
- Re-fetched the updated source index, source-bearing supplier-market audit and player API proposal. Both TAC SCM-08 research documents now point to the CMU archive; the old Academia URL is absent from those current files.
- Re-fetched this review and the session handoff after updates. Both record the review scope and final PASS disposition.


## 2026-12-05 additional source-boundary check

The prior PASS covered the normative TAC SCM-08 rules/profile and the documents classified as local adapters or local tournament policy. A further pass inspected the wording of those local documents specifically for statements that accidentally asserted full conformance to the primary source.

- `tournament/FORMAT.md`: removed the sentence claiming that “the simulated game itself follows CMU-ISR-08-117”. That claim was too strong: the repository's own current implementation status records unimplemented or unverified supplier pricing, joint reserve-price optimization, conflict-set allocation, and other runtime gaps. The paragraph now says that the local tournament runs the fixed `tac-scm-08` target profile, while the engine remains a partial reconstruction whose full conformance has not been established.
- The remaining statements checked in `tournament/FORMAT.md` and `tournament/SUBMISSION.md` that concern root derivation, seat rotation, local scoring aggregation, container limits, socket policy, startup grace, and replay policy are local evaluation rules, not claims about CMU-ISR-08-117. The game facts they explicitly attribute to the 2008 source (six seats, 220 TAC days, 15-second TAC day, customer RFQs from day 0, and the five-RFQ supplier limit including zero-quantity probes) were consistent with the source material.
- `tournament/SUBMISSION.md`, Section 2: clarified the exact Section 4.2 RFQ cap: at most five RFQs per supplier for each product offered (ten per supplier per day overall), with zero-quantity price probes included in the five. The documented Python SDK behavior (five positive RFQs plus one probe) is explicitly a local validation gap, not a source allowance. The source transcription and `sdk/tac_scm_sdk/contracts.py` were checked to ground this distinction.
- `rules/TIMING.md`, `runner/README.md`, `server/README.md`, and `sdk/PROTOCOL.md` were checked for the same boundary: they consistently identify process timing, failure policy, CBOR framing, schema, and transport as local adapter behavior, not original tournament rules. No new source mismatch was found in those statements.
- `agents/README.md` and `agents/MODELS.md` explicitly identify the house agents/models as legacy former-2026-profile material, not historical TAC SCM agents or TAC SCM-08-trained models. They are not presented as descriptions of the 2008 source.

This follow-up is additive; it does not repeat the already accepted equation, table, profile-parameter, and normative-rule checks. It narrows the prior PASS wording: the local tournament documentation is consistent after the correction above, but the Rust runtime remains non-conformant or unverified in the gaps listed earlier. No author decision or approval is inferred.

- `sdk/tac_scm_sdk/contracts.py`: corrected the inline comment that had incorrectly labeled the permissive local validation rule as `tac-scm-08`. The comment now identifies it as SDK behavior and states that Section 4.2 counts zero-quantity RFQs toward the five-per-product cap. Runtime validation logic was not changed.

## 2026-12-05 repository-wide documentation follow-up

This pass continued from the existing review and did not repeat the already accepted equation, table, normative-rule, or Table 7 parameter checks.

### Scope inventory

- Re-fetched the current main tree and confirmed 36 TAC SCM project Markdown/text documents previously enumerated in this report, plus this review report itself: 37 current project documents in the review surface.
- The 35 files under `.agents/skills/yomiyasu/` remain excluded: they are writing-tool instructions/reference material, not TAC SCM documentation.
- Rechecked all 13 `agents/*-inspired/INSPIRATION.md` files, `agents/README.md`, and `agents/MODELS.md` as non-normative house-agent documentation. They consistently describe agents reconstructed for the former 2026 challenge profile, disclaim historical-agent equivalence, and do not present themselves as TAC SCM-08 rule or runtime descriptions.
- Additionally inspected documentation-adjacent metadata and schema files: `sdk/pyproject.toml`, `agents/pyproject.toml`, and both `sdk/schema/contracts-v0.4.0.cddl` / `contracts-v0.5.0.cddl`. The current protocol points to v0.5.0; v0.4.0 is retained as an earlier schema.

### Additional mismatches corrected

1. `sdk/pyproject.toml` described the current SDK as “TAC SCM 2026 agents (tac-scm-message/2)”, contradicting the current SDK README, protocol, runtime schema and package purpose. Updated the package description to TAC SCM-08 and `tac-scm-message/3`.
2. `sdk/README.md` listed v0.5.0 as the current schema but did not explain why v0.4.0 remained in the tree. Added an explicit note that v0.4.0 is a historical prior schema and is not the current runner contract.
3. `agents/MODELS.md` described v1 training as using an earlier engine release “with the same game”, an ambiguous phrase that could be read as TAC SCM-08. Clarified that these models were fitted on the former 2026 challenge profile and are not TAC SCM-08-trained.
4. `tournament/SUBMISSION.md` now states the exact Section 4.2 limit: five RFQs per supplier for each product it offers, ten per supplier per day overall, with zero-quantity probes included in the five. The SDK's five-positive-plus-one-probe allowance is identified as a local validation gap.
5. `sdk/tac_scm_sdk/contracts.py` had an inline comment attributing the local five-positive-plus-one-probe validation allowance to `tac-scm-08`. The comment was corrected to identify it as local SDK behavior that is looser than Section 4.2. No validation logic was changed.

### Remaining source boundary and disposition

- The supplier RFQ cap above was checked against Section 4.2 of the private source transcription. The current SDK validation behavior was checked directly in `DayActionSet.__post_init__`.
- The local CBOR/stdio/TCP protocol, runner lifecycle, resource limits, tournament seating/scoring, and house-agent strategy/training are local project behavior, not requirements of CMU-ISR-08-117. The current documents generally make this boundary explicit; no further new primary-source mismatch was found in the unreviewed portions inspected.
- The 13 inspiration documents cite agent research publications, not the 2008 game specification as their normative source. Their former-2026 scope and non-equivalence disclaimers remain explicit.
- The historical gap audit, baseline and indexed-text audit retain earlier snapshots with dated supersession notes; they are not current runtime status statements. The current implementation gaps remain those listed above in this report.
- No author approval, confirmation, or game-rule decision is inferred from repository prose. No normative game rule was changed in this pass.

### Files changed in this follow-up

- `tournament/SUBMISSION.md`
- `sdk/tac_scm_sdk/contracts.py` (comment only; no executable logic changed)
- `sdk/pyproject.toml`
- `sdk/README.md`
- `agents/MODELS.md`
- This review report and `SESSION-HANDOFF-2026-12-04.md`

No Rust implementation, SDK validation logic, tests, CI workflow, or source transcription was changed. Tests and documentation lint were not run.


## 2026-12-05 SDK RFQ work sequencing correction

The intended order is documentation alignment → regression-test correction → implementation correction. The earlier implementation change was premature relative to that sequence and has been reverted. This section supersedes the immediately preceding implementation-correction note.

- Documentation phase: retained the source-aligned rule statement from CMU-ISR-08-117 Section 4.2: at most five RFQs per supplier for each product offered, ten per supplier/day overall; quantity-zero price probes count toward the five. sdk/README.md and tournament/SUBMISSION.md again explicitly describe the SDK's current validation gap rather than claiming it is already fixed.
- Test phase: retained the sdk/tests/test_sdk.py corrections for the current tac-scm-message/3 schema and the Section 4.2 boundary cases (five total including probes accepted; six rejected). These tests express the required behavior and are expected to fail against the not-yet-corrected SDK implementation.
- Implementation phase: sdk/tac_scm_sdk/contracts.py has been restored to the pre-fix validation behavior (five positive-quantity RFQs plus one zero-quantity probe can still pass). No implementation fix is currently present.
- .github/workflows/rust.yml still includes SDK changes in its path filters and runs the Python SDK unittest step.
- The implementation change will be made only after the documentation and regression tests are settled. Do not describe the SDK as currently enforcing the Section 4.2 cap. No Rust engine behavior was changed.


## 2026-12-05 SDK RFQ regression tests and implementation completed

This section supersedes the preceding sequencing note's statement that the implementation fix was still pending.

- The RFQ boundary tests were split into independent cases so each behavior is visible in CI: independent supplier/component caps; five total including one probe accepted; five zero-quantity probes accepted; six mixed RFQs rejected; six positive RFQs rejected; six probes rejected.
- sdk/tac_scm_sdk/contracts.py now counts every RFQ per (supplier_id, component_id) and rejects a total above five. Quantity-zero price probes are included in that count, implementing CMU-ISR-08-117 Section 4.2.
- sdk/README.md and tournament/SUBMISSION.md now describe the enforced limit and no longer claim the SDK validation gap remains.
- The previous CI run exposed that the five-probe acceptance case was bundled with other cases and stopped the test method early. The cases were separated, then the implementation was corrected. The latest test commit did not return a workflow run through the available GitHub Actions query; do not claim the latest suite has passed until a run on the final commit is observed.
- This is an SDK input-validation correction only. It does not resolve the separately documented Rust engine conformance gaps (supplier pricing, joint reserve-price optimization, or conflict-set allocation).


## 2026-12-05 runtime correction follow-up

The document-alignment review above remains a documentation-scope result only. A separate source-backed runtime pass made the following corrections:

- `supplier_market_08::cumulative_willing_supply_by_due_offset` was added and wired into `game.rs::clear_supplier_rfqs`. A supplier shipment due at offset 2 now consumes willing production at lead-time index 1, the first future production day. The previous code used the shipment offset as the production lead-time index, shifting capacity one day late. A unit regression test covers a non-nominal expected-capacity sequence.
- `game.rs::final_settlement` now orders final-day partial shipments by `(due_day, ordinal)`, preserving due-date priority and using acceptance ordinal only for equal due dates. The regression test now verifies the earlier-due order wins even when accepted later, and separately retains the same-day ordinal tie-break.
- The current implementation still does not establish complete Equations (6)–(7) behavior. The helper covers only the production-to-due-offset mapping; cumulative free/available capacity and commitments still require source-backed worked-example vectors.
- The supplier pricing path remains incomplete: Equations (10)–(14) are not integrated; the joint tier optimization (18)–(21) is not implemented; and the production path still uses sequential allocation instead of the Eq. (23)/(24) conflict-set procedure. The Complete candidate set/residual capacity also remains unverified.
- Source boundary recorded in `reproduction/SUPPLIER-MARKET-08-FORMULAS.md`: Section 4.2's textual minimum of two days conflicts literally with Table 2's day-17 RFQs when the example says `d=16`; under the displayed due-date definition this also gives `i=0` in Equation (10). Table 1's first row (`d+i=16`, `C^{fr}=200`, `C^{avl}=300`) also conflicts with Equation (7) at `i=0` and stated inventory `I=100`. Equation (23)'s cumulative-free-capacity bound also does not reconcile with Table 4's listed partial quantities under either obvious day-offset reading (for RFQ 6, the relevant free-capacity sum is -21 or 77 versus `q'_6=2000`). These source-report indexing/numerical mismatches are recorded rather than silently reconciled. Runtime follows the explicit Section 4.2 eligibility sentence and displayed formula definition.
- Final-day down-payment refund treatment is not explicit in Section 4.8. The current no-refund behavior is retained as local implementation behavior, supported only by the separate SICS 0.8.18 cross-check; it is not described as a proven 2008 rule.

Regression tests were added/updated in `supplier_market_08.rs` and `game.rs`. GitHub Actions returned no workflow run and no status checks for the correction commits through the available connector query. The code has not been reported as CI-passing; formatting, workspace tests, and Clippy remain to be confirmed by an actual run.


## 2026-12-05 supplier pricing integration and source-policy update

The earlier 2026-12-05 checkpoint above is superseded for pricing status by the following implementation update:

- `supplier_market_08::optimize_reserve_price_quantities` was added and connected to `game.rs::clear_supplier_rfqs`. It processes reputation tiers from high to low, derives cumulative-prefix quantity caps from Equations (11)–(14), enforces each tier's reserve-price constraints, and maximizes quantities with earlier due dates preferred.
- `clear_supplier_rfqs` now calculates quote prices with `candidate_price_available_capacity` and `offer_price`, using actual current capacity, existing inventory treatment, existing commitments grouped by production lead time, and the q'_r vector from the current and higher reputation tiers. The former `historical_supplier_price` approximation is no longer called from this path.
- Actual q'_r values now flow into `SupplierRfqQuantityStages` and reputation exposure. The helper has synthetic tests for multi-date prefix constraints, reputation-tier independence, existing commitments, and zero-reserve unconstrained behavior.
- The Eq. (24) isolated helper test was changed from the printed Table 4 vector to a synthetic equation-based case. Printed table values remain transcribed but are no longer treated as runtime truth or regression golden values.
- Owner-confirmed source interpretation policy: where prose/equations conflict with worked-example tables, prefer the prose and displayed equations; preserve conflicting table values as source transcription only; do not use them as implementation truth or regression golden values. Record unresolved notation/index contradictions rather than silently reconciling them. No separate decision ledger exists in this repository, so the policy is recorded in the formula audit and session handoff.
- Equation (23) remains unresolved: its printed left side is q'_r, already defined in Section 4.7.1 as reserve-adjusted quantity, while Section 4.7.2 prose describes generating q_r^partial and Equation (24) again uses q'_r as the pre-conflict quantity. The source does not state whether Eq. (23) intentionally re-bounds q'_r or contains a notation error. No symbol substitution was made.
- Conflict-set detection and production integration of Eq. (23)/(24) remain open; current on-date capacity allocation is still sequential. Complete candidate membership and residual-capacity construction also remain unverified.

### CI results and current status

- Run #121 (`47402710302`) on the first pricing integration commit failed rustfmt; no tests ran.
- Run #123 (`47402927175`) passed rustfmt, Python SDK tests, and frozen-baseline generation, then failed workspace tests (74 passed, 3 failed). Two reserve-optimizer expected vectors were corrected for half-even rounding, and the existing terminal-settlement test was corrected for the earlier-due-order rule.
- Run #126 (`47403303762`) failed rustfmt on one synthetic Eq. (24) assertion line; the line was formatted in a later commit.
- Run #127 (`47403430639`) for code commit `c481a68257a55a647c5188415f3492b5bd54d163` was in progress at the time of this note. Its result must be fetched before claiming the implementation passes CI.


### Additional limitation identified in the intermediate reserve optimizer

The code currently applies the strictest positive reserve among all RFQs at the same reputation tier and lead time as a shared cap. This is not yet the full Section 4.7.1 winning-set selection. The source prose explicitly says RFQ #2 does not meet its reserve while RFQ #4, at the same reputation and due date, receives an offer at 80.6. The current common-minimum-reserve rule cannot represent that distinction and may unnecessarily reduce or reject the higher-reserve RFQ. The optimizer is therefore an intermediate cumulative-prefix cap implementation, not a completed solution of the winning-RFQ subset problem. A regression test for this source-prose distinction and a source-consistent subset-selection algorithm remain required.


### Winning-RFQ subset search added (2026-12-05)

- Added `supplier_market_08::select_winning_reserve_price_quantities` and connected it to `game.rs::clear_supplier_rfqs`.
- It starts with all RFQs selected, tests excluding each lowest-positive-reserve group at a given reputation tier/lead time, and retains an exclusion only when the tier's total q' increases. Equal objective alternatives prefer excluding a later due date, preserving earlier due-date priority. It stops once no single-group exclusion improves the objective.
- A synthetic regression test covers the source-prose distinction where a lower-reserve RFQ is excluded and a higher-reserve RFQ at the same reputation and due date remains eligible. It does not use Table 1–4 numbers.
- This is a deterministic greedy local search, not an exhaustive global optimization. Combinations requiring simultaneous exclusions across multiple lead times may be missed. Eq. (23)/(24) production allocation remains unresolved.
- Prefix-sum precomputation and a trimmed pricing horizon were added to avoid scanning the full 220-day horizon when no RFQs/commitments exist that far ahead.
- CI #131 (`47404842035`) failed only rustfmt; the reported formatting changes were corrected. CI #132 (`47405033101`) was still running workspace tests when this note was added. The latest code commit `470e74a8613e8470ff3e9594865f5e23adf8810b` requires its own CI run result before passing can be claimed.


### Equation (3) actual-capacity source boundary (2026-12-05)

- Reopened the exact Section 4.3 transcription. `arithmetic::supplier_capacity` implements the daily mean-reverting transition with `C^nom=550`; existing arithmetic tests exercise the rational mapping.
- The report does not specify the distribution of `random(-0.05,+0.05)` or fractional-to-integer capacity rounding. Runtime uses a uniform raw-u64 mapping and truncates the rational toward zero before applying the lower bound. These are local deterministic assumptions.
- Table 7 specifies initial capacity as typically `C^nom ±35%` but does not define its distribution. Runtime samples inclusive integer values `357..=743`; this distribution and named RNG streams are local assumptions, not source-proven behavior.


## 2026-12-05 latest verification checkpoint

- Latest code commit: `396597d403027b585865996c3af0483e1b4e0fe9` (same-lead winning-set search restricted to dates with at least two reserve classes). Latest documentation HEAD at this note: `c0e37247622f410dc1c857582b2a39f9f64d9fc4`.
- CI run #141 (`47407011416`) checks code commit `396597d403027b585865996c3af0483e1b4e0fe9`. Formatting, Python SDK tests and frozen-baseline generation have passed. Rust workspace tests remain in progress; Clippy has not started. Do not claim full CI success yet.
- The winning-set local search is now explicitly scoped to competing reserve classes at the same reputation tier and due lead time. It tests excluding the lowest-reserve group only if at least two distinct reserve classes exist; cross-lead subset selection is not searched. This is an approximation, not a proof of global optimality.
- Source policy remains: prefer prose/displayed equations over conflicting Table 1–4 values; do not use those table values as golden regression expectations. Eq. (23)'s q'_r notation and Eq. (23)/(24) conflict-set integration remain unresolved.
- Equation (3) daily capacity transition is implemented; initial distribution, uniform draw interpretation and integer truncation remain local assumptions as documented in the formula audit.


## 2026-12-05 reserve-price optimizer oracle and cross-lead winning-set follow-up

- Added a small exhaustive integer oracle for `optimize_reserve_price_quantities`. It verifies the maximum feasible total q' and earlier-due tie priority for a fixed selected RFQ set with an existing commitment. It does not independently validate Equations (10)–(14) or solve the winning-set selection problem.
- Replaced the same-lead-only exclusion search with cumulative positive-reserve threshold exclusions at each lead time, evaluated individually and in pairs across distinct lead times. Equal totals are compared by earlier-due quantity priority.
- A synthetic regression fixture proves the pairwise search resolves a case where either single exclusion leaves total q' at 3, while the joint cross-lead exclusion yields 5.
- Remaining limitation: the search is not exhaustive. It does not explore combinations across three or more distinct lead times or exclusions of unconstrained RFQs. The exact Section 4.7.1 global winning-set optimum therefore remains unproven.
- The source-derived price availability comment now records that Equations (11)–(14) were checked against the original PDF, printed page 10; the former pending-verification wording was stale.
- CI #172 (`47511906431`) passed the exhaustive fixed-set oracle test and all workflow steps. CI #174 (`47512955536`) passed the cross-lead winning-set regression and all workflow steps: formatting, Python SDK tests, frozen baseline generation, workspace tests, and Clippy.
- Latest code HEAD: `2c3d3db6d06599805872e3e6ec861f67bd047b22`. These checks verify code and tests, not full TAC SCM-08 conformance.


## 2026-12-06 README/runtime alignment follow-up

The latest README implementation summary was checked against `server/crates/engine-core/src/game.rs` and `server/crates/engine-core/src/supplier_market_08.rs` at code HEAD `2c3d3db6d06599805872e3e6ec861f67bd047b22`.

- The previous README current-state section still said the joint reserve-price optimizer was unimplemented and runtime assumed (q'_r=q_r). This was stale: `clear_supplier_rfqs` calls `select_winning_reserve_price_quantities`, and the optimizer plus pairwise cross-lead threshold-exclusion search are integrated.
- README now records the Equation (10)–(14) price path, Equation (18)–(21) tier optimizer, fixed-selected-set exhaustive small-integer oracle, pairwise cross-lead search, and the remaining bounded-search limitations.
- README also retains the distinction between the integrated pricing/winning-set stage and the owner-authorized `fork-derived-fallback` used only for the unresolved Equation (22)–(24) production-capacity stage.
- CI #174 (run `47512955536`) for code HEAD `2c3d3db6d06599805872e3e6ec861f67bd047b22` passed formatting, Python SDK tests, frozen-baseline generation, Rust workspace tests, and Clippy.
- Documentation commit: README `bae4c6e94e95f4de787c5ca347c6c3cac932f8c9`; handoff update: `5efbad21740058c992dafb651faa236fb89f20e4`.

This is a documentation-status correction, not a new game-rule decision and not a claim of full TAC SCM-08 runtime conformance.


## 2026-12-06 reputation/payment source-to-code follow-up

- Section 4.5 reputation was compared with `supplier_market_08.rs::reputation_ppm`, `SupplierRfqQuantityStages::reputation_exposure`, and the `game.rs` caller/update path. The 2,000-unit initial endowment, 100-unit daily recovery, 0.75/0.45 acceptable purchase ratios, and max-of-three offer-exposure rule match the source. Parts-per-million fixed-point arithmetic and flooring are runtime representation choices not specified by the source.
- Section 4.8 was compared with `game.rs::final_settlement` and `historical.rs::historical_supplier_final_settlement`. Final partial delivery is ordered by due date and acceptance ordinal; the original down payment is retained, with the delivered balance charged. The source does not specify whether a down payment on an undelivered remainder is refunded, so no-refund remains a local assumption and is labeled as such in README.
- No confirmed source/document mismatch was found in these two areas. No normative rule text was changed. This focused pass does not complete the remaining market, finance, production, RNG, protocol, or scoring audits.
- Detailed code paths and source line references are recorded in the 2026-12-06 supplier reputation/payment audit section of `SESSION-HANDOFF-2026-12-04.md`.
- Handoff update commit: `13620a5aa2eb40a2dba1e43188a5e81cf4184a0c`.


- Follow-up notation-only README cleanup: `34bd31093f0aca7e1adf75d695cfab31d7aaf2b4`; no semantic change.


## 2026-12-06 customer-market source-to-code follow-up

### Source and runtime scope

- Primary source: CMU-ISR-08-117 (May 2008), Sections 5.1–5.3, Equations (25)–(27), and Table 7. The repository transcription is flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md, especially lines 616–668 and 755–762.
- Runtime inspected at code HEAD 2c3d3db6d06599805872e3e6ec861f67bd047b22: server/crates/engine-core/src/game.rs, blob 6460327f20ee32d7f892d0ff32069e6add3389a9. Relevant functions: generate_customer_rfqs (lines 3136–3262), award_prior_bids (2974–3125), customer offer validation in commit_day (3855–3910), customer_settlement (2750–2971), delivery validation in factory_execution (2474–2580), and final_settlement (4803–4944).

### Source-to-code matches

- Each of the High, Mid, and Low segments independently draws its daily RFQ count from a Poisson distribution with mean Q_d. The initial means use Table 7 ranges (High/Low 25–100; Mid 30–120). The target mean and trend are advanced using the bounded recurrence in Equations (26)–(27), with the trend reset to 1.0 when the unbounded candidate mean crosses either Q bound.
- RFQ quantity is sampled uniformly from 1–20, lead time from 3–12 days, reserve percentage from 75–125%, and penalty percentage from 5–15%. The product is selected from the product catalog for the relevant market segment. These match Section 5.1 and Table 7.
- The reserve price is computed from the nominal product price represented by the sum of the four component base prices, multiplied by the sampled reserve percentage. This is the runtime mapping of the source's nominal PC/component price wording.
- All agents receive the same active customer RFQs. The runtime accepts at most one offer per agent/RFQ and records only a unit price in CustomerOffer; quantity and due date are implicit as the complete RFQ quantity and due date. It rejects prices outside [0, reserve]. This encoding enforces the source's three qualifying conditions: entire quantity, exact due date, and price no greater than reserve.
- The lowest qualifying price wins. Equal-price bids are selected by a seeded uniform permutation. Awards are created on the following day, matching Section 5.2. Awarded RFQs are removed; unawarded RFQs expire after their issue day.
- A delivery schedule must identify an open order and specify exactly its full quantity. Shipment is staged during factory execution and arrives one day after the schedule day. Payment is credited on the later of the due date and the delivery/arrival day, matching Section 5.3's payment timing.
- Open orders accrue daily penalties after the due date, up to five charges; the fifth charge cancels the order. At final settlement, remaining charges are applied up to the five-day maximum. The maximum duration and cancellation behavior match Section 5.3.

### Source boundaries and local runtime assumptions

- The runtime calculates each RFQ penalty as quantity × reserve price × sampled percentage / 100 (game.rs lines 3187–3210). CMU-ISR-08-117 says that a penalty is sampled uniformly from [Ψ_min, Ψ_max], while Table 7 describes the range as 5–15% of customer reserve price per day. The 2008 text does not explicitly show whether quantity multiplies this amount. The quantity multiplier is supported by the separate SICS TAC SCM Server 0.8.18 (2006) source audit: flashingwind/surimi-scm/research/sics-0.8.18-source-audit.md lines 81–96, where DefaultCustomer.java uses quantity × reservePricePerUnit × penaltyPercentage / 100. That audit explicitly warns that the 2008 MinneTAC implementation may differ. Therefore the multiplier is documented as a cross-version carry-over in the current runtime, not as a proven TAC SCM-08 rule. No code change was made.
- The runtime suppresses customer RFQs whose sampled due day exceeds day 219 (game.rs lines 3211–3212), and offers submitted on day 219 are rejected because they cannot be awarded on a following game day (lines 3871–3878). Section 5.1 describes daily RFQ issuance but does not spell out this terminal-window suppression. This is a local end-of-game boundary choice.
- The runtime requires one delivery line to match the entire order quantity (game.rs lines 2489–2493). Section 3.2 says a delivery schedule specifies products and quantities and is processed sequentially until all shipments are made or finished-PC inventory is exhausted. It does not unambiguously define whether a customer order may be partially shipped. Section 5.2 requires a full-quantity bid but does not settle post-award shipment granularity. The runtime's one-line/full-quantity rule is therefore a stricter local protocol contract, not a proven 2008 rule.
- The first late penalty is charged when current_day > due_day, i.e. from the day after the due date (game.rs lines 2757–2765). Section 5.3 says penalties are charged daily when an agent defaults on a promised delivery date but does not define the first charge boundary with this exact comparison. The runtime uses the day-after interpretation; this boundary remains an implementation interpretation.
- No mismatch was found between the current normative summary in rules/RULES.md and the source for the qualifying-bid conditions, lowest-price award, tie handling, next-day notification, daily penalties, five-day cancellation, and payment timing. rules/PROFILE.md records the Table 7 penalty range without claiming the quantity multiplier is specified by the 2008 source. No normative rule text was changed.

### Verification and limits

- This was a documentation/source-to-code audit. No Rust source or tests were changed or run.
- The customer-market behavior above was checked against the current code snapshot and source transcription; this does not establish identity with the original 2008 MinneTAC server.
- At the time of this customer-market audit, planned follow-ups were finance, production, RNG/reproducibility, protocol compatibility, and scoring/finalization; these are covered in the subsequent dated sections below.


## 2026-12-06 finance and storage source-to-code follow-up

### Source and runtime scope

- Primary source: CMU-ISR-08-117 (May 2008), Sections 3.3–3.4 and Table 7. The repository transcription is flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md, especially lines 137–163 and 763–765.
- Runtime inspected at code HEAD 2c3d3db6d06599805872e3e6ec861f67bd047b22:
  - server/crates/engine-core/src/game.rs, blob 6460327f20ee32d7f892d0ff32069e6add3389a9: GamePlan::materialize (lines 221–245), open_day (1407–1418), finance_open (2200–2258), storage_open (2260–2307), inventory_value_microcredits (3367–3409), inventory_close (3411–3471), and final-day transition/final_settlement (1442–1478).
  - server/crates/engine-core/src/historical.rs, blob 0855831098acc5aba6a54b45576c145368efc980: rate sampling maps (48–76), bank balance update (90–113), and storage charge (115–190).

### Source-to-code matches

- The bank update uses the opening balance for the day's interest. Negative balances use the annual loan rate and Equation (1); positive balances use the annual deposit rate and Equation (2). The daily factor is 1 + annual_rate/220. The runtime calls finance_open before storage and the day's supplier/customer transactions, so same-day credits and debits are applied after interest, matching the recurrence's order.
- The deposit rate is exactly half the loan rate, matching Table 7. Negative balances are permitted. The account balance is included in the daily observation.
- Storage value includes component inventory valued at each component's base price and finished-PC inventory valued at the sum of the four BOM component base prices. Both inventory classes are included, matching Section 3.3's component-base-price valuation basis.
- The standard parameter ranges match Table 7: annual loan rate 6–12%, deposit rate 0.5 × loan rate, and annual storage rate 25–50%.

### Runtime choices not specified by the 2008 source

- **Interest rounding:** historical_finance_balance rounds the resulting balance to whole credits using floor(x + 0.5)-style behavior; negative half ties move toward zero. The source gives the recurrence but does not specify currency precision or rounding. This is a runtime representation choice.
- **Rate sampling:** GamePlan::materialize draws a uniform integer sample in 0..=11 for loan rate and maps it to [6,7,7,8,8,9,9,10,10,11,11,12] percent. Storage uses a uniform integer sample in 0..=49 and maps it to [25,26,26,27,27,...,49,49,50] percent. The deposit rate is then loan_rate/2. The source specifies the ranges and half-rate relationship but not this discrete integer distribution or endpoint weighting. These mappings are local assumptions.
- **Storage daily conversion:** historical_storage_charge uses the compound annualization rate \(r=(1+S)^{1/220}-1\), not the simple division \(S/220\). For S=25%, the daily rate is approximately 0.001014803434523334; for S=50%, it is approximately 0.001844722629823463. The source says the rate is annual and applied over 220 game days, but does not provide a daily conversion formula. The root-based conversion is therefore a runtime interpretation, not a proven 2008 rule.
- **Storage rounding and precision:** the runtime rounds the daily charge to whole credits using half-up rounding and directed 24-decimal bounds; if the bounds do not prove the same rounded result, it returns a precision-ambiguity error. The source does not specify this precision strategy.
- **Storage assessment timing:** open_day calls finance_open, then storage_open, then supplier_fulfillment and factory_execution. storage_open values inventory already present at the start of the day, which is the stock carried over from the previous inventory close. Components delivered and PCs produced during the current day enter inventory at inventory_close and are assessed at the next day's opening. The source says storage is applied to inventory held at the end of every day; this runtime phase mapping assesses the prior day's closing stock at the next opening. The final day has no following storage_open, so terminal closing inventory is not assessed. The source does not explicitly define the terminal-day charge. Keep this as a runtime boundary rather than asserting exact server equivalence.

### Documentation changes

- rules/RULES.md now includes the source's end-of-day inventory storage basis and both bank recurrences, with E=220.
- rules/PROFILE.md remains unchanged: it already records the Table 7 ranges and explicitly separates source parameters from runtime assertions.
- README.md now records the runtime's whole-credit rounding, discrete rate sampling, compound storage conversion, and storage assessment timing as implementation details.
- No rule was added for the unspecified storage conversion, rounding, or terminal-day assessment.

### Verification and limits

- This was a documentation/source-to-code audit. No Rust source or tests were changed or run.
- The source transcription, current RULES.md/PROFILE.md, game.rs, and historical.rs paths were re-fetched. The calculations for the two endpoint daily storage rates were checked from the documented root conversion.
- The current bank recurrence matches the 2008 equations at the formula level. This does not establish exact server parity for rate sampling, rounding, storage conversion, or phase timing.
- At the time of this finance/storage audit, planned follow-ups were production, RNG/reproducibility, protocol compatibility, and scoring/finalization; these are covered in the subsequent dated sections below.


## 2026-12-06 production and factory source-to-code follow-up

### Source and runtime scope

- Primary source: CMU-ISR-08-117 (May 2008), Sections 3.1–3.2, 4.3–4.4, 5.3, Tables 5–7. The repository transcription is flashingwind/surimi-scm/original-specifications/tac-scm-08-source-transcription.md, especially lines 99, 121–139, 237–239, 269–280, and 675–719.
- Runtime inspected at code HEAD 2c3d3db6d06599805872e3e6ec861f67bd047b22: server/crates/engine-core/src/game.rs, blob 6460327f20ee32d7f892d0ff32069e6add3389a9. Relevant code: FACTORY_CYCLES and product/component catalogs (lines 28–196), open_day phase order (1407–1418), supplier_fulfillment (2309–2472), factory_execution (2474–2747), inventory_close (3411–3471), and action schedule validation (3912–3975).

### Source-to-code matches

- The manufacturer assembly cell has a fixed capacity of 2,000 cycles per day. The runtime constant is 2,000.
- All 16 product BOMs match Table 5: each product uses one CPU, one compatible motherboard, one memory SKU, and one disk SKU. Required cycles and Low/Mid/High segment assignments match all rows in the source table.
- The ten component variants, their base prices, and their supplier mappings match Table 6.
- The runtime consumes one unit of each of a product's four components for each PC and multiplies the product's assembly-cycle requirement by the requested quantity. It checks the full line against both remaining cycles and all four component inventories.
- A production schedule committed on day d is executed in the following day's factory phase. Produced PCs are staged in pending_pcs and transferred to finished-goods inventory by inventory_close; they cannot be shipped in that same factory phase. This matches Section 3.1's end-of-day inventory availability for shipment on a subsequent day.
- Supplier deliveries are staged in pending_components and moved into usable component inventory at inventory_close. The source explicitly states that delivered components can be used for production on the day following delivery (transcription line 99); the runtime's next-day availability matches.
- Delivery schedules are executed before production schedules. They use only finished PCs already in inventory, and a shipment scheduled on day d arrives at the customer on day d+1. This matches the source's inventory-only shipping and one-day arrival delay.
- The source's 2,000-cycle factory capacity, BOM, component catalog, next-day use of delivered components, end-of-day availability of newly produced PCs, and next-day customer arrival are represented in RULES.md and PROFILE.md.

### Local protocol behavior not specified by the source

- Both delivery and production schedule arrays are sorted by ascending (priority, line_id), not processed in raw submission order. The source says schedules are processed sequentially but does not define a priority field or this tie-break. This is a local protocol ordering rule.
- A production line is atomic: all requested PCs are produced only if the entire line's cycle requirement and all component requirements are available. Otherwise the whole line is rejected; the engine continues to later lines. The source says to produce PCs for which components are available and process the schedule sequentially until capacity is exhausted, but does not explicitly define partial execution of a schedule line or the failure behavior when a line does not fit. This atomicity/continue behavior is local.
- A delivery line is also atomic and must equal the order's full quantity; insufficient finished-PC inventory rejects the whole line. Section 3.2 describes product quantities and sequential processing until inventory is exhausted, but does not unambiguously define whether a customer order can be partially shipped. Section 5.2 requires a full-quantity bid, which does not by itself determine post-award shipment granularity. The local protocol's one-full-quantity-line-per-order rule is stricter than a possible partial-shipment reading and must not be presented as a confirmed 2008 rule.
- The local protocol uses a maximum of 256 production lines and 4,096 delivery lines, and only one delivery line per customer order. These are adapter/engine limits, not values specified in Sections 3.1–3.2.
- The engine rejects day-219 production and delivery actions because they cannot enter a later usable inventory/shipment day. This is a terminal-day runtime boundary; the source does not spell out the same action cutoff in these terms.

### Documentation changes

- sdk/PROTOCOL.md now documents the local priority/line_id ordering, atomic production and delivery lines, the delivery-before-production phase order, and next-day inventory availability.
- README.md records the matching BOM/capacity and distinguishes local schedule semantics from source rules.
- The customer-market audit paragraph above was refined to include Section 3.2's sequential shipment wording and its ambiguity about partial customer orders.
- rules/RULES.md and rules/PROFILE.md were not changed in this pass because their source-level descriptions of capacity, BOM, sequential schedules, and inventory timing were already aligned.

### Verification and limits

- This was a documentation/source-to-code audit. No Rust source or tests were changed or run.
- The source transcription, current RULES.md/PROFILE.md, PROTOCOL.md, and game.rs paths were re-fetched. All 16 product BOM rows and all 10 component catalog entries were compared against the code definitions.
- This confirms source-level values and the documented runtime contract; it does not establish equivalence with the original Java factory implementation.
- At the time of this production audit, planned follow-ups were RNG/reproducibility, protocol compatibility beyond the local adapter contract, and scoring/finalization; these are covered in the subsequent dated sections below.


## 2026-12-06 RNG and reproducibility source-to-code follow-up

### Source boundary

- CMU-ISR-08-117 specifies random variables and distributions for customer demand, supplier capacity, and tie decisions (including Sections 4.3, 5.1–5.2, Equations (3), (25)–(27), and Table 7). It does not prescribe a PRNG algorithm, seed derivation, stream partitioning, or a replay protocol.
- The local engine's caller supplies a 32-byte root seed to GamePlan::materialize. The profile id is tac-scm-08. sdk/PROTOCOL.md identifies --block-index as a seed source but does not specify how campaign/block index is mapped to the 32-byte engine root seed. That mapping remains outside the agent protocol and unverified here.

### Runtime RNG contract

- Each named stream key is derived as HMAC-SHA256(root_seed, profile_id || NUL || stream_name). The stream then uses ChaCha20 with a zero 96-bit nonce and a counter derived from its byte position. Each stream is independent; advancing or rejecting draws in one named stream does not advance another.
- uniform_u64 samples an inclusive integer range using rejection sampling over the 64-bit raw output. Values outside the largest multiple of the requested range width are rejected before modulo reduction, avoiding modulo bias. Rejected raw draws are retained in the draw trace.
- uniform_i64 maps the same inclusive sampler to signed integer ranges.
- Poisson demand uses an inverse-CDF sampler based on directed Q448 fixed-point intervals for exp(-lambda), with no floating-point value deciding game state. The mean is represented in nanounits.
- uniform_permutation sorts candidate identifiers and selects ranks through independent named streams. This makes tie selection replayable and independent of input candidate order; each selection records the candidate list, selected index, and winner.
- Dynamic random-draw events record stream name, ordinal, raw_u64, and derived result. Tie-selection events additionally record the candidates, selected index, and winner. State snapshots retain active stream byte positions plus a SHA-256 commitment and count for retired streams.
- Setup draws (loan/storage percentages, initial customer means, and supplier initial capacities) are consumed during plan materialization/engine initialization rather than emitted as individual random-draw events. The materialized values and initial supplier state are in the plan/state, while the root-seed commitment and retired-stream commitment preserve deterministic trace identity.

### Source distributions versus local quantization

- Customer Q0 is described as uniform within the segment's Q bounds. Runtime samples inclusive integer means (Low/High 25–100, Mid 30–120).
- The daily customer trend perturbation is described as random within [-0.01,+0.01]. Runtime samples integer nanounits from -10,000,000 through +10,000,000 (1e-9 steps).
- Customer daily RFQ counts are Poisson; runtime uses the fixed-point inverse-CDF sampler. Product selection, quantity, lead time, reserve percentage, and penalty percentage use separate named streams and inclusive integer samplers over their configured ranges.
- Supplier initial capacity is described as typically Cnom ±35% without a distribution. Runtime uses inclusive integer samples 357..=743 for nominal capacity 550. The daily random-walk term random(-0.05,+0.05) is mapped from a raw u64 and truncated toward zero before the lower bound; the source does not define its distribution or fractional-to-integer rounding. These supplier assumptions were already recorded in the supplier formula audit and remain local.
- Customer bid ties are described as random in the source; runtime uses a uniform seeded permutation. The exact original server tie-breaking PRNG is unspecified.

### Replay and conformance limits

- The same 32-byte root seed, profile id, engine semantics, and configuration reproduce the same named-stream values and game state. The configuration identity includes the root-seed commitment, profile, participants, day count, factory capacity, materialized rates/means, stream-pattern registry, and engine identity.
- Random stream positions and retired-stream commitments are part of the engine state snapshot. This supports deterministic replay and state comparison, but it does not establish the original Java server's random sequence.
- Existing tests cover standard HMAC/ChaCha vectors, a named-stream vector, Poisson boundary cases, deterministic permutation replay, and exchangeability across roots. No tests were run during this documentation-only audit.
- No Rust source or tests were changed. The deterministic named-stream design is a local reproducibility contract, not a TAC SCM-08 rule or a claim of original server RNG parity.


### Runner seed boundary clarification

- The game-runner planned command accepts ROOT_SEED_HEX as a separate 32-byte input and BLOCK as a separate campaign coordinate. inspect_campaign_agent_specs passes --block-index to each agent; the engine root seed is not derived from that block index in this path.
- The runner's seed manifest exposes SHA-256(root_seed) as root_seed_commitment and labels the actual seed reference runner-secret. It identifies the derivation as hmac-sha256-named-stream/v1 and the PRNG as chacha20-rfc8439/v1, with explicit sampler IDs. The raw root seed is not included in the public manifest.
- The batch runner derives each local batch seed as SHA-256(ordinal.to_be_bytes()). This is a runner-specific reproducibility convention, not a TAC SCM-08 rule.
- Accordingly, --block-index is an agent-side seed coordinate in the SDK contract, while the engine's root seed is supplied separately by the runner. The earlier statement that the block-index-to-root-seed mapping was unverified is narrowed: the planned runner does not perform such a mapping.


## 2026-12-06 local protocol and AgentWare compatibility audit

### Original interface boundary

- The 2008 source says the format and content of agent/server messages are available in the software documentation, but does not include that wire schema in the game specification. The AAAI-08 competition page confirms a TCP-based agent-programming interface. Separately, the 2006 SICS paper identifies the Java AgentWare API as the TAC SCM agent API and says the actual compact-binary Internet protocol remains unspecified. These sources establish historical interface context, not the exact 2008 wire format. The SourceForge project page describes a Java-based game server and agent-development library, but its code-browse endpoint was not accessible during this audit.
- The local Rust runner therefore does not claim AgentWare compatibility. No 2008-release-specific AgentWare message schema, Java class mapping, or framing document has been verified. A public mirror of the older 0.9.6 beta client does expose a Java class mapping and client-side framing implementation, but it is dated 2005, identifies TAC05 support, and is not proven to be the 2008 tournament package. The exact 2008 mapping remains unverified and is not implemented.

### Local protocol implementation checked against documentation

- Local process mode starts six executables, one per agent per game, and communicates over stdin/stdout. Standard error is captured with a 64 KiB default limit. The process mode does not require an agent network connection.
- The local wire format is a 4-byte unsigned big-endian frame length followed by one canonical CBOR data item. The message schema is tac-scm-message/3 version [3,0,0], the event schema is tac-scm-event/4, and the stdio transport identifier is tac-scm-framed-cbor-stdio/1. The parser rejects non-canonical CBOR, floating-point values, unknown/missing map keys, and schema/version mismatches.
- The default agent-to-runner frame cap is 2 MiB; the protocol permits at most 16 frames per action window. The default startup grace is 250 ms and the action deadline is 15 seconds. The runner does not configure a separate local cap for runner-to-agent observations; the SDK reader accepts up to 32 MiB. These values match sdk/PROTOCOL.md and rules/TIMING.md.
- The message sequence is game-bootstrap, one day-observation per agent/day, one or more day-action-set revisions with action-receipt responses, one action-committed result, and game-finished. The runner enforces message identity, sender sequence, message-id uniqueness, action revisions, final_submission, timeout defaults, and schema validation as documented.
- Structurally invalid action sets are rejected as a whole candidate; economically impossible commands are rejected individually by the engine while the remaining valid commands in the action set still count. This matches the protocol's distinction between schema-level rejection and economic command rejection.
- Optional remote mode uses a separate tac-scm-session/1 wrapper around tac-scm-message/3 frames over TCP. It authenticates agent seats with per-seat tokens and also supports one read-only spectator with a separate token. Non-loopback binding requires TLS termination. Reconnect recovery replays the bootstrap, latest committed action, current observation, and retained receipt when the action window is open.
- The SDK's --block-index is passed to agents as an agent-side seed coordinate. The planned runner receives ROOT_SEED_HEX separately for the engine; the block index is not used to derive the engine root seed.

### Documentation outcome

- sdk/PROTOCOL.md already correctly distinguished the local CBOR/stdio/TCP adapter from original AgentWare; its section 1 was clarified to scope the no-network statement to local stdio mode, and the remote section now records the spectator and reconnect behavior implemented by remote.rs.
- README.md already states that local CBOR/stdio and optional TCP do not establish compatibility with original Java AgentWare.
- No AgentWare compatibility claim was added. Exact 2008 wire-level compatibility remains unverified until the 2008 AgentWare documentation/source can be inspected.

### Verification and limits

- Re-fetched sdk/PROTOCOL.md, game-runner lib.rs, remote.rs, the source transcription, and rules/TIMING.md.
- Compared schema identifiers, framing, limits, action sequencing, local process behavior, remote session wrapper, authentication, spectator, and reconnect behavior.
- No Rust source or tests were changed or run. This is a documentation audit of the local runner, not an interoperability test against AgentWare.
- At the time of this protocol audit, the planned follow-up was scoring/finalization; it is covered in the subsequent section.


## 2026-12-06 scoring and finalization source-to-code follow-up

### Source scoring rule

- CMU-ISR-08-117 Section 2 and Section 7 state that the winner is the agent with the highest sum of money in the bank at the end of the game. The source does not specify a tie-break for equal final balances.
- The runtime's final scores are each agent's cash balance after final_settlement. It does not add inventory value, factory utilization, delivery performance, or other economic-summary metrics to the score. This matches the source's bank-balance-only winner criterion.
- The game-finished event and GameResult expose six cash_microcredits values, sorted by agent_id. The runner reports balances but does not select a winner, rank by score, or resolve ties. The sorted order is an output convention, not a ranking.

### Terminal settlement source-to-code matches

- **Customer penalties:** Section 5.3 explicitly says that after the last game day all pending orders are charged their remaining penalty, up to five days, because they can no longer be delivered. final_settlement loops each still-open order until penalty_count reaches five and cancels it on the fifth charge. This matches the source.
- **Supplier final shipments:** Section 4.4 says that on the last day suppliers ship as much as possible for late, unshipped orders and bill the agents. final_settlement allocates each supplier line's remaining inventory to unfilled orders ordered by due_day (most overdue first), then local ordinal. Partial terminal delivery is supported. The due_day ordering matches the source's overdue priority; ordinal is a local tie-break because the source does not define ordering among equally overdue orders.
- **Terminal supplier invoice:** For delivered quantity, runtime debits the delivered total less the original down payment, floored at zero. The original down payment is retained even when no quantity is delivered; no refund is issued. The source specifies the down payment and billing of the remainder on shipment but does not state what happens to a down payment for an unshipped order. No-refund is therefore a local assumption, not a proven 2008 rule. This boundary was already identified in the supplier/settlement audit.
- **Delivered customer orders:** Normal settlement credits payment on the later of the due day and the delivery day. final_settlement also contains a defensive path that pays any remaining DeliveredPending order. Under the standard action/day limits, a valid shipment should arrive no later than day 219 and be settled during that day's customer_settlement; the terminal fallback is not expected to change a standard valid game.
- **Final storage:** The final day's closing inventory has no subsequent storage_open assessment. This terminal boundary is already recorded in the finance/storage audit; the source says storage applies to inventory at each day's end but does not explicitly describe a post-game storage debit.

### Documentation changes

- rules/RULES.md now notes that the source gives no tie-break for equal final bank balances.
- sdk/PROTOCOL.md defines each game-finished score entry as agent_id plus cash_microcredits, sorted by agent_id, and states that the runner does not choose a winner or tie-break.
- README.md records bank-balance-only scoring and the local output ordering.
- No new scoring rule or tie-break was invented.

### Verification and limits

- Re-fetched the source transcription, RULES.md, TIMING.md, PROTOCOL.md, game.rs, and historical.rs. Confirmed the final score is taken from agent.cash after final_settlement and that the source's terminal customer-penalty rule is explicit.
- Existing tests include historical terminal settlement retaining supplier down payments and settling customer orders, plus a complete-game test asserting 220 daily commitments and six scores. No tests were run during this documentation-only audit.
- No Rust source or tests were changed. Exact original server tie behavior and unshipped supplier down-payment refund behavior remain unspecified.


## Consolidated documentation-audit status — 2026-12-06

The source-to-code documentation passes recorded in this review now cover customer market, supplier market, finance/storage, production/factory, RNG/reproducibility, local protocol/AgentWare boundary, and scoring/finalization. The earlier “planned follow-up” lines are historical checkpoints and are phrased as such above.

Outstanding external boundary: the original 2008 AgentWare software documentation/source was not available in the inspected repository, so exact wire-level interoperability remains unverified. No code or tests were changed/run during these documentation passes. Yomiyasu lint/check and Dropbox synchronization were not verified.


### External reference check for the AgentWare boundary

- The 2008 source transcription states that message format/content are available in the software documentation (source transcription line 722); it does not include the wire schema in the game specification.
- The AAAI-08 competition page states that agents communicate with the TAC SCM server through a TCP-based agent-programming interface: https://www.aiinternational.org/Conferences/AAAI/2008/aaai08trading.php.
- Eriksson, Finne, and Janson (AI Communications 19(1), 2006), Section 4.2, page 7, describes the Java AgentWare API and explicitly says the actual compact-binary Internet protocol remains unspecified: https://citeseerx.ist.psu.edu/document?doi=6bf53da509fe789d460643a64bb4a89ecdd7a436&repid=rep1&type=pdf#page=7.
- The SourceForge TAC SCM project page describes a Java-based game server and agent-development library: https://sourceforge.net/projects/tacscm/. Its Browse Code endpoint was inaccessible in this audit, so no AgentWare source was inspected. A separate 0.9.2 API-doc page was found but is not treated as proof of the exact 2008 API.
- This external check supports the compatibility boundary but does not resolve the exact 2008 wire-level mapping.


## 2026-12-06 follow-up: recovered AgentWare client implementation evidence

### 2008 usage evidence
- The TAC SCM-08 specification (Section 7) says message format/content are in separate software documentation, but the game specification does not include that schema.
- Park (2010), §4, p. 4287, documents DAUTAC2008 as a 2008 competitor using the organizer-provided TAC SCM AgentWare, Java 2 Edition 1.4+, scmaw.jar, and aw.conf. The local server package is scmserver.jar; the paper's Figure 8 shows a connection to localhost:6582. It does not state the AgentWare release/version.
- The 2008 MinneTAC architecture paper describes the organizer-provided AgentWare as the communication layer but does not provide a version or wire schema.
- The 2006 SICS paper describes the Java AgentWare API and SCMAgent framework, while saying the actual compact-binary Internet protocol is unspecified in that publication.

### 0.9.6 beta source mirror
- The public chadac/tacscm2015 mirror at fixed commit ed0b18008a4649fa8f454731d1248f29cff88997 identifies itself as TAC SCM AgentWare for Java 0.9.6 beta and says it improves TAC05 support. Source headers are dated 2005; SimClient declares client version 0.9.6. This is an inspectable client implementation, not proof of the 2008 tournament release.
- ServerConnection sends an 8-byte TACT header (ASCII TACT + four zero bytes). Each message is framed by a 4-byte big-endian Java int length and a BinaryTransport payload. Incoming frames use readInt/readFully; outgoing frames use writeInt/payload/flush.
- The payload is a Message envelope (sender, receiver, content) containing Transportable values. BinaryTransport uses tag-based compact-binary nodes/tables/primitive/string/alias values; it is not CBOR.
- Main defaults to localhost:6502 and supports serverPort override. Park's screenshot shows localhost:6582; since the port is configurable, this alone does not establish a different AgentWare version.
- SimClient sends AdminContent.AUTH with name, password, and client.version=0.9.6, then handles server.version capability negotiation. SCMInfo registers ActiveOrders, Ping, Alert, BankStatus, BOMBundle, ComponentCatalog, DeliveryNotice, DeliverySchedule, FactoryStatus, InventoryStatus, MarketReport, OfferBundle, OrderBundle, PriceReport, ProductionSchedule, RFQBundle, SimulationStatus, StartInfo, and ServerConfig.
- SCMAgent provides the base callbacks and bookkeeping for customer RFQs/orders, supplier offers/deliveries, factory and bank state, price/market reports, and daily simulation status.
- Source headers carry SICS noncommercial-use conditions. Do not infer unrestricted redistribution rights from the public mirror.

### Compatibility assessment
- The 2010 participant paper establishes that AgentWare was used in a 2008 competition entry, but not which release was used.
- The 0.9.6 beta source makes one client implementation's transport reconstructable, but does not prove that the 2008 package used the same header, framing, registry, or callbacks.
- The exact 2008 AgentWare archive/JAR, release number, official User Guide/Javadoc, and matching server-side Transportable registry remain unverified. Do not promote 0.9.6 beta behavior to normative TAC SCM-08 protocol rules.
- Detailed evidence is recorded in surimi-scm/research/agentware-2008-documentation-audit.md.
