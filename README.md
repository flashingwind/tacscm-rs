# TAC SCM-08 reproduction

This repository is dedicated to reproducing the 2008 Trading Agent Competition
Supply Chain Management Game described in CMU-ISR-08-117 (May 2008).

There is one runtime profile: `tac-scm-08`. The former 2026 challenge profiles,
rule switches, supplier posted-price path, weighted supplier allocator,
pro-rata supplier settlement, and 2026 finance/storage calculations have been
removed from the runtime engine. There is no 2026 compatibility mode.

This is an independent implementation, not the official TAC SCM server. The
engine is still under reconstruction; a profile name or a passing build does
not imply full conformance.

## Repositories and source

- Target specification: John Collins et al., *The Supply Chain Management Game
  for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008.
- Public copy:
  https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition
- Original codebase used as a starting point: `rekrevs/tacscm-challenge`
  v1.1, commit `3362f983429fbe579be5a5a2b88a7bca9cc8a289`.
- This repository: `flashingwind/tacscm-rs`.

## Build and test

Requires Rust 1.96 or later.

```sh
git clone https://github.com/flashingwind/tacscm-rs.git
cd tacscm-rs/server
cargo build --release --locked
python3 scripts/build-test-baselines
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

GitHub Actions runs formatting, workspace tests, and Clippy on changes under
`server/`.

## Runtime profile

- Profile ID: `tac-scm-08`
- Profile revision: 1
- Game length: 220 days
- Manufacturers: 6
- Factory capacity: 2,000 cycles per day
- Components: 10
- Products: 16
- Suppliers: 8

The complete standard parameters and their evidence status are in
[`rules/PROFILE.md`](rules/PROFILE.md). The rule source and transcription
policy are in [`rules/RULES.md`](rules/RULES.md).

## Implementation status

The runtime profile is fixed to TAC SCM-08. The engine still contains
independent reconstructions that have not all been proven against the 2008
specification. Supplier market work is in progress:

- TAC SCM-08 customer RFQ issue-day bidding, including day zero;
- customer demand-trend recurrence has source-derived regression tests;
  the quantity-scaled late-penalty calculation matches SICS 0.8.18 source
  behavior, while 2008 MinneTAC-specific confirmation remains open; the
  bootstrap trend maximum matches 1/0.95;
- TAC SCM-08 limit of five supplier RFQs per agent/supplier/component/day,
  counting zero-quantity probes;
- integrated integer-arithmetic helpers for expected/willing capacity and
  normalized reputation; exact free/available-capacity handling for the
  multi-request on-date allocator remains incomplete;
- supplier reputation state is now one supplier-agent account shared across
  all component lines for that supplier; the shared-account regression test
  passes in CI #89;
- isolated candidate supplier pricing-availability and Equation (10) helpers
  have arithmetic tests, but are not integrated; the Equations (11)-(14)
  transcription remains provisional pending PDF glyph/summation verification;
- legacy challenge supplier posted-price and weighted-allocation code removed;
- isolated Eq. (24) conflict-set allocation has test fixtures but is not yet
  integrated into the on-date market allocator; quantity stages and reputation
  exposure are now wired into RFQ offers;
- earliest-complete offers now use a shared daily-capacity/reputation-tier
  scheduler and retain the corresponding on-date offer price (CI #101 pending);
- exact tier-wise price optimization, positive reserve-price quantity
  reduction, conflict-set detection/iteration, and exact on-date partial
  allocation remain to be implemented and tested against the published tables;
- runner semantic/bootstrap identities are now 08-specific; the CBOR/stdio
  and optional TCP transports are local adapters, not the original Java
  AgentWare communication interface.

See [the reset record](reproduction/ENGINE-RESET-TAC-SCM-08.md),
[the compatibility audit](reproduction/TAC-SCM-08-GAP-AUDIT.md), and
[the supplier-market implementation plan](reproduction/SUPPLIER-MARKET-08-REIMPLEMENTATION.md).

## License

MIT. Preserve the upstream license and copyright notices.

## Latest CI verification

GitHub Actions run [#89](https://github.com/flashingwind/tacscm-rs/actions/runs/47247633783) passed on 2026-12-04 for commit `186d9105b477ba035906d4f5cc60eebf7f9cd602`.

- `cargo fmt --all -- --check`: passed.
- `python3 scripts/build-test-baselines`: passed.
- `cargo test --workspace --locked`: passed (100 Rust unit/integration tests; includes the 6-agent, 220-day lifecycle test and runner schema-v3 regression).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.

This verifies the current reconstruction's internal build/test checks; it does not establish full behavioral equivalence with the 2008 MinneTAC server or compatibility with the original AgentWare wire protocol.

## Current unverified supplier-market changes

The last fully verified commit remains `186d9105b477ba035906d4f5cc60eebf7f9cd602` (CI #89). Subsequent supplier-market changes are committed on `main` but not yet fully verified:

- Current head under test: `424ce7ee130db4167d7b9870a2d66fb01b400f5c`.
- CI #101: [run 47268207744](https://github.com/flashingwind/tacscm-rs/actions/runs/47268207744); format and Python baseline generation passed; workspace tests were running and Clippy pending at the last check.
- Quantity-stage model and Section 4.5 reputation-exposure helper are connected to `clear_supplier_rfqs`.
- Complete alternatives use a shared residual-capacity scheduler, reputation tiers, and the corresponding on-date price.
- The runtime still uses the historical price approximation, assumes q'_r=q_r for price-eligible RFQs, and retains sequential on-date allocation. Exact conflict-set allocation is not integrated.
