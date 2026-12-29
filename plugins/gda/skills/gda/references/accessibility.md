# accessibility

Treat accessibility as part of the core architecture, never a late skin.

- **Visual redundancy & contrast:** Pair every color-coded state (health, locks, hazards, rarity) with an unmistakable silhouette, icon or pattern. Verify readable figure-ground contrast on both dark and light scenes.
- **Input & focus navigation:** Support keyboard-only and gamepad-only menu traversal with explicit focus graphs; restore prior focus when closing modals. Provide key remapping, toggle alternatives to holds and `>= 44 pt` / `48 dp` touch hit targets inside OS safe-area bounds.
- **Audio, motion & text:** Complete one full playable test muted (confirming visual cues and speaker-attributed captions convey every warning) and one with reduced motion/flash enabled (no screen shake or rapid full-screen strobes). Verify 200% text scaling and 30–50% localization expansion without clipping.
