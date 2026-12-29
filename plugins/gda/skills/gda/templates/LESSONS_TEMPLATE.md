# Lessons Learned & Failure Memory

Read this file before implementing, refactoring or debugging. Append one concise row whenever a defect, engine quirk, visual flaw or user rejection is resolved so the team never repeats the mistake or wastes context rediscovering it.

| ID | Area | Symptom | Root Cause | Verified Fix | Prevention Rule |
|---|---|---|---|---|---|
| L-001 | example | Headless test reads nil `@onready` node | Scene instantiated inside the SceneTree constructor before ready pass | Instantiate inside `_initialize()` via `call_deferred()` | Always defer scene instantiation in Godot headless test scripts |
