# TAC SCM-08 standard game profile

This file records the standard tournament parameters specified by *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117 (May 2008), Table 7, together with the standard catalog counts and timing facts stated in the specification.

These are values stated by the 2008 source. TACSCM-RS runtime behavior is authoritative for games in this repository; any runtime-specific mapping or completion is documented in [RULES.md](RULES.md) and the reproduction audit documents.

## Game identity and scale

| Parameter | TAC SCM-08 standard |
|---|---:|
| Game length | 220 TAC days |
| Duration of one TAC day | 15 seconds |
| Manufacturer agents | 6 |
| Suppliers | 8 |
| Component types | 4 |
| Component SKUs | 10 |
| PC product SKUs | 16 |
| Components required by each PC | 4 |
| Manufacturer assembly-cell capacity | 2,000 cycles per day |
| Supplier nominal capacity | 550 components per day per production line |
| Supplier starting actual capacity | nominal capacity ±35% |
| Supplier price discount factor, δ | 0.5 |

## Supplier market

| Parameter | TAC SCM-08 standard |
|---|---:|
| RFQ limit | 5 per supplier and component product per agent per day |
| Single-source acceptable purchase ratio, apr₁ | 0.75 |
| Multi-source acceptable purchase ratio, apr₂ | 0.45 |
| Initial reputation endowment | 2,000 offered and 2,000 purchased |
| Daily reputation recovery | 100 offered and 100 purchased |
| Short-term supplier commitment horizon, T_short | 20 days |
| Daily reduction in willing capacity beyond T_short, z | 0.005 |
| Reputation allocation exponent, m | 3.0 |
| Supplier down-payment ratio | 10% |

The RFQ limit is applied per supplier and component product. A zero-quantity price-probe RFQ counts toward the limit. CPU suppliers are single-source suppliers; the acceptable purchase ratio for all other component suppliers is the multi-source value.

## Customer market

| Parameter | TAC SCM-08 standard |
|---|---:|
| Initial mean RFQ count, High-range segment | 25–100 per day |
| Initial mean RFQ count, Low-range segment | 25–100 per day |
| Initial mean RFQ count, Mid-range segment | 30–120 per day |
| Demand trend range, τ | 0.95 to 1/0.95 |
| Quantity per customer RFQ | 1–20 PCs |
| Customer RFQ lead time | 3–12 days |
| Late-delivery penalty | 5–15% of customer reserve price per day |
| Customer reserve price | 75–125% of nominal PC component price |

For each market segment, the number of customer RFQs on day d is Poisson distributed with mean Q_d. The target mean changes according to the bounded trend:

\[
N_d \sim \operatorname{Poisson}(Q_d)
\]

\[
Q_{d+1}=\min(Q_{\max},\max(Q_{\min},\tau_d Q_d))
\]

\[
\tau_{d+1}=\min(\tau_{\max},\max(\tau_{\min},\tau_d+U(-0.01,0.01)))
\]

The initial Q₀ is chosen uniformly from [Q_min, Q_max], and τ₀ = 1.0. If τ_d Q_d crosses either Q bound, Q is clamped and the next trend is reset to 1.0.

## Finance and inventory

| Parameter | TAC SCM-08 standard |
|---|---:|
| Annual bank debt interest | 6.0–12.0% |
| Annual bank deposit interest | 0.5 × debt interest |
| Annual inventory storage cost | 25–50% of nominal component price |

The storage cost is selected at game start, disclosed to agents, and remains fixed during the game. The annual storage rate is applied over the 220-day game.

## Market reports

| Parameter | TAC SCM-08 standard |
|---|---:|
| Periodic market report interval | 20 TAC days |

The report contents are described in Section 7.2 of CMU-ISR-08-117 and summarized in [RULES.md](RULES.md).

## Runtime identity

- Profile ID: `tac-scm-08`
- Profile revision in this repository: 1
- Supported game profile: TAC SCM-08 only

The profile identifier and revision are repository implementation metadata. They are not additional game rules defined by CMU-ISR-08-117.

## Primary source

John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne, and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008, especially Table 7 and Sections 2–7.

Official PDF archive: <http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf>
