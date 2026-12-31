# /playtest

## Quick Playtest — default for a playable build

Use the current build and actual controls. Identify the build, device and intended goal. If only source is available, name the missing launch requirement and give one manual check. A code review cannot pass a playtest.

1. Start clean. Try one input. Check the visible response, cue readability at the target size, sound after interaction and runtime errors. Use a disposable profile for progress tests.
2. Attempt a gated action early. Verify both rejection and feedback. Reach a valid win and a loss when applicable. Try input after the ending. For open play substitute the agreed milestone and return path.
3. Retry twice, once from each ending if possible. Compare spawn, timer and score with the initial state. Preserve intended progress. One input should still trigger one response. Repeat the same busy moment and compare frame times if available.

In chat mark each check pass, fail, untested or not applicable. Give expected vs observed evidence, the shortest failing sequence and one next action. Label solo runs self-review. Never infer player understanding from automation. Do not edit the game during a test.

## Player sessions — when requested

Use a clean exported build when available. Give a goal without revealing controls or workarounds. Observe consenting testers independently. Aim for three or more and report actual sample size. Keep a single observation anecdotal. Use `templates/PLAYTEST_TEMPLATE.md` only for a requested report.

Record raw metrics separately from hypotheses: time to first meaningful action, unassisted completion rate, retry count, stall points and misread UI/visual cues. Classify friction by severity (blocker, confusion, polish) and verify only one targeted change per retest round so effects stay attributable.

Ask what the player expected at the first stall. Keep notes anonymous. Report completion as a count over attempts with the number of distinct players.
