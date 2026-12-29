# Battery Room — One-Page GDD

- **Goal:** Retrieve the battery and open the exit gate.
- **Fail condition:** Falling into the pit resets the room and battery state.
- **Negative test:** Interacting with the gate before collecting the battery must keep the gate closed.

GDA-Requires: scripts/player.gd
GDA-Requires: scripts/gate.gd
