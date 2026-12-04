# SDK

The Python SDK for TAC SCM-08 agents, the protocol specification and a
template agent.

| Path | Contents |
|---|---|
| `tac_scm_sdk/` | typed, immutable message records (`contracts`), canonical CBOR (`cbor`), framing (`transport`), the serve loop (`runtime`), catalog facts (`profile`); standard library only |
| `tac_scm_baselines/` | three transparent baseline policies (random, heuristic, rolling-horizon optimizer), as examples and opponents |
| `template/my_agent.py` | a minimal agent that plays legally, to start from |
| `PROTOCOL.md` | the stdio protocol, for an agent in any language |
| `schema/contracts-v0.5.0.cddl` | the closed schema of every message and event |

The current schema is `schema/contracts-v0.5.0.cddl`. `schema/contracts-v0.4.0.cddl` is retained as a historical prior schema and is not the current runner contract.
| `tests/` | SDK checks (`python -m pytest sdk/tests`) |

The SDK speaks `tac-scm-message/3` version `[3, 0, 0]` for the fixed
`tac-scm-08` profile; it needs Python 3.11 or later.

## Install

From the repository root, in a virtual environment:

```sh
python3.12 -m venv .venv && . .venv/bin/activate
pip install -r agents/requirements.txt ./sdk -e ./agents   # SDK, baselines and house agents
```

`pip install ./sdk` alone installs the SDK and the console scripts
`baseline-random`, `baseline-heuristic` and `baseline-optimizer`.

## Write an agent

An agent is an object with `act(observation) -> DayActionSet`, served by
`tac_scm_sdk.runtime.serve`:

```python
from tac_scm_sdk.contracts import DayActionSet, DayObservation, empty_action
from tac_scm_sdk.runtime import serve

class MyAgent:
    def act(self, observation: DayObservation) -> DayActionSet:
        return empty_action(observation)   # replace with a policy

raise SystemExit(serve(MyAgent()))
```

`template/my_agent.py` is a complete small policy (deliver, produce, bid,
buy). Make the file executable and play it against the house agents:

```sh
python runner/play_game.py --root 0 --out runs/t0 sdk/template/my_agent.py \
  baseline-heuristic iota-inspired-v1 narc-inspired-v1 minnetac-inspired-v1 botticelli-inspired-v4
```

Things worth knowing:

- The observation holds everything the agent may know that day; the SDK's
  `History` keeps earlier observations if the agent wants them. Ids, prices
  and quantities are integers (money in microcredits).
- `DayActionSet` validates itself on construction (id formats, unique ids,
  line limits, and a local supplier-RFQ count check). The TAC SCM-08 rule
  allows at most five RFQs per supplier/component pair per day, including
  zero-quantity probes. The current SDK check allows five positive RFQs plus
  one probe; this is a validation gap, not an expanded game rule. Keep the
  total at five or fewer. An invalid action raises `ContractError`; an
  uncaught exception ends the agent's game (`PROTOCOL.md` section 6).
- Each day's decision has a 15 s deadline (`rules/TIMING.md`); the SDK
  submits one final action per day.
- Frames from the runner may be large late in a game; the SDK reads up to
  32 MiB per frame and writes at most 2 MiB (the local runner's action-frame limit; CMU-ISR-08-117 does not specify this byte limit).

## Changes from earlier SDK versions

This SDK is the one the house agents are built against
(`tac-scm-message/3` records), published as source. Relative to its
predecessor, the schema id and version are `tac-scm-message/3`
`[3, 0, 0]`. Supplier reputation records now represent one supplier-agent
relationship (`reputation_id`, `supplier_id`, `agent_id`) shared across
that supplier's component lines; they no longer carry `component_id`.
Authoritative state stores supplier reputations separately from supplier
component-line state. Inventory items, schedule results, supplier offers
(`valid_day`, `reputation_exposure`), supplier orders (`down_payment`),
deliveries (`delivery_id`), customer orders (`delivery_day`) and
settlements (`settlement_id`, `penalty_count`) retain their existing
message fields. The read limit for frames from the runner is 32 MiB instead
of 2 MiB. The TAC SCM-08 supplier RFQ limit is five total per supplier/component/day,
including zero-quantity probes. The SDK constructor's current allowance is
more permissive than this rule; see the validation note above.
