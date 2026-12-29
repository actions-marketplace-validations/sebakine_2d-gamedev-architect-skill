# /doctor

Role: performance-engineer. Use agents/performance-engineer.md for the review criteria.

If the GDA binary is installed, run `gda doctor ROOT --json` using the actual game directory. Read exit 1 as findings and 2 as an input error. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. If unavailable, inspect root markers and run scripts/doctor.py only when state exists. A passing metadata check does not prove gameplay correctness. Separate missing tools from defects. Compare symptoms with target budgets. Record reproducible checks and prioritize blockers in docs/DIAGNOSIS.md.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.

For technical debt requests run `gda analyze ROOT --json` if available. Treat counts and scripts above 500 lines as leads. Inspect a cited file before recommending an extraction. Verify missing Godot paths against UID resolution and imports. Never equate file length with a defect. Inventory excludes generated directories and does not resolve transitive dependencies.

Use `gda analyze ROOT --markdown` for a human report. Keep analysis read-only by default. Use --index only when local caching is requested. Inspect cycle edges at their import sites. Verify each responsibility marker before splitting a controller. PNG estimates assume uncompressed RGBA8 without mipmaps. Confirm actual residency on device.
