# Roadmap — Aether Sanctum Vertical Slice

- **Milestone 1 (Domain & Contracts)**: Pure `RefCounted` locomotion (coyote, buffer, wall-jump, dash), combat stats (i-frames, dedup), and `SanctumFlow` negative gate verified headlessly.
- **Milestone 2 (Art, Lighting & Shaders)**: Hand-painted 2D art plates processed with clean alpha cutouts + tangent-space normal maps, `CanvasTexture`, `PointLight2D` shadows, `Parallax2D`, ACES HDR glow, and custom GLSL shaders.
- **Milestone 3 (Playable Slice & Audio)**: 4-chamber 2720 px level, patrolling/lunging Sentinels, 12 layered 48 kHz WAV cues on `AudioServer` buses, minimal dark-fantasy HUD, and clean reset loop.
- **Milestone 4 (Verification)**: Headless test suite (`5/5`), `gda validate`, `gda analyze --strict`, `gda slop --strict`, live Vulkan screenshots, and human playtest approval.
