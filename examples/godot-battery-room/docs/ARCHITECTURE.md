# Architecture — Battery Room

- `scripts/player.gd`: Kinematic movement only (`CharacterBody2D`). No UI or audio coupling.
- `scripts/gate.gd`: Domain rule for battery prerequisite and `gate_opened` event.
- `scenes/room.tscn`: Composition root wiring player and gate nodes.
