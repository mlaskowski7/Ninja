# Ninja

A cartoon ninja platformer for macOS, written entirely in Rust with
[Bevy](https://bevy.org). Mochi, the noodle shop's worst delivery ninja, has to
get the village's stolen soup back before the hungry dead eat everything else.

![Bamboo Road, the first level](docs/images/bamboo-road.png)

## Play

You need [Rust](https://rustup.rs) 1.97 or newer. Nothing else.

```bash
cargo run --release
```

The first build compiles the engine and takes a while. Later builds take seconds.

If `cargo` is not found but Rust came from Homebrew, add it to your path first:

```bash
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

To get an app you can double-click, run `tools/bundle_mac.sh` and open
`build/Ninja.app`.

| Action | Keyboard |
| --- | --- |
| Run | Arrows or A D |
| Jump, and again in the air | Space |
| Slash | J or X |
| Slide | Down or S |
| Throw chopsticks | K or C |

## Documentation

| File | What it covers |
| --- | --- |
| [AGENTS.md](AGENTS.md) | How to work in this repository, for people and coding agents |
| [docs/STATUS.md](docs/STATUS.md) | What works today and what comes next |
| [docs/DESIGN.md](docs/DESIGN.md) | Story, look and rules of the game |

All art is drawn by code in `src/art` and all audio is synthesised by
`tools/make_audio.py`, so nothing in here is third-party.
