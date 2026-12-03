# TAC SCM-08 server

The Rust workspace contains:

- `crates/engine-core`: deterministic game state machine and rule calculations.
- `crates/game-runner`: local six-agent process runner.

Only `tac-scm-08` is supported at runtime. There is no selectable 2026 profile
or compatibility branch. Historical-rule hypothesis helpers used by tests are
compiled only under `cfg(test)`; they are not runtime profiles.

## Build and test

Requires Rust 1.96 or later.

```sh
cd server
cargo build --release --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Run

The runner accepts the fixed TAC SCM-08 profile:

```sh
TAC_SCM_ACTION_DEADLINE_MS=15000 \
  target/release/tac-scm-game-runner one OUTPUT_DIR A1 A2 A3 A4 A5 A6
```

The `identity` command reports the fixed profile identity. Setting
`TAC_SCM_PROFILE` is optional; if set, only `tac-scm-08` is accepted.

The runner's process transport is an implementation interface. It is not
claimed to be byte-compatible with the original TAC SCM-08 tournament server.
