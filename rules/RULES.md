# TAC SCM-08 rules source and transcription status

The normative target is the 2008 Trading Agent Competition Supply Chain
Management Game specification, CMU-ISR-08-117 (May 2008).

This repository does not define a new challenge ruleset. The former 2026
challenge rules and clarifications are not applicable and have been removed
from the active rules documentation.

## Source of truth

John Collins, Alex Rogers, Raghu Arunachalam, Norman Sadeh, Joakim Eriksson,
Niclas Finne, and Sverker Janson, *The Supply Chain Management Game for the
2008 Trading Agent Competition*, CMU-ISR-08-117, May 2008.

Public copy:
https://www.academia.edu/129902363/The_Supply_Chain_Management_Game_for_the_2008_Trading_Agent_Competition

The specification states that the 2008 game has no rule changes from 2006/2007
except corrections to several formulas in Section 4. For implementation,
the 2008 equations take precedence.

## Implementation rule

Every rule must be tracked as one of:

- **Source-confirmed** — directly stated in the 2008 specification.
- **Code-implemented** — implemented in this repository.
- **Conformance-tested** — covered by a test against a transcription or
  independently derived expected result.
- **Unconfirmed** — evidence is insufficient; do not substitute a former
  2026-profile value.

A source-confirmed rule is not automatically implemented. A helper function
or a passing unit test is not proof of full game equivalence.

## Work remaining

The complete 2008 state machine is not yet implemented. In particular, the
supplier market requires the exact reputation-tier price optimization,
reserve-price reductions, conflict-set partial allocation, and
earliest-complete scheduling described in Section 4. The rest of the game
must also be audited against the 2008 source rather than inherited as-is from
the former challenge implementation.
