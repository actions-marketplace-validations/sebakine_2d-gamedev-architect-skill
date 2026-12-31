# /pitch — co-create, recommend with evidence, and get approval

Use the facts already given. For a mixed design, architecture and art brief, stay in `/pitch`. Sketch ownership, visuals and sound alongside the player loop. Produce only requested drafts, mark assumptions and wait for approval before code.

## First Game — one playable screen

For a first playable game, use the choice below only if the core action is missing. Skip the full design process unless requested. Keep an existing engine and respect its project gates. For a new standalone game, propose one short chat plan:

- Picture the opening ten seconds. Show the goal, first input and immediate feedback. Pick one genre-specific decision (e.g. tap to jump vs hold to jump higher). Recommend a default. Reuse answers.
- Agree on start, obstacle, win, loss and retry, or a natural endpoint for open play. Defer one extra feature. For desktop with no tools, suggest a self-contained HTML file with styled visuals and sound after input. For touch, include visible controls.
- Cover scope and ownership inline. One round, one update loop owns rules and resets, input sends actions, rendering reads state. Ask once for explicit approval to build that plan. If already approved, proceed. A request for ideas alone stops here.

Only for that approved standalone game in an empty destination, build it here without another module or planning files. Open the actual file offline, inspect a rendered frame, try the first input, reject a premature win, reach each ending and restart twice. Check for duplicate responses. Give the exact file, first move, expected change, retry and one question about feel. Mark anything unobserved as untested with a manual check. Stop after handoff. For an existing project follow normal planning and implementation gates instead.

## Step 1 — Plain-language discovery & brainstorming (zero jargon)
For a first game or “I have no idea”, start with one concrete choice in the user's language. Offer two versions of the same small scene, recommend one, then ask one question and wait. Example in Spanish:

> Un gatito cruza tejados. Podemos hacer que salte los huecos con un toque o que cambie de dirección para esquivar palomas. Empezaría con los saltos porque podrás probarlos con un solo botón. ¿Prefieres saltar o esquivar?

Keep their theme. If they delegate the choice, propose one screen, one action, a visible goal, a way to lose and an immediate retry. Show what the first ten seconds look like and one feature to save for later. Explain any technical choice through its effect on playing or sharing. Collect missing details over turns. Leave engine jargon, scoring and schedules out of this first reply. For experienced creators, go straight to unresolved tradeoffs.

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

Trace one win and one loss end-to-end without inventing mechanics. Present the proposed GDD and options to the user and **wait for explicit approval** before locking `Engine`, `Target`, `Genre`, `Loop`, `Slice` and `Language` in `docs/STATE.md` and advancing to `/plan`.
