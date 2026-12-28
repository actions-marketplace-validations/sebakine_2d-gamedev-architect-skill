# /plan — deliver one playable level

Use the GDD acceptance and hours sections. Write `docs/ROADMAP.md` with two seven-day sprints, a review build per week and a separate parking lot. Size in team hours. Include integration in the reserve and keep work in progress to one item per contributor. Split any task larger than half the week's usable capacity.

Example for 15 usable hours. Replace fixture-specific outcomes with the game's actual tests.

| ID | Week | Depends on | h | Kanban | Acceptance |
|---|---:|---|---:|---|---|
| A1 | 1 | none | 2 | Ready | document events and export a blank room on target |
| A2 | 1 | A1 | 3 | Backlog | traverse obstacle and land reliably |
| A3 | 1 | A2 | 2 | Backlog | goal and fall both offer restart |
| B1 | 2 | A3 | 2 | Backlog | HUD and alternate input survive restart |
| B2 | 2 | A3 | 2 | Backlog | feedback respects mute and reduced motion |
| B3 | 2 | B1,B2 | 4 | Backlog | profile, fix and replay exported level |

Move Backlog → Ready when dependencies pass → Doing with owner → Verify with build ID and steps → Done with evidence. Return failures to Doing. Record blockers beside the task. Each day recompute remaining capacity. Cut optional polish before tests. Suggest one scoped Git message per Done item, e.g. `feat(room): reset fuse on retry`.

Review week one with a fresh player completing both outcomes. Review week two on the weakest target with no blocking defects. Do not schedule level two before acceptance. Set Sprint, Task and Next to the first actionable item. Route to /arch for missing contracts, otherwise the relevant production phase.
