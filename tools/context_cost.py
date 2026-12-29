"""Static context estimates for complete, explicitly named reading scenarios."""
import math
import statistics

# Route, engine, genre, roles and optional references. No private game documents.
SCENARIOS = (
    ("/pitch", "godot", "platformer", "game-designer producer", "game-design"),
    ("/art", "godot", "metroidvania", "technical-artist shader-vfx-artist sound-designer", "25d-depth"),
    ("/arch", "bevy", "roguelike", "gameplay-engineer systems-designer", "game-patterns"),
    ("/ui", "unity", "puzzle", "ui-ux-designer", "accessibility"),
    ("/debug", "phaser", "platformer", "gameplay-engineer systems-designer", "physics"),
    ("/optimize", "kaplay", "bullet-hell", "qa-engineer performance-engineer", "optimization"),
)


def measure(routes, count, common):
    samples = {}
    for route, engine, genre, roles, references in SCENARIOS:
        paths = [routes[route], f"engines/{engine}/GUIDE.md", f"genres/{genre}/GUIDE.md"]
        paths.extend(f"agents/{name}.md" for name in roles.split())
        paths.extend(f"references/{name}.md" for name in references.split())
        costs = {path: count(path) for path in paths}
        samples[route] = {"files": costs, "total": common + sum(costs.values())}
    totals = sorted(row["total"] for row in samples.values())
    return {"encoding": "o200k_base", "samples": samples, "median": statistics.median(totals),
            "p95": totals[math.ceil(0.95 * len(totals)) - 1]}
