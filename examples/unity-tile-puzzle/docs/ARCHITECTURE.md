# Architecture — Tile Puzzle

- `Assets/Scripts/TileBoard.cs`: Pure C# board rules without `MonoBehaviour` UI or audio coupling.
- `Assets/Scenes/Puzzle.unity`: Scene referencing `TileBoard.cs` via its `.meta` GUID (`1a2b3c4d5e6f708192a3b4c5d6e7f809`).
