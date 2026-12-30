# /doctor

Start with the symptom, current game root and most relevant marker. Keep the first answer actionable.

If the GDA binary is installed, run `gda doctor ROOT --full --json` (or `--rescue` for AI-deteriorated codebases needing a safe blast-radius extraction order) using the actual game directory. That single read-only command checks engine markers, state, architecture, slop, PNGs and WAVs together. Read exit 1 as findings and 2 as an input error. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. If unavailable, inspect root markers and run scripts/doctor.py only when state exists. A passing metadata check does not prove gameplay correctness. Separate missing tools from defects. Compare symptoms with target budgets. Report the first blocker, one way to confirm it and what to try next. Write docs/DIAGNOSIS.md only on request.

For unexpected symptoms, check one related cause such as duplicate inputs after a restart. Keep hypotheses distinct from reproduced defects.

For technical debt requests run `gda analyze ROOT --json` if available. Treat counts and scripts above 500 lines as leads. Inspect a cited file before recommending an extraction. Verify missing Godot paths against UID resolution and imports. Never equate file length with a defect. Inventory excludes generated directories and does not resolve transitive dependencies.

If a report is requested, use `gda analyze ROOT --markdown`. Keep analysis read-only by default. Use --index only when local caching is requested. Inspect cycle edges at their import sites. Verify each responsibility marker before splitting a controller. PNG estimates assume uncompressed RGBA8 without mipmaps. Confirm actual residency on device.
