# /pitch — co-create, recommend with evidence, and get approval

Use the facts already given. For a mixed design, architecture and art brief, stay in `/pitch`. Sketch ownership, visuals and sound alongside the player loop. Produce only requested drafts, mark assumptions and wait for approval before code.

## First Game — one playable screen

For a first standalone game skip the full GDD unless requested. Reuse answers. If the action is missing, offer the choice below. Propose in chat:

- Opening ten seconds, one control, feedback, obstacle, goal, loss and retry (or open-play milestone). Defer one feature.
- For offline desktop suggest styled, self-contained HTML with sound after input. On touch show controls.
- One loop owns rules and resets. Input sends actions, rendering reads state. Ask once for explicit build approval unless already given. Stop for ideas alone.

Only with approval and an empty destination, build here without extra modules or planning files. Open offline, inspect a frame, try input, reject early wins, reach each ending and restart twice checking for duplicate events. Give file, first move, expected change, retry, one feel question and manual checks for untested behavior. Stop. For existing projects retain engine and normal implementation gates.

## Step 1 — Plain-language discovery & brainstorming (zero jargon)
For a first game or “I have no idea”, start with one concrete choice in the user's language. Offer two versions of the same small scene, recommend one, then ask one question and wait. Example in Spanish:

> Un gatito cruza tejados. Podemos hacer que salte los huecos con un toque o que cambie de dirección para esquivar palomas. Empezaría con los saltos porque podrás probarlos con un solo botón. ¿Prefieres saltar o esquivar?

Keep their theme. If choices are delegated use the defaults above. Explain technical tradeoffs through play or sharing. Skip jargon, schedules and scoring initially. For experts focus on unresolved tradeoffs.

Otherwise ask at most three missing questions about the player's repeated action, win/loss, references, platform, style or time budget. Offer 2–3 concrete twists with tradeoffs.

## Step 2 — Engine and production

If undecided or asked, recommend one engine tied to the intended experience, target and art. Explain the tradeoff.

- Godot 4 — fast scene iteration and 2D lights for atmospheric platformers, heavier web export.
- Phaser / KAPLAY — share an arcade or puzzle game by URL, account for browser audio and memory limits.
- Unity — mature profiling, mobile SDKs and URP for multiplatform development, heavier builds and licensing considerations.
- Bevy (Rust) — code-first ECS for dense simulations, longer builds and fewer visual editing tools.

Pair the engine choice with an explicit **Visual & Audio Track** (**Artisan Pixel-Art** vs **Lit Hand-Painted 2D/2.5D** vs **Stylized Vector**) and asset sourcing strategy (image-gen + cutout/normal-map pipeline, licensed studio packs, or custom art).

## Step 3 — Scope check, GDD & explicit approval gate
Score candidate mechanics against weakest device, input count, animation cost, persistence and external dependencies (`0` proven, `1` uncertain, `2` blocked). Defer blocked mechanics and reserve 25% of available hours for integration, visual polish and testing.

For a requested design document, write in clear, human, explanatory yet technical prose (never dry keyword checklists) in `docs/GDD.md`. When architecture is requested alongside design, include concise Architectural Decision Records (why X over Y) and the concrete project folder/file layout. For discovery alone, keep the proposal in chat.
- **Promise** — one sentence naming audience, core verb and tension.
- **Loop** — input → decision → consequence → readable feedback → retry or advance.
- **Visual & Audio Direction** — art track, camera mode (fixed vs scrolling), lighting/shader bar, asset source and audio mood.
- **Slice** — playable scope, obstacles, start, goal, loss, restart and supported inputs.
- **Targets** — engine/version, build platform, viewport, frame budget and weakest device.
- **Acceptance** — observable pass/fail scenarios, including a **negative acceptance test** for every gated action before its prerequisite is met (attempted action, unchanged state, observable rejection).
- **Cost and cuts** — cadence (`jam`, `slice`, `milestone`, `maintenance`), hours, top risk experiment with fallback, and deferred features.

Trace one win and one loss end-to-end without inventing mechanics. Present the proposed GDD and options to the user and **wait for explicit approval** before locking `Engine`, `Target`, `Genre`, `Loop`, `Slice` and `Language` and advancing to `/plan`. Persist decisions only with agreed tracking.
