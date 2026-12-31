# Player workflows · paired regression check

We compiled each revision's Rust intent matcher and supplied the same [42 requests](player-intents.tsv), one per line. A match means the intended route or an abstention for `-`. This measures suggestion quality before state and engine gates. It does not measure an assistant's ability to finish a game. The Phase 6 wording was tuned using these examples, so the last column is a regression result. Use unseen prompts for a generalization study.

| Group | Before · 02536b4 | Phase 5 · 4c38146 | Phase 6 |
|---|---:|---:|---:|
| First Game | 2/8 | 6/8 | 8/8 |
| Playtest | 2/8 | 6/8 | 8/8 |
| Game Doctor | 2/8 | 6/8 | 8/8 |
| Decline ambiguous, negative or unrelated prompts | 5/6 | 6/6 | 6/6 |
| Visual Review | 0/4 | 0/4 | 4/4 |
| Game Feel | 1/4 | 1/4 | 4/4 |
| Safe Iteration | 0/4 | 0/4 | 4/4 |
| Separate historical corpus | 120/120 | 120/120 | 120/120 |

Run `cargo test --locked player_requests` and `cargo test --locked bilingual_corpus` for the current snapshot. For earlier revisions use their `src/intent.rs` with this revision's two test corpora and test functions in a temporary directory.

## Reading cost

Sum the o200k_base token counts of SKILL.md, routes.json and the selected module, each read once as UTF-8 with LF endings. These are static estimates. They exclude prompts, tool output, project state and generated responses.

| Route | Before | Phase 5 | Phase 6 |
|---|---:|---:|---:|
| /pitch | 1965 | 2299 | 2173 |
| /playtest | 1254 | 1520 | 1427 |
| /doctor | 1453 | 1780 | 1624 |
| /review | 1384 | 1413 | 1639 |
| /juice | 1503 | 1532 | 1775 |
| /lite | 1206 | 1235 | 1451 |

## Aether Sanctum self-review

- **Visual Review.** In the [1280 × 720 frame](../../assets/showcase/aether-sanctum.png), the upper-right enemy's dark armor merges with the wall around its red core. Try a narrow rim light and compare the same crop. Motion readability and player recognition remain untested.
- **Game Feel.** In a temporary copy of the Godot 4.7.2 locomotion script, call step at 60 Hz, press jump on tick zero, hold for 3 or 120 ticks, use zero horizontal input, no wall or dash, and ground only on tick zero. Integrate vertical velocity until returning to the starting height. Raising FALL_GRAVITY from 2120 to 2544 shortened descent from 12 to 11 ticks and 22 to 20 ticks respectively. The peaks stayed at 38.303 and 131.667 px. This isolated test excludes collisions, ledge reach and player preference.
- **Safe Iteration.** Preserve a pre-existing local comment, compare the edited bytes before restoring, then repeat both jumps. The original bytes including the comment and both traces returned exactly. No tuning change was shipped.
