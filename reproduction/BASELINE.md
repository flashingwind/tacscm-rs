# TAC SCM reproduction baseline

## Repository identity

- Reproduction fork: https://github.com/flashingwind/tacscm-rs
- Upstream: https://github.com/rekrevs/tacscm-challenge
- Upstream release: v1.1
- Baseline commit: `3362f983429fbe579be5a5a2b88a7bca9cc8a289`
- Fork default branch: `main`
- License: MIT (the upstream `LICENSE` file is present in the fork)
- Verified: 2026-12-03 via GitHub repository and Git data APIs.

## Initial fork verification

The fork's `main` branch resolves to exactly:

`3362f983429fbe579be5a5a2b88a7bca9cc8a289`

The upstream-to-fork comparison at that commit reports:

- status: `identical`
- ahead_by: 0
- behind_by: 0
- total_commits: 0
- files changed: 0

Therefore the fork begins as an unchanged copy of upstream v1.1. No reproduction changes have been made yet.

## Scope and important limitation

Upstream describes this codebase as an independent reconstruction based on published 2007 rules. It explicitly does not claim exact reproduction of the original official TAC SCM server or competitions. This repository treats v1.1 as an implementation starting point, not as proof of TAC SCM-08 conformance.

The reproduction target is TAC SCM-08. Parameters from the separate surimi-scm project (including 365 game days and 480 factory minutes) must not be imported into this project.

## Verification status

| Item | Status | Evidence |
|---|---|---|
| Fork parent/source | Verified | GitHub API reports parent and source as `rekrevs/tacscm-challenge` |
| Default branch | Verified | `main` |
| Baseline commit | Verified | Branch HEAD SHA above |
| Initial fork equality | Verified | GitHub compare API: identical, zero commits ahead/behind |
| MIT license retained | Verified | `LICENSE` exists in fork tree |
| Full source tree inventory | Retrieved via GitHub API | Recursive Git tree |
| Local checkout | Not yet performed | No local clone in this execution |
| Initial fork build/test baseline | Not run at the unchanged upstream fork point | Historical initial-state note; current implementation snapshot below records CI verification |
| TAC SCM-08 conformance | Not yet established | Requires primary-source and behavior audit |

## Next work

1. Inventory the engine, rules, protocol, RNG, markets, accounting, runner and tests.
2. Build a TAC SCM-08 requirement-to-code traceability matrix with evidence labels: primary source, code inspection, experiment, inference, or unknown.
3. Prioritize gaps that alter game outcomes: turn order, stochastic processes, customer RFQs, supplier quotations/allocation, production, settlement and scoring.
4. Establish executable baseline build/test results when a local build environment is available.
5. Make changes only with a cited requirement and a regression test.

Do not describe this project as a complete reproduction until the agreed completion criteria are met.

## Earlier implementation snapshot — CI #89

This section records the current state after TAC SCM-08 reconstruction changes. It does not rewrite the initial fork baseline above.

- Earlier verified commit: `186d9105b477ba035906d4f5cc60eebf7f9cd602` (CI #89).
- Latest verified supplier-market code commit: `86476f73f04c6232fe9aceb02d4835239213337a` (CI #102, conclusion `success`).
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/build-test-baselines`: passed.
- `cargo test --workspace --locked`: passed; the job log reports 68 engine-core library tests, 1 plan-summary test, 15 game-runner library tests, and 16 runner integration tests (100 total, zero failures). The 16 integration tests include `mixed_frozen_python_baselines_complete_all_lifecycle_days` and `runner_messages_use_sdk_schema_v3_in_both_directions` is covered by the runner library tests.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- CI used the stable Rust toolchain 1.100.1 on Ubuntu 26.04.1.
- The Rust runner now sends and accepts `tac-scm-message/3` with schema version `[3,0,0]`, matching the Python SDK. Regression test: `runner_messages_use_sdk_schema_v3_in_both_directions`.
- The Clippy-only follow-up adds function-local allowances to existing `finalize` and `result_record_value` functions; no runtime behavior was changed by those allowances.

### What this verification does not prove

- No local Dropbox checkout or working-tree status was available in the execution environment; Dropbox sync remains unverified.
- The passing GitHub Actions run is a remote CI execution, not a local build performed in the author's Dropbox working copy.
- Passing tests do not establish complete TAC SCM-08 conformance. Exact supplier pricing and RFQ allocation are still incomplete; see `SUPPLIER-MARKET-08-REIMPLEMENTATION.md` and `SUPPLIER-MARKET-08-WEB-TEXT-AUDIT-2026-12-04.md`.
- The CBOR/stdio and optional TCP transports remain local adapters, not verified compatibility with the original Java AgentWare protocol.
- The original CMU-ISR-08-117 PDF has not yet been obtained and visually checked; OCR-indexed equation transcriptions remain provisional where symbol layout matters.

## Post-#89 supplier-market changes

The changes below are now verified by CI #101 at code commit `424ce7ee130db4167d7b9870a2d66fb01b400f5c`:

- CI #101: [run 47268207744](https://github.com/flashingwind/tacscm-rs/actions/runs/47268207744), conclusion `success`.
- `cargo fmt --all -- --check`: passed.
- `python3 scripts/build-test-baselines`: passed.
- `cargo test --workspace --locked`: passed (73 engine-core tests, 1 plan-summary test, 15 game-runner library tests, 16 runner integration tests; zero failures).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- The test log confirms both supplier-market runtime tests and the synthetic Eq. (24)/earliest-complete helper fixtures passed.

The latest verified code commit `86476f73f04c6232fe9aceb02d4835239213337a` adds a regression assertion that an earliest-complete offer retains the same unit price as its corresponding on-date offer. CI #102 ([run 47278036085](https://github.com/flashingwind/tacscm-rs/actions/runs/47278036085)) passed format, frozen baseline generation, all workspace tests, and Clippy.
- Added RFQ quantity-stage model (`q_r`, `q'_r`, capacity partial), Section 4.5 reputation-exposure calculation, and connected these to supplier offer generation.
- Replaced per-RFQ independent Complete checks with a shared daily-capacity/reputation-tier scheduler; Complete offers carry the original on-date offer price.
- These changes are partial conformance scaffolding. The runtime still assumes `q'_r=q_r` for price-eligible RFQs, uses historical approximate pricing, and uses sequential on-date allocation. Exact conflict-set detection and Eq. (24) partial allocation remain unintegrated.


## Original source transcription verification — 2026-12-04

The historical note above stating that the original CMU-ISR-08-117 PDF had not yet been obtained is superseded by the later full-PDF verification:

- The attached original PDF contains 26 PDF pages, including four front-matter pages; the report body is printed pages 1–22.
- All 26 pages were rendered and inspected. Equations (1)–(27) and Tables 1–7 in the Markdown transcription were visually checked against the original page images.
- PDF SHA-256: `d52d4138a94570a5f20476004c472b231396e904aac15a7932ba5e6d0073a4af`.
- The Markdown transcription is maintained in the private `flashingwind/surimi-scm` repository at [`original-specifications/tac-scm-08-source-transcription.md`](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md).
- This closes the transcription image-check gap only. It does not establish runtime conformance or change the implementation/test status recorded above.
