"""Create a non-destructive 2D game workspace using only Python 3.10+."""
import argparse
from pathlib import Path

SKILL = Path(__file__).resolve().parents[1]
ROOTS = {"godot": "features", "unity": "Assets/Game/Features", "web": "src/features", "bevy": "src/features"}
DOMAINS = ("Movement", "Combat", "Level", "Feedback", "HUD")
LAYERS = ("Domain", "Application", "Adapters")


def initial_state(engine: str) -> str:
    template = (SKILL / "templates/STATE_TEMPLATE.md").read_text(encoding="utf-8")
    return template.replace("Engine=undecided", f"Engine={engine}").replace(
        "Locked=none", "Locked=Engine"
    )


def validate_engine(root: Path, engine: str) -> None:
    markers = {"godot": "project.godot", "unity": "ProjectSettings/ProjectVersion.txt"}
    for detected, marker in markers.items():
        if detected != engine and (root / marker).is_file():
            raise ValueError(f"Found {marker}, refusing mixed engines")
    cargo = root / "Cargo.toml"
    if engine != "bevy" and cargo.is_file() and "bevy" in cargo.read_text(encoding="utf-8-sig"):
        raise ValueError("Found Cargo.toml with bevy, refusing mixed engines")
    state = root / "docs/STATE.md"
    if state.is_file():
        lines = state.read_text(encoding="utf-8-sig").splitlines()
        engines = [line.partition("=")[2].strip().lower() for line in lines
                   if line.startswith("Engine=")]
        aliases = {"phaser": "web", "kaplay": "web", "godot 4": "godot"}
        if [aliases.get(value, value) for value in engines] != [engine]:
            raise ValueError("Resolve Engine in existing docs/STATE.md before initialization")


def starter_files(engine: str) -> dict[str, str]:
    return {
        "docs/STATE.md": initial_state(engine),
        "docs/GDD.md": "# Game design\n\nDiscovery is open. Co-create options, recommend "
                       "engine and visual direction with evidence, and get user approval before coding.\n",
        "docs/ROADMAP.md": "# Vertical slice\n\n| Week | Status | Acceptance |\n"
                           "|---|---|---|\n| 1 | Discovery | Play through win and loss |\n"
                           "| 2 | Backlog | Verify exported level and visual quality on target hardware |\n",
        "docs/LESSONS.md": (SKILL / "templates/LESSONS_TEMPLATE.md").read_text(encoding="utf-8"),
        "data/dialogues.json": '{"version":1,"nodes":[]}\n',
        "data/quests.csv": "id,kind,requires,dialogue,event,count,reward\n",
        "data/balance.csv": "enemy,hp,raw,armor,interval_s,hits,ttk_s,reward,cost,price,runs\n",
        f"{ROOTS[engine]}/README.md": "# Gameplay boundaries\n\nDomain owns deterministic "
        "rules. Application defines commands and ports. Adapters wire engine input, "
        "physics and presentation. Publish state changes to HUD and Feedback.\n",
    }


def initialize(root: Path, engine: str) -> int:
    if root == SKILL:
        raise ValueError("Choose a game directory outside the skill root")
    files = starter_files(engine)
    directories = {Path(name).parent for name in files}
    directories.update(Path(ROOTS[engine], domain, layer)
                       for domain in DOMAINS for layer in LAYERS)
    directories.add(Path({"godot": "test/unit", "unity": "Assets/Tests/EditMode",
                          "web": "tests", "bevy": "tests"}[engine]))
    for relative in [*directories, *map(Path, files)]:
        target = root / relative
        if target.resolve() != target:
            raise ValueError(f"Refusing redirected path {target}")
        for parent in (target, *target.parents):
            if parent == root.parent:
                break
            if parent.exists() and (parent != target or relative in directories):
                if not parent.is_dir():
                    raise ValueError(f"Expected a directory at {parent}")
        if relative.as_posix() in files and target.exists() and not target.is_file():
            raise ValueError(f"Expected a regular file at {target}")
    validate_engine(root, engine)
    for directory in sorted(directories):
        (root / directory).mkdir(parents=True, exist_ok=True)
    created = 0
    for name, content in files.items():
        try:
            with (root / name).open("x", encoding="utf-8", newline="\n") as output:
                output.write(content)
            created += 1
        except FileExistsError:
            continue
    return created


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", required=True, choices=sorted(ROOTS))
    parser.add_argument("--root", type=Path, default=Path.cwd())
    args = parser.parse_args()
    try:
        root = args.root.expanduser().resolve()
        count = initialize(root, args.engine)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(f"{args.engine} at {root}: created {count} files, preserved existing files.")


if __name__ == "__main__":
    main()
