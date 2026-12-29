# physics

Keep 2D simulation deterministic, unit-consistent and decoupled from render frame rates.

- **Fixed timestep & tunneling:** Step physics at a fixed rate (typically 60 Hz, `dt = 1/60 s`). A body moving `600 px/s` travels `10 px` per tick — sweep/continuous-check projectiles or fast dashes against walls thinner than one step distance and test diagonal corners explicitly.
- **Platformer arc math:** Define jump height `h` and time-to-apex `t` in tiles/design units, deriving ascent gravity `2h / t^2` and launch velocity `-2h / t` (inverting Y in up-positive adapters). Apply 1.5–1.8× gravity on descent with a hard terminal velocity cap.
- **Coyote & jump-buffer boundaries:** Track explicit millisecond deadlines (such as 90 ms coyote, 120 ms jump buffer), consume both on launch, disarm coyote until fresh floor contact and unit-test exact boundary ticks (`89/91 ms` and `119/121 ms`).
- **Slopes & moving platforms:** Snap grounded bodies cleanly on slopes without idle drift and apply moving-platform displacement once per fixed tick without double-scaling velocity on jump-off.
