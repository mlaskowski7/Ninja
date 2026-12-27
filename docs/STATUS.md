# Status

Updated 2026-12-27.

## Works today

- Title screen, one full level (Bamboo Road) and a results screen.
- Running, coyote time, jump buffering, double jump, slide, three-hit combo and
  throwing chopsticks. Noodle stands are checkpoints.
- Three kinds of Hungry villager, naruto to collect, onigiri as health.
- Sound effects and music for the title and the level.
- A bot that finishes the level silently and off-screen: `cargo run --example playtest`.
- Mac app bundle with an icon: `tools/bundle_mac.sh`.

## Next

1. Finish chapter 1: story scenes, the stampede and the Big Gramps boss.
2. Chapter 2 (Lantern Night, Express ninjas, boss Suzu).
3. Chapter 3 (Steam Keep, Kettlebots, boss Shogun Kurogane).
4. Endless Delivery mode and autosave.

## Known gaps

- Nobody has tuned the feel by hand yet, only the bot has played it.
- The results screen is plain text.
- `tools/make_audio.py` still has more comments than the conventions allow.
