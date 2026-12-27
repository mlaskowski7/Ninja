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
| Let a bot play the level, silent and off-screen | `cargo run --example playtest` (add `stampede`, `boss`, `tea`, `lanterns`, `fireworks`, `suzu`, `keep`, `vents`, `shogun`, `endless` or `caught` to start there; several can run at once), then open `target/playtest/*/` |
| Build the Mac app into `build/Ninja.app` | `tools/bundle_mac.sh` |
| Check that the built app starts, silent and invisible | `build/Ninja.app/Contents/MacOS/ninja --hidden`, then stop it |
| Rebuild music and sounds | `python3 tools/make_audio.py` (needs numpy) |

## Decisions already made

- All Rust with Bevy, no Godot and no visual editor. This was the owner's choice.
- Bevy is built with 2D features only. Adding features slows every clean build.
- Art is vector code painted with `tiny-skia` into textures at startup. There are
  no image files to edit: change the code in `src/art` and re-render the sheet.
- Characters are floating parts (head, body, hands, feet) posed by code.
- The old game at `mlaskowski7/2dGame` is reference only. Never change it.

## Adding a chapter

Add a variant to `Chapter` in `src/game/chapter.rs`; the compiler then lists what it
needs: a course, opening and ending lines, music, terrain, decor and scenery. The
tests there check that every platform can be reached.

## Conventions

- Conventional commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`),
  small and frequent. Every commit builds.
- Self-explanatory code instead of comments. Comment only a non-obvious why.
- Functions do one thing, under about 30 lines. Enums instead of `bool` parameters.
- No `unwrap()`. Use `?` with context, or `expect` with the reason it cannot fail.
- Game rules live in plain functions with unit tests. Bevy systems stay thin.
- Automated runs must be silent and invisible: always use `Presence::Hidden`.
  The owner is usually working on the same Mac.
- Update `docs/STATUS.md` in the same commit as the change it describes.
