# TAC SCM-08 server

The Rust workspace contains:

- `crates/engine-core`: deterministic game state machine and rule calculations.
- `crates/game-runner`: local six-agent process runner.

Only `tac-scm-08` is supported at runtime. There is no selectable legacy
profile or compatibility branch. The former `TAC_SCM_PROFILE` environment
selector is ignored; the runner always materializes the fixed profile.

## Build and test

Requires Rust 1.96 or later.

```sh
cd server
cargo build --release --locked
python3 scripts/build-test-baselines
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Run

The runner always uses the fixed TAC SCM-08 profile:

```sh
TAC_SCM_ACTION_DEADLINE_MS=15000 \
  target/release/tac-scm-game-runner one OUTPUT_DIR A1 A2 A3 A4 A5 A6
```

The `identity` command reports the fixed profile identity. There is no
runtime profile selector; `TAC_SCM_PROFILE` has no effect.

The runner's process transport is an implementation interface. It is not
claimed to be byte-compatible with the original TAC SCM-08 tournament server.
