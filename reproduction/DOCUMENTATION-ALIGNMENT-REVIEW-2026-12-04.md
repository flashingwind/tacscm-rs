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
- The Dropbox working copy reported HEAD `54f2b65ee44af549f5211638d04e737878f9a1a1`, while GitHub `main` had already advanced 17 commits beyond it at the comparison checkpoint and still contained the old submodule state. It was not safe to overwrite that stale copy. Changes were made directly to GitHub `main`; Dropbox synchronization is not confirmed.
- This review report records findings and corrections. It is not an author approval or an author decision register.
