# TAC SCM-08 runtime reset

- Date: 2026-12-03
- Repository: `flashingwind/tacscm-rs`
- Target: CMU-ISR-08-117, May 2008
- Runtime profile: `tac-scm-08` only

## Reason

The original fork contained a 2026 challenge implementation with draft-2 /
draft-3 runtime profiles and research-only historical branches. Keeping the
2026 path as a compatibility mode was contrary to the goal of reproducing
TAC SCM-08 independently. The runtime is therefore being converted in place
to one fixed 2008 target.

## Removed from runtime

- 2026 draft-2 and draft-3 profile identities and profile selection.
- Draft-3 profile switches and their selectable runtime path. The rules were
  re-derived from TAC SCM-08 instead: customer bids apply only to RFQs issued
  that day (including day zero), and each agent may send at most five RFQs per
  supplier/component per day, with zero-quantity probes counting toward five.
  No draft-3 one-delivery-line restriction or delivered-order retirement is
  retained.
- The 2026 supplier posted-price function.
- The 2026 weighted progressive supplier allocation implementation.
- The 2026 pro-rata final supplier down-payment refund and due-date-group
  largest-remainder shipment allocation.
- The 2026 daily-interest and inventory-close storage-charge arithmetic.
- The 2026 runtime profile selector and `planned-research` runner command.
- Challenge-specific module identities (`supplier-market-draft1`,
  `component-contracts-draft2`, `conformance-draft1`, and
  `contracts-draft2`) from runner semantic configuration and bootstrap
  messages. They are now named for the single 08 target.
- The draft-specific remote recovery label and shutdown-policy identity;
  optional remote reconnection is explicitly documented as local-runner
  transport behavior, not a TAC SCM-08 game rule.

The old challenge's supplier arithmetic helpers and tests were removed from
`arithmetic.rs`. The only runtime profile is checked in `GamePlan::validate`.
All research-only profile constructors, counterfactual variants, and their
profile-selection tests have been removed from the source. The runtime has one
fixed profile and no environment-driven profile selector.

## Replaced runtime behavior

- Profile identity is now `tac-scm-08`, revision 1.
- Runner semantic metadata and bootstrap messages use the 08-specific module
  identities `supplier-market-08`, `component-contracts-08`,
  `conformance-08`, and `contracts-08`; local shutdown metadata is named
  `local-runner-shutdown-policy/v1`.
- Financial rate materialization uses the 2008 whole-percent / half-step
  sample helpers rather than the former 2026 fine-grained rate draws.
- Expected/willing supplier capacity and normalized reputation now call the
  dedicated `supplier_market_08` integer-arithmetic helpers.
- Finance accrual and storage assessment use the 2008-style opening-balance
  and storage-assessment calculations.
- Supplier final settlement uses sequential ordinal partial shipment and
  retains the down payment; the pro-rata refund path is removed.
- Supplier RFQ pricing no longer calls the former posted-price function.
  The remaining historical-price helper is explicitly an approximation and
  must be replaced with the exact 2008 Section 4.6–4.7 procedure. Supplier
  RFQ allocation no longer uses randomized supplier ordering or the 2026
  weighted progressive allocator.

## Not yet a complete reproduction

Removing the 2026 code paths does not make the remaining engine automatically
conform to TAC SCM-08. Customer demand generation and bidding timing now follow the 2008 day boundary;
production, product/market parameters, capacity initialization and random
streams, supplier offer allocation, payment timing, observation/protocol
behavior, and other rules still require
source-by-source comparison and conformance tests. In particular, the current
supplier-market sequential allocation remains an approximation, not the full
reputation-tier and conflict-set algorithm.

No claim of full TAC SCM-08 equivalence is made until those remaining gaps are
implemented and tested.
