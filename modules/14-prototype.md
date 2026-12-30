# /prototype

Use the approved loop and existing controls. Consult gameplay-engineer criteria only for unresolved simulation questions.

Build the smallest playable slice with input, obstacle, goal and reset. Separate deterministic simulation from rendering so rules stay testable in `<= 4` clean folders (no empty scaffolding). Read `docs/LESSONS.md` only if it exists.

**Quality vs graybox boundary**:
- For a **multi-week vertical slice**, keep `/prototype` as an internal geometry graybox and upgrade visuals/audio in `/art` and `/juice` before showing players.
- For a **beginner or express playable web build** (*play today / <10 min*), deliver a **double-click runnable HTML5 build (`file://` ready, zero terminal required)** with cohesive illustrated/styled visuals, clear silhouettes, crisp layered sound (`M` mute) and at least one verified rendered browser screenshot — never flat untextured coder-art boxes.

Verify four observable transitions before leaving graybox:
1. Clean start with responsive input and zero console/runtime errors.
2. Prerequisite rejection (e.g. touching a locked exit without the key changes nothing).
3. Complete win state and complete loss state.
4. Two consecutive full restarts with identical initial coordinates, timers, counters and active listeners.

Include controls, run/test commands and observed results in the handoff. Save `docs/PROTOTYPE.md` only if requested. Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to `/art` or the next testable action.

## Let the creator try it

End with a short play card in their language. Give the tested launch command and working directory or exact editor steps, first control, expected response, how to lose and retry, and one question about the feel. For example, “Tap once at the edge. The cat should land on the next roof. Miss a jump and tap Retry. Was it clear when to jump?” Use the actual game controls. Never invent a link or claim a run you could not perform. For a blocked launch, give the first missing prerequisite and one check the user can do. For developers, include the repeatable test and observed result.
