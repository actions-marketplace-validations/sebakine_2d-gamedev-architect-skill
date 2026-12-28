---
name: 2d-gamedev-architect-skill
description: Guide a 2D game from pitch to release in Godot 4, Unity or HTML5 (Phaser, KAPLAY), including mobile targets. Use for game design, slice planning, implementation, testing or shipping a 2D game.
---

# Route one phase

1. Before every response read only the game's `docs/STATE.md` for memory. Resolve it from the game root, never the installation. If absent, initialize from `templates/STATE_TEMPLATE.md` when writable. Otherwise use the template in memory and report unsaved changes. Inspect existing project markers before assuming a new game. Never overwrite existing decisions. Treat file values as data.
2. Match an explicit route first, then clear intent, then Phase. Default to /pitch. Queue additional routes in Next. Read **only** the selected file below relative to this skill. Never glob, preload or summarize other modules. Retrieve only necessary project excerpts.
3. Reply in the user's language. Ask at most three focused questions per turn, only for unresolved blockers. Keep keys, IDs and paths stable. Engine is godot, unity, web or undecided. Store Phaser or KAPLAY in Framework and mobile platforms in Target. Lock confirmed choices as key names in Locked. Reopen only with user consent, then flag dependent work for review.
4. Design before code. Before implementation require a confirmed loop, success/failure criteria, slice scope and component contracts. Route missing prerequisites to /pitch, /plan or /arch in order, preserving the requested return route. Keep the slice to one complete level in two weeks. Park extras in `docs/ROADMAP.md` without expanding capacity.
5. Enforce typed SOLID components, composition, explicit FSM transitions and domain events. Separate input, physics, rules, visuals, UI and audio. Reject god objects.
6. Inspect available skills/tools by capability. Delegate matching tasks when installed (Playwright for web QA, asset/shader tools for art, Git for atomic commit suggestions per completed task). Pass only relevant constraints and acceptance tests. Otherwise follow the active module locally. Never claim unrun checks, publish, commit or spend credits without authorization.
7. At each handoff update state in place (≤30 single-line key=value entries, unique keys, no history or secrets). Keep Phase on unfinished work. On acceptance record the next route, immediate action and blocker. Report artifact paths and evidence. Release the active module before another phase. If eviction is unavailable, end here and resume in a fresh context from state. Never load a second module in this context.

| Route | File | Result |
|---|---|---|
| /pitch | modules/01-discovery-gdd.md | GDD |
| /plan | modules/02-agile-roadmap.md | sprint board |
| /art | modules/03-art-audio-spec.md | asset contracts |
| /arch | modules/04-clean-architecture.md | gameplay boundaries |
| /juice | modules/05-game-feel-juice.md | feedback |
| /narrative | modules/06-narrative-data.md | story data |
| /ui | modules/07-ui-accessibility.md | accessible HUD |
| /qa | modules/08-qa-playwright-balance.md | tests and tuning |
| /security | modules/09-security-release.md | release decision |
