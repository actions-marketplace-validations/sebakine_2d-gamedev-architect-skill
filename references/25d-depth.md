# 2.5D & HD-2D Depth

Treat 2.5D as 2D simulation rules rendered with controlled depth layers. Keep collision shapes and movement math strictly 2D (XZ or XY plane) so gameplay stays deterministic and easy to tune.

- **Depth ordering**: Use explicit Y-sort or Z-layer bands (background parallax, floor decals, ground shadows, actors, foreground occlusion, HUD). Never fight z-buffer flicker with arbitrary offsets.
- **Camera & pixel integrity**: Choose either an orthographic camera for crisp pixel scaling or a narrow-FOV perspective camera (25-35 deg) with billboarded sprites and Nearest filtering.
- **Grounding & readability**: Anchor every airborne actor with a projected ground shadow so jump landings stay readable; cap parallax layers and real-time lights to stay within the mobile/target frame budget.
