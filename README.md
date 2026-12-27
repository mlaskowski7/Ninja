# Ninja

A 2D action platformer for macOS, made with Godot 4.8. It is a from-scratch
successor to an old SFML game: a ninja running right, sliding, slashing and
throwing kunai at the undead, rival ninjas and robots.

## Play from source

1. Install Godot: `brew install --cask godot`
2. Run `godot --path .` in this folder, or import `project.godot` in Godot and press the play button.

## Layout

- `scripts/` game code (GDScript)
- `audio/` generated music and sounds; rebuild with `python3 tools/make_audio.py`
- `docs/DESIGN.md` story, look and rules

All art is drawn by code and all audio is synthesised, so nothing here is third-party.
