# /review

Role: qa-engineer. Use agents/qa-engineer.md for the review criteria.

Give a fresh reviewer only requirements, changed artifacts and target constraints. Trace failure paths without author rationale. Record severity, location, reproduction, proposed test and uncertainty in docs/REVIEW.md. Without isolated context label the review self-review. Require owner decisions on disputed findings.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.

For an existing game compare the requested design section with its actual scene, event handler and test. Record the revision and build target. Use one row per discrepancy with requirement, source location, observed behavior, risk and smallest reproducer. Classify as implementation defect, stale design or unverified. Ask which source should change when they disagree. Preserve the original files during review.

Example: a checkpoint promises to restore one key, but a retry grants another on each reload. Compare the inventory after two reloads with the saved count. Record this only if observed. After a fix replay the same sequence and append the result without erasing the initial finding.

For GDA-Requires: lines in docs/*.md, verify each referenced file path directly within the game root. Check missing or excluded paths before claiming drift. These declarations verify file presence only. Compare the underlying behavior separately and keep untested claims explicitly open.
