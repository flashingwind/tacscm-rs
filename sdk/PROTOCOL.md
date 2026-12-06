# Local runner agent protocol

This document specifies the repository's local development runner adapter,
not the original TAC SCM-08 tournament agent protocol. It is an implementation
transport used to exercise the current reconstructed engine. The original
2008 interface still requires separate source verification and implementation.

The wire representation uses **RFC 8949 (2020), the current CBOR standard**, as
its normative CBOR base. This is a deliberately restricted application profile
using deterministic encoding; it is not an implementation of every CBOR data
type or feature. It is a newly specified local protocol, not a reconstruction
of the 2008 AgentWare wire format, and no AgentWare interoperability is
required or claimed.

The 2008 source says that the format and content of agent/server messages are
available in the software documentation, but it does not include that wire
schema in the game specification. The AAAI-08 competition page confirms a
TCP-based agent-programming interface. Separately, the 2006 SICS paper
identifies the Java AgentWare API as the TAC SCM agent API and says the actual
compact-binary Internet protocol remains unspecified. These references
establish the historical interface context, not the exact 2008 wire format.
This Rust CBOR/stdio/TCP interface is a local development adapter; its TCP
transport does not establish compatibility with the original AgentWare
framing or message schema. Exact mapping remains unverified until the
2008 software documentation/source is available.

Historical references:
- AAAI-08 Trading Agent Competition page: https://www.aiinternational.org/Conferences/AAAI/2008/aaai08trading.php (states that agents communicate with the TAC SCM server through a TCP-based agent-programming interface).
- Eriksson, Finne, and Janson, “The Trading Agent Competition — The Game,” AI Communications 19(1), 2006, Section 4.2, p. 7: https://citeseerx.ist.psu.edu/document?doi=6bf53da509fe789d460643a64bb4a89ecdd7a436&repid=rep1&type=pdf#page=7 (describes Java AgentWare and says the compact-binary Internet protocol remains unspecified).
- Park, “Development of Automated Trading Agent in Real-Time Supply Chain Environment,” 2010, §4, p. 4287: https://koreascience.or.kr/article/JAKO201008054533120.pdf (documents DAUTAC2008 using the organizer-provided AgentWare, Java 1.4+, scmaw.jar, aw.conf, and a local server; it does not identify the AgentWare version).
- Public mirror of SICS AgentWare for Java 0.9.6 beta (fixed commit ed0b18008a4649fa8f454731d1248f29cff88997): https://github.com/chadac/tacscm2015/tree/ed0b18008a4649fa8f454731d1248f29cff88997 (source updated in 2005 and README says TAC05 support; useful as a recoverable client implementation, not proof of the 2008 release).

### Closest inspectable client implementation (not a 2008 release identification)

The 0.9.6 beta mirror's ServerConnection.java sends an 8-byte TACT header, then exchanges 4-byte big-endian int lengths followed by BinaryTransport payloads. The payload contains a Message envelope (sender, receiver, content) and Transportable objects; BinaryTransport is a tag-based compact-binary encoding, not CBOR. Main.java defaults to localhost:6502 and allows serverPort configuration. Park's DAUTAC2008 screenshot shows localhost:6582; because the port is configurable, this does not by itself prove a version difference.

SimClient authenticates with AdminContent.AUTH fields name, password, and client.version=0.9.6, then negotiates server.version capabilities. SCMInfo registers the SCM Transportable types, including ActiveOrders and Ping. SCMAgent supplies the market, order, inventory, factory, bank, and daily lifecycle callbacks. The mirror's SICS headers state noncommercial-use conditions; the mirror is not an unrestrictedly redistributable official 2008 package.

The exact 2008 AgentWare archive, version, official User Guide/Javadoc, and matching server-side registry remain unverified. See the detailed repository research note in surimi-scm: research/agentware-2008-documentation-audit.md.
- TAC SCM SourceForge project page: https://sourceforge.net/projects/tacscm/ (describes a Java-based game server and agent-development library; the code-browse endpoint was not accessible during this audit).

How an agent talks to this local runner, in enough detail to write an agent in
any language. The Python SDK in this directory implements it
(`tac_scm_sdk.transport`, `tac_scm_sdk.runtime`); the closed shape of every
message is `schema/contracts-v0.5.0.cddl`. The game itself (what the commands
do, prices, capacities, penalties) is in `rules/`.

Identifiers: message schema `tac-scm-message/3` version `[3, 0, 0]`; event schema `tac-scm-event/4`; transport
`tac-scm-framed-cbor-stdio/1`. The runner in `server/` is the reference implementation of this local adapter.

## 1. Local stdio mode (one process per game)

In this local stdio mode, the runner starts each of the six agents as an
executable, once per game. It writes messages to the agent's standard input
and reads the agent's messages from its standard output. Standard error is
captured (up to 64 KiB) and otherwise discarded; it is the place for logging.
The agent does not open a network connection in this mode and keeps no state
between games.

The runner may pass these arguments, which an agent may use or ignore but must
accept, and an agent must also tolerate arguments it does not know:

| Argument | Meaning |
|---|---|
| `--campaign-id ID` | the series of games this game belongs to |
| `--artifact-digest HEX` | SHA-256 of the agent's executable |
| `--instance-id ID` | the seat's instance name in the schedule |
| `--block-index N` | the game's root index in the series (a seed source) |

`--block-index` is an agent-side seed coordinate. In the runner's planned mode, `ROOT_SEED_HEX` is supplied as a separate argument and `--block-index` is passed separately to each agent; the runner does not derive the engine root seed from the block index.

The agent learns its own id (`agent-a` .. `agent-f`, by seat) from the
messages. Seats are anonymous: nothing tells an agent who its opponents are.

## 2. Framing

Every message in either direction is one frame: a 4-byte unsigned big-endian
length, then exactly that many bytes holding one CBOR data item. There is no
other delimiter, header or padding.

| Direction | Limit |
|---|---|
| agent to runner | 2 MiB per frame (local runner limit; this size limit is not specified in CMU-ISR-08-117). A longer frame ends the agent's game (section 6). |
| runner to agent | no separate local runner frame-size cap is configured for this direction. An observation grows with the agent's open positions; the SDK reads frames up to 32 MiB, far above any observation seen in a 220-day game. A reader in another language should not impose a smaller limit. |

## 3. RFC 8949 deterministic CBOR profile

Every item uses deterministic encoding as defined by RFC 8949
section 4.2.1. This application profile permits only definite-length items,
preferred (shortest) integer and length arguments, byte strings, NFC-normalised
UTF-8 text strings, arrays, text-keyed maps, booleans, and null. Map keys are
ordered by encoded-key length first and then bytewise lexicographic order.
Duplicate map keys, tags, indefinite-length items, floating-point values, and
unsupported simple values are forbidden. NFC normalization is an additional
application-profile restriction; it is not a requirement imposed by RFC 8949
itself.

Money is an integer number of microcredits (1 credit = 1,000,000
microcredits); fractions of a million (ppm) or a billion (ppb) are integers.
Maps are closed: an unknown or missing key makes a message invalid. A key
whose value is absent is written explicitly as `null` where the schema
allows it, never omitted, except the optional envelope keys below.

The Python SDK rejects non-NFC text and non-deterministic encodings. The Rust
runner verifies deterministic round-trip encoding and rejects duplicate keys,
but its current text decoder does not independently check NFC normalization.
That is a known implementation-conformance gap; messages sent to the runner
must still use NFC text. Do not treat the profile as fully enforced by both
implementations until this check is added and tested.

`digest(x)` is SHA-256 of the canonical encoding of `x`.

## 4. The envelope

Every frame holds one message map:

| Key | Value |
|---|---|
| `schema_id` | `"tac-scm-message/3"` |
| `schema_version` | `[3, 0, 0]`; a receiver rejects any other major version |
| `game_id` | the game's id, copied from the runner's messages |
| `message_id` | unique in the game; the SDK uses `message/{agent_id}/{day}/{sequence}` |
| `sender_role` | `"manufacturer"` for an agent; `"engine"` or `"runner"` towards the agent |
| `sender_id` | the agent's own id in its messages |
| `recipient` | `"runner"` in the agent's messages; the agent's id in messages to it |
| `game_day` | the day (0..219); required on an action message |
| `phase` | `"action-window"` on an action message |
| `sender_sequence` | strictly increasing per sender (gaps allowed) |
| `causation_id` | optional |
| `final_submission` | optional, only on an action message (section 5) |
| `payload_digest` | `digest(payload)`, 32 bytes |
| `payload` | one typed payload map; its `type` key names it |

## 5. Message sequence

```
runner -> agent   game-bootstrap               once, before day 0
for each day 0 .. 219:
  engine -> agent   day-observation            exactly one per agent and day
  agent  -> runner  day-action-set             one or more revisions
  runner -> agent   action-receipt             one per frame received
  engine -> agent   action-committed           the action that counted
engine -> agent   game-finished                final scores
runner closes the agent's standard input; the agent exits
```

- **game-bootstrap**: the game definition, profile, the agent's id and seat,
  the roster and the public configuration (catalog, bill of materials,
  supplier mapping, factory parameters).
- **day-observation**: everything the agent may know that day: cash and own
  ledger entries, inventories, last day's production and delivery results,
  own supplier RFQs, offers, orders, deliveries and reputation, today's
  customer RFQs, new and active customer orders, settlements, the disposition
  of yesterday's action, the daily price report, the periodic market report
  and the agent's default history. It is sufficient on its own: an agent
  that kept no memory could still act.
- **day-action-set**: the complete replacement for the day (not a patch):
  `agent_id`, `observation_id` (from the day's observation), `day`,
  `revision` (1, 2, ... for successive candidates of the same day), and five
  arrays, all present, empty meaning no action:

  | Array | Record | Bound |
  |---|---|---|
  | `customer_offers` | command id, customer RFQ id, unit price | at most one per RFQ; only today's RFQs accept offers |
  | `supplier_rfqs` | command id, own RFQ id, supplier, component, quantity (0 = price probe), due day, maximum unit price or null | at most five total RFQs per supplier-component pair and day, including zero-quantity probes |
  | `supplier_orders` | command id, supplier offer id | at most one per alternative group |
  | `production_schedule` | line id, priority, product, positive quantity | at most 256 lines |
  | `delivery_schedule` | line id, priority, customer order id, the order's full quantity | at most 4096 lines; at most one per customer order |

  Agent-chosen ids (command, line, own RFQ ids) match
  `[a-z0-9][a-z0-9._-]{0,31}` and are unique within the action set.
- **action-receipt**: the revision and digest the runner received, whether the
  candidate is valid, and structural errors.
- **action-committed**: the digest of the action that counted for the day,
  its cause (`agent-submission`, or the default's cause: `timeout`,
  `process-exit`, `resource-limit`, `transport-error`, `missing`) and, for
  every command and line, whether it was accepted or rejected and why.
- **game-finished**: termination status and the six final scores. Each score entry contains agent_id and cash_microcredits, the final bank balance after terminal settlement. Entries are sorted by agent_id, not by score. The runner reports all balances; it does not select a winner or apply a tie-break.

A command that is well formed but economically impossible (an expired offer,
too few components, too few cycles) is rejected alone; the rest of the action
still counts, and the rejection is reported in `action-committed`.

### Schedule execution

- Delivery lines execute before production lines. Each schedule is ordered by ascending \`(priority, line_id)\`.
- A delivery line is atomic: it executes only when the referenced order is open, the quantity equals the order's full quantity, and enough finished PCs are already in inventory. Otherwise the entire line is rejected; the engine does not ship a partial quantity.
- A production line is also atomic. It executes only when all four required components are available for the full requested quantity and the complete cycle requirement fits in the remaining 2,000-cycle daily capacity. If not, the entire line is rejected and later lines are still considered.
- PCs produced during the day and components delivered by suppliers during the day enter usable inventory at inventory close. They cannot be used for a shipment or production earlier in that same day's factory execution; they are available on the following day.

## 6. Deadlines and defaults

- The runner starts all six agents, sends the bootstrap, waits a short
  startup grace, then sends day 0's observation. The tournament's values
  (deadline, startup grace) are in `rules/TIMING.md`; the runner's defaults
  are a 15 s window and a 250 ms grace.
- A day's window opens when the observation is sent and lasts the action
  deadline (15 s); time still spent on the previous day counts against it.
  Until the cutoff the agent may send further revisions; the highest valid
  revision received before the cutoff counts, and a revision not higher than
  the current candidate's is ignored. Message ids are unique for the whole
  game: resending identical bytes is ignored. An action
  message with `final_submission: true` gives up the rest of the window (the
  SDK always sets it); the day ends early once every agent has done so.
- At most 16 frames per agent and window.
- No valid candidate by the cutoff: the agent's action for the day is the
  default, an empty action set, with cause `timeout`; the agent continues the
  next day.
- These end the agent's game, with the empty default for every remaining day:
  exiting or closing its output; a frame over 2 MiB or a 17th frame in one
  window; a frame that is not a valid action message for the current
  observation (bad CBOR, wrong schema, game, sender, recipient, phase, digest,
  agent, or revision 0); a reused message id with different bytes. An action
  for an earlier day or an earlier observation is only ignored. On the day it
  happens, a valid candidate already received still counts (not after a
  reused message id).
- A structurally invalid action set (an id outside the id pattern, ids not
  distinct across all commands and lines, more than 256 production or
  4,096 delivery lines, a repeated supplier, component and `rfq_id`) is
  malformed: the runner rejects it before the engine, like the cases above
  (`rules/TIMING.md` section 4). The SDK's `DayActionSet` refuses all of
  them on construction, and is stricter on `rfq_id` (distinct per
  supplier).
- After `game-finished` the runner closes the agent's input; an agent still
  running after the shutdown grace is killed.

The runner's clock alone decides what arrived in time; replays use the
recorded actions and never rerun agents.

## 7. Remote play (not used in this edition)

The runner can also serve one game over TCP (`tac-scm-game-runner serve`),
with the same frames inside a session protocol (`tac-scm-session/1`): the
first frame authenticates a seat with a per-seat token, later frames wrap one
`tac-scm-message/3` item each, with the same 2 MiB bound on the agent's
frames. A non-loopback bind requires TLS terminated in front of the server.
The server also accepts one read-only spectator using a separate token; it
receives event frames but cannot submit actions. On agent reconnect, the server
replays the bootstrap, latest committed action, current observation, and the
retained receipt while an action window is open. The authentication frame is
limited to 4 KiB. These remote authentication, spectator, and recovery features
are local harness behavior, not claims about the original TAC SCM-08
communication protocol. The challenge runs every agent as a local process
(section 1), so an entrant does not need this.
