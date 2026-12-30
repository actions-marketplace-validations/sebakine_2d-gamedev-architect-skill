# /review

For a focused review, inspect the requested change and one adjacent risk. Return findings in chat, ordered by player impact, with location, reproduction, evidence and the smallest useful test. Preserve files. Only generate a reviewer bundle for an explicitly requested formal review.

For a playable milestone use one compact table. Mark each row pass, fail or untested with build, target and evidence. A missing capture is untested. Never average away a blocker.

| Area | Observe |
|---|---|
| Play | Time to first meaningful action, unaided completions/attempts, rejection before unlock, win/loss and two clean retries. Separate tester feedback from your inference. |
| Visual | Inspect real frames at target resolution during motion and at the busiest moment. Check silhouette, hazards, contrast, edge artifacts, HUD clipping and reduced motion. |
| Technical | Compare p95 frame time with the agreed budget (1000 / target FPS in ms), errors and listener counts before/after retries. Verify save and reload where relevant. |
| Sound | Check cues, loops, mute and a visible alternative for essential cues. |

Use comparable scenes and conditions for before/after claims. For independent reviews provide requirements, changed artifacts, constraints and captures without author rationale. Label solo passes `self-review`. Flag crashes, lost progress and unreachable goals first. State what remains untested.
