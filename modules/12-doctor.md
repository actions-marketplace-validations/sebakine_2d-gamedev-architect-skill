# /doctor

## Game Doctor — read-only triage

Start with what the player sees, the game root and the relevant engine marker. If the symptom is vague, inspect available evidence before asking. Ask for just the missing trigger or expected result. If no project is accessible, give a safe reproduction step and request the smallest useful excerpt, with secrets removed.

If the GDA binary is installed, run `gda doctor ROOT --full --json` (or `--rescue` for AI-deteriorated codebases needing a safe blast-radius extraction order) using the actual game directory. That single read-only command checks engine markers, state, architecture, slop, PNGs and WAVs together. Read exit 1 as findings and 2 as an input error. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. If unavailable, inspect root markers and run scripts/doctor.py only when state exists. A passing metadata check does not prove gameplay correctness. Separate missing tools from defects. Compare symptoms with target budgets. Report the first blocker, one way to confirm it and what to try next. Write docs/DIAGNOSIS.md only on request.

When safe and authorized, reproduce the symptom in an isolated copy using an existing focused test or a short play sequence. Inspect commands first. A static scan cannot confirm a gameplay bug. If execution is unavailable or would write to a read-only project, supply the exact check and mark it untested.

Follow the first broken step from launch → input → rule → visible or audible response → retry. Check one plausible hidden cause, chosen by symptom:

- Empty screen or missing sprite — compare the first load error with the exact path and case. For a checkerboard, inspect actual alpha before blaming the renderer.
- Double score after retry — compare one pickup before and after two restarts. Trace listener registration and teardown before changing the points formula.
- Distorted sound — compare the isolated clip with one in-game trigger. Separate clipped samples from overlapping voices.
- Stutter — compare the same input on a clean start and a retry. Request frame times if unavailable. An average FPS alone cannot isolate spikes.

Prioritize crashes, lost progress and impossible goals over warnings. Never risk a real save to reproduce a bug. Report one observed symptom with evidence (file, finding ID or reproduction), one hypothesis and the smallest check that could disprove it. If clear, state coverage and gaps. Only fix when asked, then repeat the same check and report before/after.

For technical debt requests run `gda analyze ROOT --json` if available. Treat counts and scripts above 500 lines as leads. Inspect a cited file before recommending an extraction. Verify missing Godot paths against UID resolution and imports. Never equate file length with a defect. Inventory excludes generated directories and does not resolve transitive dependencies.

If a report is requested, use `gda analyze ROOT --markdown`. Keep analysis read-only by default. Use --index only when local caching is requested. Inspect cycle edges at their import sites. Verify each responsibility marker before splitting a controller. PNG estimates assume uncompressed RGBA8 without mipmaps. Confirm actual residency on device.
