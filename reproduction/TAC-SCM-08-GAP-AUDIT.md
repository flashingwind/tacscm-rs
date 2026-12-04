# TAC SCM-08 compatibility gap audit

> **Historical scope:** This audit records the initial compatibility review of the upstream `rekrevs/tacscm-challenge` v1.1 code before the TAC SCM-08 runtime reset. Statements describing the former 2026 profile or upstream behavior are historical findings, not descriptions of the current `flashingwind/tacscm-rs` branch. For the current runtime, see [ENGINE-RESET-TAC-SCM-08.md](ENGINE-RESET-TAC-SCM-08.md), [SUPPLIER-MARKET-08-REIMPLEMENTATION.md](SUPPLIER-MARKET-08-REIMPLEMENTATION.md), and [the current rules](../rules/RULES.md).


- Audit date: 2026-12-03
- Repository baseline: `flashingwind/tacscm-rs`
- Upstream implementation baseline: `rekrevs/tacscm-challenge` v1.1
- Baseline source commit: `3362f983429fbe579be5a5a2b88a7bca9cc8a289`
- Current profile documented by upstream: `tac-scm-2026-draft3`, revision 1
- Engine semantic version documented by upstream: `tac-scm-engine-core/0.5.1`
- Status: historical audit of the pre-reset upstream baseline. It records why the original 2026 challenge implementation could not be treated as TAC SCM-08; subsequent removal work is tracked in [ENGINE-RESET-TAC-SCM-08.md](ENGINE-RESET-TAC-SCM-08.md).

## Executive finding

**This document describes the upstream baseline before the TAC SCM-08-only reset.** It is retained as an audit trail, not as a description of the current runtime profile.

The selected codebase is not an implementation of TAC SCM-08. Its own README says it is a reconstruction based on published game specifications and makes no claim to reproduce the original game server or competitions exactly. Its normative rules describe a 2026 challenge profile. The upstream `rules/CHANGES.md` explicitly compares that profile with a **published 2007 TAC SCM rules document**, not a TAC SCM-08 specification.

Consequently, v1.1 is useful as a source-code starting point and as an executable model of a related TAC SCM ruleset, but it cannot be treated as the TAC SCM-08 reference implementation. No claim about exact 2008 behavior should be inferred from the current repository's 2007 comparison table.

## Evidence inspected

- `README.md`: identifies a 220-day PC-manufacturer game and explicitly disclaims exact reproduction of the original server/competitions.
- `rules/RULES.md`: normative rules identify profile `tac-scm-2026-draft3`; six agents; 220 days; ten components; sixteen products; eight suppliers.
- `rules/PROFILE.md`: constants for profile revision 1 and engine 0.5.1.
- `rules/CHANGES.md`: explicitly lists preserved, clarified, changed and new behavior versus the published 2007 rules document.
- `rules/TIMING.md` and `sdk/PROTOCOL.md`: define the 2026 challenge's process transport, action deadlines, CBOR framing and default behavior.
- `server/crates/engine-core/src/historical.rs`: module header says the historical counterfactuals are independently specified research contracts, not translations of a historical server, and the challenge profile never uses them.
- `server/crates/engine-core/src/random.rs`: implements named streams and exact inverse-CDF Poisson sampling; the tests include a named-stream namespace vector.
- `server/crates/game-runner/src/lib.rs`: runner identifies a framed-CBOR stdio transport and six-process runner.

## Confirmed differences from the published 2007 rules

The following are not inferred from code style; they are explicitly classified in upstream `rules/CHANGES.md`. Whether any individual item also differs from TAC SCM-08 remains to be checked against 2008 primary materials.

| Area | Upstream's stated relationship to 2007 rules | Consequence for TAC SCM-08 reproduction |
|---|---|---|
| Supplier price formation | Changed: one posted price per line and due day; requests in a batch do not move it | Do not use as original supplier pricing without 2008 evidence |
| Supplier allocation | Changed: deterministic weighted progressive filling by request size and reputation cubed | Must recover and implement the target allocation mechanism |
| Supplier final settlement | Changed: undelivered quantity is cancelled and down payment refunded pro rata | Must verify terminal order/down-payment behavior |
| Storage formula and timing | Changed in addition to clarification: annual rate / 220 on inventory at each day's close | Verify exact historical formula, rounding and charge timing |
| Random streams | New: named streams derived from a root seed | Treat as implementation-specific determinism, not proof of original RNG |
| Action timeout and recovery | New: recorded empty default action and slot continuation/elimination rules | The challenge runner policy is not automatically the tournament server policy |
| Protocol | New: typed daily observation/action and transport-independent protocol | Preserve only if compatible with the intended server interface; otherwise build an adapter |
| Event log and replay | New: canonical events, state commitments and action replay | Useful engineering infrastructure, not historical game semantics |
| Ledger | New: balanced transactions with reason and cause | Can be useful internally, but not an original wire/API guarantee |
| Day numbering and terminal actions | Clarified: 0..219, with actions whose first effect falls after day 219 rejected | Verify exact 2008 end-of-game boundary behavior |
| Customer late penalties | Clarified: start day after due date; fifth penalty cancels before same-day staged delivery is accepted | Verify penalty start, cap and phase ordering |
| Bank rates and interest | Clarified: loan rate sampled 600..1200 bps, deposit half; simple daily interest annual/220 | Verify sample distribution, rate relation, daily calculation and rounding |
| Supplier planning/capacity feasibility | Clarified/changed: iterative expected/willing capacity and cumulative multi-day feasibility | Compare to original supplier planning and order acceptance |
| Factory scheduling | Clarified: day d schedule executes d+1; atomic line execution ordered by priority and line id | Verify production/delivery timing, priority and partial execution semantics |

The full upstream change list remains authoritative for what this reconstruction itself claims to differ from the 2007 document. This audit does not silently re-label 2007 behavior as 2008 behavior.

## Confirmed implementation boundaries

1. The main challenge profile uses the 2026 profile. Its rules document says so directly.
2. The `historical.rs` code is research-only. Its module documentation expressly says it is not a translation of a historical server and cannot establish equivalence.
3. In particular, `historical_supplier_price` is described in source as a deterministic observable approximation. It is not evidence that the original TAC SCM supplier pricing function has been recovered.
4. The process runner and CBOR protocol implement the 2026 challenge transport. They should not be mistaken for the original TAC SCM-08 tournament communication protocol.
5. The fork's initial `main` HEAD was verified equal to upstream commit `3362f983429fbe579be5a5a2b88a7bca9cc8a289`; the first reproduction documentation commit is separate and does not alter engine code.

## Compatibility disposition

### Reusable provisionally

- Rust project structure and build workspace.
- General game-state organization and six-agent orchestration, subject to validation.
- Catalog data for components/products/BOM, subject to exact comparison with 2008 source.
- Integer arithmetic helpers and test patterns, subject to matching historical arithmetic.
- Event/replay/test infrastructure as optional internal tooling, not as historical semantics.
- Agent runner abstractions, if an adapter can reproduce the actual target protocol and timing.

### Must be revalidated or replaced before claiming compatibility

- Supplier pricing, reputation-tier RFQ selection, conflict-set allocation and earliest-complete alternatives. Capacity planning has matching recurrences in the current code and needs equation-level verification rather than wholesale replacement.
- Supplier reputation and settlement/refund rules.
- Finance sampling, daily interest, storage rate and charge formula.
- Customer demand/RFQ generation, award tie-breaking, penalty timing and payment.
- Production and delivery scheduling/phase order.
- Random number generator, seed handling and independent stochastic process streams.
- Game protocol, observation fields, action semantics, timeout behavior and tournament process lifecycle.
- Final scoring and all day-219 boundary conditions.

### Not yet established

- Whether TAC SCM-08 differs from the published 2007 rules in any of the rows above.
- The authoritative 2008 values, equations, probability distributions, tie-breaking and phase order.
- Exact original server protocol and message timing.
- Original random number generator/process stream behavior.
- Whether any official 2008 server implementation or sufficiently complete reference traces are available.

## Required next evidence

1. Acquire and catalog TAC SCM-08 primary rule/specification documents and competition instructions. Record document identity, version/date, page and exact citation for every rule.
2. Cross-check the 2008 documents against the published 2007 rules rather than assuming they are identical.
3. Inspect available historical source code only as corroboration; distinguish server code from agent SDK/client code.
4. Build a requirement-to-source matrix. Every value or algorithm must be tagged as primary-source, implementation-confirmed, experimentally observed, inferred or unknown.
5. Only then decide whether the current engine should be adapted incrementally, have specific subsystems replaced, or be retained only as a scaffolding.

## Non-goals and safeguards

- Do not import the surimi-specific 365-day calendar or 480-minute factory capacity.
- Do not describe the 2026 draft3 profile or research-only historical functions as TAC SCM-08.
- Do not label a behavior “official” based solely on the 2007 published rules or the current independent reconstruction.
- Do not modify the upstream repository.
- Preserve the MIT license and upstream copyright notices.


## TAC SCM-08 primary specification located

The initial discovery checkpoint for the primary specification used a hosted public copy:

- John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne and Sverker Janson, **The Supply Chain Management Game for the 2008 Trading Agent Competition**, CMU-ISR-08-117, May 2008.
- Discovery-only mirror: https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition
- The mirror identifies the document as the TAC SCM-08 specification and states that 2008 had no changes from 2006/2007 except corrections to a few formulas in Section 4. It is not the project's authority.

**Superseding source verification (2026-12-04):** the original PDF from the official CMU report archive was rendered and inspected across all 26 PDF pages. Equations (1)–(27) and Tables 1–7 were visually checked against the original page images. Its SHA-256 is `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`. The official CMU PDF is the authority; the private Markdown transcription is the working text. See [SUPPLIER-MARKET-08-FORMULAS.md](SUPPLIER-MARKET-08-FORMULAS.md), [SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md](SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md), and [BASELINE.md](BASELINE.md) for transcription verification details.

### Directly confirmed 2008 rules relevant to this codebase

The 2008 specification's supplier model is substantially more specific than a generic batch allocator:

- Suppliers collect all RFQs received during the day and process them together at day's end.
- Suppliers use expected future capacity and reserve capacity for future business; available capacity is derived from current inventory, free capacity over future days and future commitments.
- Reputation is based on quantities offered versus quantities purchased, with separate acceptable purchase ratios for single-source CPUs and multi-source components, plus an initial endowment and daily recovery.
- Supplier pricing is based on demand-to-supply pressure and reputation. The document defines the price formula in Section 4.6 and distinguishes actual capacity from expected capacity.
- Offer processing is a multi-stage procedure: select winning RFQs and set prices; allocate capacity for partial offers; then, where possible, allocate earliest-complete offers. The objective is approximately revenue-maximizing and the specification gives explicit constraints and worked examples.
- Supplier production capacity follows a mean-reverting random walk. Existing orders are prioritized when capacity falls short; shipments are complete except for partial exhaustion on the final day.

These are primary-specification facts, not yet a full implementation audit. They establish that the current 2026 profile's changed supplier mechanism cannot be accepted as TAC SCM-08 behavior.

### High-confidence incompatibility: supplier market

| TAC SCM-08 specification | Current v1.1 reconstruction |
|---|---|
| Dynamic supplier prices based on demand/supply pressure, capacity and reputation; Section 4.6 formulas | Posted price per supplier line and due day; RFQs in the same batch do not move price |
| Multi-stage RFQ selection and allocation; reputation-ordered winning RFQs, partial offers and earliest-complete offers | Deterministic weighted progressive filling by request size and reputation cubed |
| Expected capacity, willing capacity, free capacity, commitments and inventory across future due dates | Different deterministic planning/allocation approximation |
| Historical supplier capacity random walk | Named-stream deterministic draw implementation; exact equivalence not established |
| End-of-game supplier partial shipments and original payment handling | Current reconstruction refunds undelivered down payment pro rata; upstream labels this as changed |

**Disposition:** supplier market must be treated as a major replacement/reimplementation candidate, not a small parameter adjustment. Rebuild from the TAC SCM-08 equations and algorithm descriptions, including the corrected 2008 Section 4 formulas, and add worked-vector tests from the specification.

### Important restraint

The 2008 document's statement that only Section 4 formulas were corrected relative to 2007 does not authorize copying every current 2026 rule as historical behavior. The v1.1 `CHANGES.md` explicitly records intentional departures from the published 2007 rules; each such departure still requires reconciliation against the actual 2008 document. The supplier market is the first confirmed high-impact mismatch. Other differences remain to be checked section by section.
