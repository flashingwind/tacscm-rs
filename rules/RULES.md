# TAC SCM-08 game rules

This document summarizes the 2008 specification, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117 (May 2008). Explicit, unambiguous rules in that source take precedence. Runtime behavior is recorded separately as an implementation fact or, only where the source is contradictory or silent, as a TACSCM-RS-local completion; it does not override a clear source rule.

The 2008 specification states that the game has no technical changes from the 2006 and 2007 competitions except corrections to several formulas in Section 4. The corrected 2008 supplier formulas are authoritative for this reproduction. Do not replace them with transcriptions from earlier editions.

Primary source: [CMU-ISR-08-117 (May 2008)](http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf). A [Markdown transcription](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md) is maintained in the private `flashingwind/surimi-scm` repository; access is controlled there.

Standard tournament constants are listed in [PROFILE.md](PROFILE.md). Supplier equations, the page-image-verified transcription of Equations (1)–(27) and Tables 1–7 are documented in [../reproduction/SUPPLIER-MARKET-08-FORMULAS.md](../reproduction/SUPPLIER-MARKET-08-FORMULAS.md). The local runner's process timing and CBOR framing are implementation details, documented separately in [TIMING.md](TIMING.md) and [../sdk/PROTOCOL.md](../sdk/PROTOCOL.md); they are not asserted to be the original AgentWare protocol.

## 1. Game overview

A standard game runs for 220 simulated days, with each TAC day lasting 15 seconds. Six PC-manufacturer agents compete for customer orders and for components supplied by eight suppliers. The server simulates customers and suppliers and provides each manufacturer with banking, production, and warehousing services. The winner is the agent with the highest bank balance at the end of the game. The source does not specify a tie-break for equal final balances.

Each PC requires four components: a CPU, a motherboard, memory, and a disk drive. There are ten component SKUs and sixteen PC product SKUs. The products differ in their component combinations, assembly-cycle requirements, and market segments.

The game combines two interdependent markets:

- **Customer market:** customers issue requests for quotes (RFQs) for PCs. Agents submit offers; customers select qualifying offers.
- **Supplier market:** agents issue RFQs for components. Suppliers calculate prices and offers using projected capacity, demand, and agent reputation.

Agents operate autonomously. Human intervention is not allowed during a game.

## 2. Manufacturer agents and daily operation

Each manufacturer agent is responsible for five recurring activities:

1. Bid for customer RFQs.
2. Request components from suppliers.
3. Accept supplier offers by placing orders.
4. Schedule PC production.
5. Schedule shipment of finished PCs to customers.

At the start of a day, an agent receives information from the customers, suppliers, bank, and factory:

- New customer RFQs.
- Customer orders awarded from offers submitted on the previous day.
- Late-delivery penalties and order cancellations.
- Supplier offers responding to the agent's previous-day RFQs.
- Components delivered against earlier supplier orders.
- A bank account statement.
- Inventory quantities for components and finished PCs.

Components delivered by suppliers can be used for production on the following day. The minimum time from a supplier RFQ to a completed PC using the delivered components is therefore four days.

## 3. Factory production and shipping

Each manufacturer has an identical PC factory with one assembly cell capable of producing any PC type and a warehouse for components and finished PCs.

### 3.1 Production

Each PC type consumes the number of assembly cycles specified in the bill of materials. The assembly cell has a fixed daily capacity. The agent submits a production schedule each day. The factory processes the listed PCs sequentially while the required components and assembly capacity remain available. PCs produced during a day enter finished-goods inventory at the end of that day and can be shipped on a subsequent day.

### 3.2 Shipping

The agent submits a delivery schedule specifying the products, quantities, and customer orders to which shipments apply. Shipments are made from finished-goods inventory. The factory processes the schedule sequentially until it has completed the listed shipments or runs out of finished PCs.

A delivery schedule submitted on day d causes shipment to the customer on day d+1. To arrive by a customer order's due date, the manufacturer must therefore schedule shipment no later than the preceding day.

### 3.3 Inventory storage

Components not used in production and finished PCs not shipped remain in inventory and incur daily storage costs. The 2008 source specifies inventory held at the end of each day as the charge basis; that source rule takes precedence. The current runtime instead assesses storage at day opening, before supplier fulfillment and factory execution, using inventory carried over from the previous day. It values components at base price and finished PCs at the sum of their BOM component base prices, converts annual rate \(S\) to \((1+S)^{1/220}-1\), and rounds to whole credits using bounded decimal arithmetic. This assessment timing differs from the source and is a conformance gap, not an alternate 2008 rule. The annual rate is selected at game start, disclosed to agents, and fixed for the game.

### 3.4 Bank

Each agent starts with a zero bank balance. Customer payments increase the balance; supplier payments and customer penalties decrease it. A negative balance is permitted and incurs daily interest. Let \(b_d\) be the opening balance on day \(d\), \(E=220\) the game length in simulated days, \(\alpha\) the annual loan interest rate, and \(\alpha'\) the annual deposit interest rate. For a negative balance, the daily update is:

\[
b_{d+1}=\left(1+\frac{\alpha}{E}\right)b_d+credits_d-debits_d
\tag{1}
\]

For a positive balance, the daily update is:

\[
b_{d+1}=\left(1+\frac{\alpha'}{E}\right)b_d+credits_d-debits_d
\tag{2}
\]

The interest rates are provided to agents at the start of the game, and the bank notifies each agent of its balance daily. The runtime assesses interest on opening cash in `finance-open`, before that day's other economic events, consistent with the recurrence's opening-balance basis. It rounds the resulting balance to whole credits; the source does not specify currency precision or rounding, so this is a TACSCM-RS implementation convention. The standard game parameters for borrowing and deposit interest are listed in [PROFILE.md](PROFILE.md).

## 4. Suppliers

Suppliers are modeled as approximately revenue-maximizing entities. They operate make-to-order, carry inventory between production days at no inventory carrying cost, and reserve some future capacity for later business. They prefer agents with a stronger record of accepting offers.

Each supplier performs three tasks each day:

1. Manage production capacity to satisfy outstanding orders.
2. Make offers against agents' RFQs using projected future capacity.
3. Ship components against outstanding orders.

Existing orders have priority over later-due orders when capacity falls. Delayed orders are queued for the next possible shipment day, with the most overdue missed orders receiving priority. Normal supplier shipments satisfy complete orders; partial shipment is used at the end of the game to exhaust remaining inventory.

### 4.1 Requesting supplies

An agent may submit up to five RFQs per supplier for each component product per day. An RFQ specifies the component, requested quantity, requested due date, and reserve price. A reserve price of zero means the request is unconstrained. A zero-quantity RFQ is a price probe: the supplier may quote a price for the due date, but no order can be placed against it. RFQs due fewer than two days in the future or beyond the end of the game are not considered. The supplier may reduce the offered quantity to satisfy the reserve-price constraint; if even one unit cannot be offered within that price, the adjusted quantity is zero.

If the requested quantity cannot be supplied by its due date, and the RFQ's reserve price is zero or sufficiently high, the supplier may also issue up to two amended offers: a partial offer for a reduced quantity on the requested due date, and an earliest-complete offer for the full adjusted quantity on a later date. A reserve-price-only quantity reduction is distinct from a capacity-limited partial offer. The supplier does not make an offer when it has no components to offer. Offers are valid only on the day they are received. An agent accepts an offer by issuing an order. If both a partial offer and an earliest-complete offer exist for one RFQ, the agent may order either but not both; if both orders are attempted, the supplier considers only the one that arrives first.

### 4.2 Production capacity and availability

Actual supplier capacity for each component line changes daily according to the mean-reverting random walk in Equation (3). The standard nominal capacity is 550 units per day, and initial actual capacity is typically within 35% of nominal capacity.

For offers, suppliers estimate future capacity from current actual capacity using the expected-capacity recurrence in Equation (4). They then reduce the amount of future capacity they are willing to commit beyond the short-term horizon, using the willing-capacity rule in Equation (5). Free capacity accounts for existing commitments. Available capacity also accounts for current inventory and capacity needed for later commitments; the 2008 summation limits in Equation (7) must be used.

Suppliers may divert inventory produced for future orders to satisfy shorter-term business only when doing so leaves enough capacity to meet existing commitments. Supplier inventory carrying costs are zero.

### 4.3 Agent reputation

Each supplier tracks an order ratio for each manufacturer. It is based on the total quantity purchased divided by the total quantity offered. Reputation is normalized by the acceptable purchase ratio, with separate standard values for single-source CPU suppliers and multi-source component suppliers.

The initial reputation endowment is 2,000 units offered and 2,000 units purchased. Each day, both quantities recover by 100 units. For an RFQ, the quantity counted as offered for reputation purposes is the greatest of:

1. The quantity in the partial offer.
2. The quantity actually ordered when the agent accepts the earliest-complete offer.
3. Twenty percent of the possibly reserve-price-reduced requested quantity.

The reserve-price-reduced quantity is distinct from a capacity-limited partial offer. An RFQ reduced only because of its reserve-price constraint does not qualify for an earliest-complete offer.

### 4.4 Supplier pricing and offer processing

Supplier prices depend on demand relative to supply and on agent reputation. When pricing for reputation tier y, the supplier considers current RFQs from agents with reputation at least y, together with existing unsatisfied commitments. Pricing uses current actual production capacity projected into the future, not the expected-capacity series used for capacity planning.

The supplier processes RFQs in three stages:

1. **Select winning RFQs and set prices (Section 4.7.1).** RFQs are grouped by equal reputation and processed from higher to lower reputation. Prices and offered quantities are determined jointly within a reputation tier, subject to the reserve-price constraint; capacity constraints are deliberately disregarded at this stage so prices reflect demand rather than only the portion the supplier can satisfy. Lower-reputation demand must not affect prices already determined for higher-reputation agents. Remaining ties are resolved in favor of earlier due dates. Capacity is handled in the next stage (Section 4.7.2).
2. **Allocate capacity for partial offers (Section 4.7.2).** The 2008 source's Equations (23)–(24) have unresolved notation and capacity-allocation conflicts; their transcription remains in [the formula audit](../reproduction/SUPPLIER-MARKET-08-FORMULAS.md). To complete this unresolved production step, TACSCM-RS uses a local cumulative-budget fallback: each RFQ is capped at its reserve-price-adjusted quantity \(q'_r\), and an allocated unit must preserve every cumulative due-date capacity budget from that RFQ's due date onward. Feasible increments are weighted by request size and reputation cubed; exact ties use earlier due date, then stable RFQ id. The isolated Equation (24) helper is not the production allocator. This fallback defines TACSCM-RS behavior only and is not asserted as an official 2008 rule.
3. **Allocate capacity for earliest-complete offers (Section 4.7.3).** For eligible conflict RFQs, the supplier allocates remaining capacity by reputation, highest first. Requests tied in reputation receive equal quantities on each day with non-zero available capacity while unsatisfied requests remain. The earliest-complete offer has the same unit price as its corresponding partial offer.

The supplier's objective is to approximately maximize revenue. Since price increases with committed quantity pressure, the specification uses maximizing total offered quantity as a practical approximation. The complete equations, worked example, and transcription caveats are in [SUPPLIER-MARKET-08-FORMULAS.md](../reproduction/SUPPLIER-MARKET-08-FORMULAS.md).

### 4.5 Supplier payment and delivery

When an agent places a supplier order, it pays a down payment, typically 10% of the order value. The remainder is charged when the components ship. Suppliers ship complete orders on or as soon as possible after their due dates, without shipping an order before earlier-due orders. If late orders remain at the end of the game, the supplier ships as much as possible on the final day and bills the delivered quantity.

At final settlement, the runtime allocates remaining supplier inventory by due date and then order acceptance order. It retains the original down payment, including for any undelivered quantity; the remaining debit is the delivered value less that down payment, floored at zero. The 2008 source does not specify a refund for undelivered quantity. This records current runtime behavior only; its adoption as a 2008-rule supplement is not established.

## 5. Customers

Customers request PCs for delivery by a specified due date. An RFQ identifies the PC type, quantity, due date, maximum acceptable unit price (reserve price), and late-delivery penalty.

### 5.1 Customer demand

Demand is generated independently for the High-range, Mid-range, and Low-range PC market segments. The number of RFQs in each segment is drawn from a Poisson distribution whose mean changes daily according to a bounded random-walk trend. Initial means, quantity ranges, lead times, reserve-price ranges, and penalty ranges are listed in [PROFILE.md](PROFILE.md).

The requested PC type is selected from the product catalog. Quantity and lead time are sampled from the standard game ranges. Customers reject prices above the reserve price.

### 5.2 Customer bid processing

All agents receive each customer RFQ. An agent may submit a bid containing a price, quantity, and delivery date. A customer considers a bid only if it:

- Offers the entire requested quantity.
- Promises delivery on the RFQ's due date.
- Does not exceed the customer's reserve price.

The customer selects the lowest-priced qualifying bid. Ties are resolved randomly. The winning agent is notified with an order on the following day. Agents are also informed of the minimum and maximum prices of PC orders awarded on the previous day, by product type.

### 5.3 Fulfilling customer orders

Agents fulfill orders by shipping finished PCs from inventory. Since shipments arrive one day after the delivery schedule is submitted, shipment must be scheduled before the due date. Payment is credited on the due date or on the day after shipment, whichever is later. Late-delivery penalties are charged daily and withdrawn automatically from the agent's bank account. Penalties accrue for up to five days; after the fifth day the order is cancelled and no further penalties are charged. At the end of the game, pending orders incur the remaining penalty, up to five days, because they can no longer be delivered (Section 5.3).

At final settlement, any order already delivered but still awaiting its normal payment date is immediately credited in full by the runtime. Open undelivered orders receive their remaining penalties, up to the five-day limit. The 2008 source does not specify the final payment treatment for delivered orders still awaiting their normal payment date; the immediate credit is a defensive runtime path, not an adopted 2008-rule supplement.

## 6. Products and components

A PC is identified by its Stock Keeping Unit (SKU). The bill of materials defines the four component SKUs and the assembly cycles required for each of the sixteen PC products.

| PC SKU | Components | Cycles | Market segment |
|---:|---|---:|---|
| 1 | 100, 200, 300, 400 | 4 | Low |
| 2 | 100, 200, 300, 401 | 5 | Low |
| 3 | 100, 200, 301, 400 | 5 | Mid |
| 4 | 100, 200, 301, 401 | 6 | Mid |
| 5 | 101, 200, 300, 400 | 5 | Mid |
| 6 | 101, 200, 300, 401 | 6 | High |
| 7 | 101, 200, 301, 400 | 6 | High |
| 8 | 101, 200, 301, 401 | 7 | High |
| 9 | 110, 210, 300, 400 | 4 | Low |
| 10 | 110, 210, 300, 401 | 5 | Low |
| 11 | 110, 210, 301, 400 | 5 | Low |
| 12 | 110, 210, 301, 401 | 6 | Mid |
| 13 | 111, 210, 300, 400 | 5 | Mid |
| 14 | 111, 210, 300, 401 | 6 | Mid |
| 15 | 111, 210, 301, 400 | 6 | High |
| 16 | 111, 210, 301, 401 | 7 | High |

The component catalog contains ten component SKUs:

| Component SKU | Base price | Supplier(s) | Description |
|---:|---:|---|---|
| 100 | 1,000 | Pintel | Pintel CPU, 2.0 GHz |
| 101 | 1,500 | Pintel | Pintel CPU, 5.0 GHz |
| 110 | 1,000 | IMD | IMD CPU, 2.0 GHz |
| 111 | 1,500 | IMD | IMD CPU, 5.0 GHz |
| 200 | 250 | Basus, Macrostar | Pintel motherboard |
| 210 | 250 | Basus, Macrostar | IMD motherboard |
| 300 | 100 | MEC, Queenmax | Memory, 1 GB |
| 301 | 200 | MEC, Queenmax | Memory, 2 GB |
| 400 | 300 | Watergate, Mintor | Hard disk, 300 GB |
| 401 | 400 | Watergate, Mintor | Hard disk, 500 GB |

The bill of materials and component catalog are provided to agents at game initialization.

## 7. Game interaction and reports

At game initialization, each agent receives:

1. Variable game parameters, including game length, day duration, acceptable purchase ratios, bank interest rates, and annual storage cost.
2. The bill of materials.
3. The component catalog.
4. The identities of agents that joined the game.

Every 20 TAC days, the server makes market reports available. Component reports cover aggregate quantities shipped and ordered, mean component prices, and supplier production capacity. Customer reports cover request volume, order volume, and average order price by PC type.

The server also records external metrics and game logs, including bank balance, inventory, delivery performance, factory utilization, RFQs, offers, orders, supplier-line capacity, server latency, and random-process seeds. The specification says these external metrics are for game viewing and post-game analysis; agents must not access them during a competition round for external tuning.

## 8. Standard game parameters

See [PROFILE.md](PROFILE.md) for the standard tournament values and their units. The standard game has 220 days, six manufacturers, an assembly capacity of 2,000 cycles per manufacturer per day, eight suppliers, nominal supplier capacity of 550 units per component line per day, a 20-day supplier short-term horizon, and allocation reduction exponent 3.0.

## 9. Scope and conformance

This document states the rules in CMU-ISR-08-117 and identifies runtime differences. The source governs where it is explicit; local completions apply only to source ambiguities or omissions, and are not represented as official 2008 rules. Reproduction and audit documents provide formula provenance and implementation evidence.

The original specification refers to the AgentWare software documentation for the exact server-agent message interface. The local CBOR/stdio/TCP runner protocol in this repository is a development adapter and is not represented as the original TAC SCM-08 wire protocol.

Where the source is silent or internally contradictory, use a runtime completion only when the production call path, design notes, tests, and explicit owner decision support it; document the choice as TACSCM-RS-specific. Do not use implementation behavior to override a clear source rule, and do not import unrelated values or mechanics from the former 2026 challenge profile. For supplier pricing, use the corrected 2008 equations in Section 4. The original 26-page PDF was visually checked in full: Equations (1)–(27) and Tables 1–7 were compared with their source page images. This verifies the transcription, not equivalence to the original runtime.
