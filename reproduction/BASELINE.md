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
| Build and test baseline | Not yet performed | Must not be reported as passing |
| TAC SCM-08 conformance | Not yet established | Requires primary-source and behavior audit |

## Next work

1. Inventory the engine, rules, protocol, RNG, markets, accounting, runner and tests.
2. Build a TAC SCM-08 requirement-to-code traceability matrix with evidence labels: primary source, code inspection, experiment, inference, or unknown.
3. Prioritize gaps that alter game outcomes: turn order, stochastic processes, customer RFQs, supplier quotations/allocation, production, settlement and scoring.
4. Establish executable baseline build/test results when a local build environment is available.
5. Make changes only with a cited requirement and a regression test.

Do not describe this project as a complete reproduction until the agreed completion criteria are met.
