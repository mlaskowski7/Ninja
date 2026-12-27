# Working on Ninja

Read `docs/STATUS.md` first: it says what works and what to do next. Read
`docs/DESIGN.md` before changing story, look or rules.

## Commands

Rust may only be on the path after `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.

| Goal | Command |
| --- | --- |
| Play | `cargo run --release` |
| Check before committing | `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` |
| Render the art without starting the game | `cargo run --example art_sheet`, then open `target/art/*.png` |
| Rebuild music and sounds | `python3 tools/make_audio.py` (needs numpy) |

## Decisions already made

- All Rust with Bevy, no Godot and no visual editor. This was the owner's choice.
- Bevy is built with 2D features only. Adding features slows every clean build.
- Art is vector code painted with `tiny-skia` into textures at startup. There are
  no image files to edit: change the code in `src/art` and re-render the sheet.
- Characters are floating parts (head, body, hands, feet) posed by code.
- The old game at `mlaskowski7/2dGame` is reference only. Never change it.

## Conventions

- Conventional commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`),
  small and frequent. Every commit builds.
- Self-explanatory code instead of comments. Comment only a non-obvious why.
- Functions do one thing, under about 30 lines. Enums instead of `bool` parameters.
- No `unwrap()`. Use `?` with context, or `expect` with the reason it cannot fail.
- Game rules live in plain functions with unit tests. Bevy systems stay thin.
- Update `docs/STATUS.md` in the same commit as the change it describes.
