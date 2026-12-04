# TAC SCM-08 profile

This repository supports one target only: the 2008 Trading Agent Competition
Supply Chain Management Game described by CMU-ISR-08-117 (May 2008).

## Confirmed standard parameters

| Parameter | TAC SCM-08 value | Evidence |
|---|---:|---|
| Game length | 220 days | Primary specification |
| Agents | 6 manufacturers | Primary specification |
| Daily factory capacity | 2,000 cycles per manufacturer | Primary specification |
| PC components | 10 | Primary specification |
| PC products | 16 | Primary specification |
| Components per product | 4 | Primary specification |
| Suppliers | 8 | Primary specification |
| Supplier nominal daily capacity | 550 units | Primary specification |
| Supplier starting actual capacity | nominal capacity ±35% | Primary specification |
| Supplier price discount factor | 0.5 | Primary specification |
| Supplier RFQs per agent/supplier/component/day | at most 5 | Primary specification |
| Customer RFQ initial mean, high and low segments | 25–100 per day | Primary specification |
| Customer RFQ initial mean, mid segment | 30–120 per day | Primary specification |
| Customer demand trend range | 0.95 to 1/0.95 | Primary specification |
| Customer RFQ quantity | 1–20 PCs | Primary specification |
| Customer RFQ lead time | 3–12 days | Primary specification |
| Customer late-delivery penalty | 5–15% of reserve price per day | Primary specification |
| Customer reserve price | 75–125% of nominal PC component price | Primary specification |
| Annual loan interest | 6–12% | Primary specification |
| Annual deposit interest | 0.5 × loan rate | Primary specification |
| Annual inventory storage cost | 25–50% of nominal component price | Primary specification |
| Market-state report interval | 20 days | Primary specification |
| Supplier capacity short horizon | 20 days | Primary specification |
| Supplier capacity decline after horizon | 0.5% per day | Primary specification |
| Supplier down payment | 10% | Primary specification |
| Supplier acceptable purchase ratio | 75% single-source CPU; 45% multi-source components | Primary specification |
| Supplier reputation initial endowment | 2,000 purchased and offered | Primary specification |
| Supplier reputation daily recovery | 100 purchased and offered | Primary specification |
| Supplier allocation exponent | 3 | Primary specification |

## Identity

- Profile ID: `tac-scm-08`
- Profile revision: 1
- Supported profiles: exactly one
- 2026 draft profiles and selectable 2026 rule variants: removed

## Confirmed timing rules

- Customer RFQs are issued at the start of each day; agents bid on that day's RFQs, and the resulting customer orders are reported on the following day. They are not carried forward as a multi-day bidding opportunity.
- Each agent may issue up to five RFQs per supplier for each component product per day. A zero-quantity price probe counts as an RFQ within that limit.
- Supplier RFQ due dates must be at least two days ahead and cannot exceed the game horizon.
- A production schedule submitted on day d is executed on day d+1. PCs produced during day d+1 enter finished-goods inventory at the end of that day and are available for the next day's delivery schedule.
- A delivery schedule submitted on day d causes deliveries to arrive at the customer on day d+1. Thus the delivery schedule submitted on day d+1 can use PCs produced during day d+1 for arrival on day d+2.
- The SICS 0.8.18 `DefaultCustomer` source computes daily penalty as quantity × per-unit reserve price × sampled 5–15%. The Rust fork retains this quantity multiplier; 2008 MinneTAC-specific confirmation remains unverified.
- For each segment, the next Poisson mean uses the current trend: Q(d+1) = clamp(τ(d) × Q(d)); the next trend is τ(d+1) = clamp(τ(d) + ε), with ε uniformly sampled from −0.01 to +0.01. If the Q transition crosses its bounds, Q is clamped and the next trend resets to 1.0.

## Important implementation status

The values above are specification facts, not a claim that every engine subsystem
already conforms. The fixed runtime integrates expected/willing supplier capacity,
normalized reputation, 2008-style finance/storage calculations, terminal partial
settlement, customer RFQ issue-day rules, and the five-RFQ cardinality rule
(including zero-quantity probes). The Eq. (24) conflict-allocation helper has a fixture for the published
Table 4 vector but is not integrated into `clear_supplier_rfqs`. The
shared earliest-complete scheduler is integrated in a partial form: runtime
collects all capacity-partial RFQs as candidates and schedules them together
by reputation tier using shared daily capacity. It does not yet identify the
specification's exact conflict sets. The runtime currently subtracts all
on-date allocations from the cumulative capacity budgets before scheduling
Complete alternatives; the helper contract instead describes reserving
existing orders and non-conflict partial offers. Whether candidate partial
offers should be excluded from that reservation remains to be resolved
against the 2008 algorithm. Exact supplier tier pricing and reserve-price
quantity optimization remain outstanding; eligible runtime RFQs still use
`q'_r=q_r`. CI #101 passed for the shared scheduler integration. A further
same-price regression assertion is in CI #102.

The daily production/delivery boundary currently matches the 2008 schedule
model: `factory_execution` applies the delivery schedule submitted on the
previous day before running that day's production. PCs produced on day d+1
therefore cannot be shipped by the earlier delivery schedule; they are
available to the delivery schedule submitted on day d+1 for arrival on day
d+2. Including both schedules in one daily action is consistent with this
pipeline.

The remaining factory audit concerns line semantics. The engine sorts lines
by `(priority, line_id)` and treats each line atomically, rejecting it if the
entire requested quantity cannot be processed. The 2008 specification says
schedule lines are processed sequentially until capacity or inventory is
exhausted; whether the original AgentWare defines priority fields or partial
line execution still needs verification. The current CBOR/stdio and optional
TCP protocols are local runner adapters, not the original TAC SCM-08 AgentWare
communication interface.

Customer RFQ issue-day processing and the trend recurrence now have
source-derived tests. The quantity-scaled penalty test matches the SICS
0.8.18 source; its exact carry-over into the 2008 MinneTAC server remains
unverified. The published 2008 rules specify probability distributions and
update equations, but do not identify the original PRNG algorithm, seed
sequence, or global draw order. The Rust engine uses named ChaCha20 streams
and exact integer samplers as a deterministic implementation choice; this
does not establish bit-for-bit equivalence with the original server.
Sampling precision and the exact RNG mapping remain open. The remaining
manufacturing/delivery behavior and original 2008 communication mapping also
require source-by-source audit and tests. The 2008 competition page confirms a TCP-based agent-programming
interface; the rules refer to AgentWare software documentation for exact
message details. The compact-binary-unspecified note belongs to the 2006 SICS
paper, not a complete 2008 wire specification. The Rust CBOR/stdio/TCP adapter
has not been shown compatible with the original AgentWare framing or schema.

Do not use values from the former 2026 challenge profile as TAC SCM-08 defaults.
When the 2008 source does not specify a value, keep it marked unconfirmed rather
than copying a 2026 value.

## Primary source

John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson,
Niclas Finne, and Sverker Janson, *The Supply Chain Management Game for the
2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008.

Public copy:
https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition
