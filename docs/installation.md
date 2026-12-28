# Install and update

Use Python 3.10+. Run `python scripts/install.py --host antigravity --root ../game`. Host keys and relative paths live in [the adapter map](../adapters/hosts.json). Generic writes to skills/ under your chosen root. Point the host to the installed SKILL.md. The installer refuses existing or redirected destinations.

For upgrades install to a temporary root, compare versions, backup the old skill and replace only its directory. Game docs remain in the game root. To uninstall remove only the installed skill folder. Initialization is optional and separate.
