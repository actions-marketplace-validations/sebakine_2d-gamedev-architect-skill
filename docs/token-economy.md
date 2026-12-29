# Context & Token Economy

GDA keeps sessions lean through **three architectural mechanisms** rather than omitting design or visual craft:

1. **Selective single-phase loading**: `SKILL.md` loads only the active module from `routes.json`, one engine guide and one genre guide when needed (`o200k_base` ceilings verified by `python scripts/measure_tokens.py`: router `1000`, initial state `350`, module `1500`, engine `1000`, genre `800`).
2. **Indexed dependency graph (`.gda-index.json`)**: `gda analyze --index` and `gda graph` let agents inspect only affected scripts and edges instead of scanning the entire repository on every turn.
3. **Persistent state & failure memory (`docs/STATE.md` + `docs/LESSONS.md`)**: Locked decisions stay in `<= 30` lines and resolved bugs, engine quirks or visual defects are logged once so agents never waste tokens repeating the same mistake.

Static file counts exclude chat history, tool outputs and host overhead. See [evaluation.md](evaluation.md) and [quality.md](quality.md) for measured figures and limits.
