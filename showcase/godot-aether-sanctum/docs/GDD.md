# Aether Sanctum — Game Design Document

## Vision & Pillar
**Aether Sanctum** is an atmospheric 2D Action-Platformer / Metroidvania vertical slice built in Godot 4.7 (Forward+). Players embody a hooded Relic Hunter traversing four interconnected sunken basalt chambers to gather three bioluminescent **Aether Crystals** and unseal the ancient **Sanctuary Portal**.

## Core Loop
1. **Traverse**: Sprint, variable-height jump (`90 ms` coyote, `120 ms` jump buffer), wall-slide + wall-jump up basalt chimneys, and dash with afterimage trails + invulnerability frames.
2. **Combat**: Read hovering **Ancient Sentinel** orange-core charge telegraphs; cleave them with an arcane crescent sword slash (`55 ms` hitstop, knockback, hit-flash shader, shatter bursts) or dash through their lunge.
3. **Progression**: Absorb 3 Aether Crystals across elevated shrines and vertical alcoves. Reaching the Sanctuary Portal early (`< 3` crystals) triggers a sealed amber rejection feedback; reaching `3/3` unseals the cyan vortex and enables victory.

## Visual & Audio Craft
- Hand-painted 2D sprites paired with tangent-space Sobel **Normal Maps** (`CanvasTexture`) reacting to warm flickering `PointLight2D` braziers (`shadow_enabled = true`), `LightOccluder2D` columns, cyan crystal auras, and crimson Sentinel flares.
- Multi-layer `Parallax2D` cavern depth, volumetric diagonal `god_rays.gdshader`, `actor_fx.gdshader` hit-flash + rim glow, `slash_arc.gdshader` additive HDR blade arc, and `WorldEnvironment` ACES Filmic Glow/Bloom.
- 12 layered 48 kHz WAV assets routed through `Master` (Compressor), `SFX` (Cavern Reverb, pitch jitter, `55 ms` debounce), `Ambience` (seamless 8 s loop), and `UI`.
- Accessibility: `M` audio mute toggle, `V` reduced-motion toggle (freezes shake/hitstop/bob/rays), shape + color crystal redundancy (`◆` / `◇`), keyboard + mouse + gamepad input.
