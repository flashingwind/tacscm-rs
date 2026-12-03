# Local runner

`play_game.py` runs one local six-agent game using the repository's fixed
`tac-scm-08` runtime profile. `paired_set.py` runs a deterministic set of
roots with agents rotated through seats. This is a local process interface,
not a claim of compatibility with the original TAC SCM-08 tournament server.

```sh
python runner/play_game.py --root 3 --out runs/g3 AGENT_A AGENT_B AGENT_C AGENT_D AGENT_E AGENT_F

python runner/paired_set.py --out runs/set1 --roots 0 1 2 \
  AGENT_A AGENT_B AGENT_C AGENT_D AGENT_E AGENT_F
```

## Agent execution

Each seat can be a local executable or an image reference supported by the
runner. Container and process limits are local operational controls; they are
not part of the TAC SCM-08 game rules.

The runner fixes the engine profile to `tac-scm-08`. It does not offer
`tac-scm-2026-draft2`, `tac-scm-2026-draft3`, or research-profile selection.

## Output

- `play_game.py`: game plan, action transcript, result record and per-seat
  execution metadata under the output directory.
- `paired_set.py`: one game directory per root/seat rotation and an aggregate
  report.

The same root seed reproduces the same game plan and engine random streams.
This is the reproduction engine's deterministic randomization contract; it
has not been proven identical to the original TAC SCM-08 server's RNG stream.

See [server/README.md](../server/README.md) for build and run instructions and
[rules/PROFILE.md](../rules/PROFILE.md) for the sole supported profile.
