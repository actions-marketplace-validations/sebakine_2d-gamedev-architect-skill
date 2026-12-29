# /doctor

Role: performance-engineer. Use agents/performance-engineer.md for the review criteria.

If the GDA binary is installed, run `gda doctor ROOT --json` using the actual game directory. Read exit 1 as findings and 2 as an input error. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. If unavailable, inspect root markers and run scripts/doctor.py only when state exists. A passing metadata check does not prove gameplay correctness. Separate missing tools from defects. Compare symptoms with target budgets. Record reproducible checks and prioritize blockers in docs/DIAGNOSIS.md.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
