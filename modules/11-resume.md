# /resume

Role perspective: `producer` (open `agents/producer.md` only for a specific gap).

Validate state using `gda validate` (or `gda state get`; fallback `scripts/validate_state.py` if CLI is unavailable) on the game root. Preserve Phase. Read only Task and its acceptance row. Report last outcome, blocker and one next action. If locks conflict, stop for clarification.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
