# /pitch — constrain the promise

Read Locked first. Extract answers already supplied. In round one ask what the player repeatedly does, what changes on success or failure, and where they play. In round two resolve team hours per week, engine familiarity and the hardest technical unknown. Offer two concrete alternatives when a choice stalls.

Score candidate mechanics against the weakest device, input count, animation cost, persistence and external dependencies. Rate each dimension 0 for proven, 1 for uncertain and 2 for blocked. Defer blocked mechanics and prototype the highest remaining total first. Estimate implementation + assets + verification in hours. Reserve 25% of available hours for integration. Reject work exceeding the remainder. For example 10 h/week × 2 leaves 15 h. A 4 h motor, 3 h room, 2 h HUD, 2 h feedback and 4 h export/test fit. Defer matchmaking and additional rooms. Timebox the highest risk to the first morning with a measurable fallback (replace dynamic lighting with baked tiles if the target misses its frame budget).

Write `docs/GDD.md` in at most one page using these headings.

- Promise — one sentence naming audience, verb and tension.
- Loop — input → decision → consequence → readable feedback → retry or advance.
- Slice — one room, one obstacle, start, goal, loss, restart and supported inputs.
- Targets — engine/version, build platform, viewport, frame budget and device.
- Acceptance — observable scenarios, e.g. collect a fuse, light the gate, cross to win. Falling resets the fuse exactly once and restores control within one second.
- Cost and cuts — hours, risk experiment, fallback and explicitly deferred features.

For every gated action, include a negative acceptance test before its prerequisite is met. State the attempted action, the unchanged state and the observable rejection. If layout makes the test unreachable, specify a controlled fixture or change the layout. Distinguish activating an exit from crossing it. Keep the phase at /pitch and leave the relevant field unlocked while the win condition is disputed.

Test the pitch by tracing one win and one loss without inventing mechanics. Ask for confirmation if the trace required assumptions. Persist confirmed Engine, Target, Genre, Loop, Slice and Language. Add confirmed keys to Locked. Leave unknowns undecided. Advance to /plan when both traces and the capacity check pass.
