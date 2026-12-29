# /art — fix units before drawing

Write `docs/ART_AUDIO.md` with the following import and playback contracts. Confirm proposed values before locking Resolution and PPU.

| Tile px | Logical viewport | Tiles | Pixels per world unit |
|---:|---|---|---:|
| 16 | 320×180 | 20×11.25 | 16 |
| 32 | 640×360 | 20×11.25 | 32 |
| 64 | 1280×720 | 20×11.25 | 64 |

One tile is one design unit. In Unity set sprite PPU accordingly and orthographic half-height to viewport height / (2 × PPU). In pixel-based Godot and Web coordinates multiply design distances by PPU once. Snap presentation only. Use nearest sampling, no mipmaps for fixed-scale sprites, lossless RGBA export from an indexed master. Reserve index 0 for transparent pixels. Example opaque ramp #151829, #364564, #68B8AB, #FFE7AC. Distinguish threats by silhouette too.

Fit with floor(min(available width/base width, available height/base height)) in physical pixels. Center and letterbox. If below one, specify a smaller logical viewport or explicitly test fractional downsampling. Recompute on resize, rotation and pixel ratio changes. Intersect the displayed game rect with OS safe bounds or CSS safe-area insets in common units. Invert letterbox offset and scale for pointer and HUD placement.

Example asset prompt for a 16 px grid

> Original brass beetle courier, side view, transparent 192×96 PNG, 6 columns × 3 rows, 32×32 cells, pivot (16,28) from top left. Idle row 0 frames 0–3 at 6 fps loop, run row 1 frames 0–5 at 12 fps loop, impact row 2 frames 0–2 at 15 fps once. Leave unused cells transparent. Fixed palette above, no text, shadows or antialiasing.

Shader prompt

> Produce separate GLSL ES 3.00 and Unity HLSL sprite fragments. Sample atlas texture coordinates once, interpolate straight RGB toward white by clamped hitStrength, preserve alpha, no time dependency. Verify 0 matches source and 1 preserves the outline. Document blend mode and mobile precision.

Check cell bounds, pivot drift, palette count and atlas bleed after import. Record creator and redistribution rights. Route events into separate music, SFX and UI buses. On danger enter crossfade synchronized loops over 400 ms, exit after 1 s clear. Limit impacts to four voices, debounce identical triggers for 60 ms. Keep 48 kHz WAV masters, export target-supported compressed loops, verify seams, unlock browser audio on user gesture and test silent play. Record accepted dimensions and pending asset IDs in Next.
