# TAC SCM-08 rules

These documents describe the 2008 Trading Agent Competition Supply Chain Management Game specified by CMU-ISR-08-117 (May 2008), plus clearly labeled TACSCM-RS implementation details and local completions. Explicit, unambiguous 2008 rules take precedence. They are not the rules of the former 2026 challenge profile.

| File | Contents |
|---|---|
| `RULES.md` | Game rules: agents, factory, suppliers, customers, products, components, payments, and market reports. |
| `PROFILE.md` | Standard TAC SCM-08 parameters, units, and source notes. |
| `TIMING.md` | Timing, defaults, startup, and shutdown of this repository's local development runner. These are adapter behavior, not original tournament rules. |

**Target specification:** CMU-ISR-08-117, May 2008.
**Runtime profile:** `tac-scm-08` only.

## Source of truth

John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson, Niclas Finne, and Sverker Janson, *The Supply Chain Management Game for the 2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008.

Official PDF archive: <http://reports-archive.adm.cs.cmu.edu/anon/isr2008/CMU-ISR-08-117.pdf>

Markdown transcription: [TAC SCM-08 source transcription](https://github.com/flashingwind/surimi-scm/blob/main/original-specifications/tac-scm-08-source-transcription.md) (private repository; access is controlled by that repository)

The 2008 specification states that the game has no technical changes from 2006/2007 except corrections to several formulas in Section 4. The corrected 2008 Section 4 formulas are authoritative. Do not substitute formulas transcribed from the 2005, 2006, or 2007 editions.

## Reading the rules

- Read [RULES.md](RULES.md) for the game model and the rules governing agents, production, shipping, suppliers, customers, products, and reports.
- Read [PROFILE.md](PROFILE.md) for standard game parameters.
- Read [TIMING.md](TIMING.md) only for the local runner's process lifecycle and operational defaults.
- Read [the supplier formula transcription](../reproduction/SUPPLIER-MARKET-08-FORMULAS.md) for the Section 4 equations, the page-image-verified Equations (1)–(27), Tables 1–7, and worked vectors.

## Runtime differences and compatibility

The current production Rust runtime may differ from CMU-ISR-08-117. A difference does not supersede a clear source rule. Where the source is silent or internally contradictory, a local completion may be used only when supported by the production call path, design notes, tests, and an explicit owner decision; document it in `RULES.md` as TACSCM-RS-specific, not as an official 2008 rule.

This policy does not claim full compatibility with the original MinneTAC server. Tests establish the behavior of this runtime, not equivalence to the original implementation.

The original specification refers to AgentWare software documentation for exact message details. The CBOR/stdio and optional TCP protocols in this repository are local development adapters; they are not claimed to be byte-compatible with the original tournament interface.

Formula provenance, source contradictions, and implementation rationale are recorded in the repository's reproduction documents. `RULES.md` states the 2008 source rules and distinguishes known implementation differences and local completions.
