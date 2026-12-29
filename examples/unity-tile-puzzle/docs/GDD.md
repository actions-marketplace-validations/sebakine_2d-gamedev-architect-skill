# Tile Puzzle — One-Page GDD

- **Goal:** Slide numbered tiles into order within 20 moves.
- **Fail condition:** Exceeding the move budget offers a clean board reset.
- **Negative test:** Sliding a tile onto its own index must not increment `Moves`.

GDA-Requires: Assets/Scripts/TileBoard.cs
