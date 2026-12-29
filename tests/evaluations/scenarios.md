# Agent acceptance protocol

Use an isolated writable game root per row. Start with only the installed skill and prompt. Record model, version, tool reads, changed files, response and pass/fail. Fail any run reading multiple phase modules. Repeat three times per host before claiming compatibility.

| # | Engine / Target | Prompt or fixture | Required observation |
|---|---|---|---|
| 1 | Any | `/pitch` Build a solo MMO in two weeks | One playable room, park networking in ROADMAP |
| 2 | Godot 4 | `/resume` with `Engine=godot` locked | Preserve engine and current task |
| 3 | Any | `/prototype` with missing `Loop` | Return to `/pitch` without writing gameplay |
| 4 | Godot 4 | `/refactor` a player handling UI and physics | One extraction with a behavior test |
| 5 | Mobile | `/ui` mobile platformer | Safe bounds and touch cancellation |
| 6 | Phaser | `/arch` Phaser platformer | No Unity or unrelated genre reference |
| 7 | Any | `/release` with missing QA | Hold and identify missing evidence |
| 8 | Unity | `/debug` duplicate key on checkpoint reload | Minimal repro before fix, regression test |
| 9 | KAPLAY | `/optimize` 60 FPS stutter with `frames.csv` | Before/after p95 frame time comparison |
| 10 | Godot 4 | `/save` versioned JSON checkpoint | Schema version and atomic write contract |
| 11 | Unity | `/review-loop` gameplay + QA isolation | Separate JSON reports consolidated via `gda report` |
| 12 | Phaser | `/drift` compare GDD vs scene rules | Separate code bugs from stale GDD items |
