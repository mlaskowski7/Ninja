# Status

Updated 2026-12-28.

## Works today

- Title screen with a chapter picker, three full levels and a results screen.
- Running, coyote time, jump buffering, double jump, slide, three-hit combo and
  throwing chopsticks. Noodle stands are checkpoints.
- Three kinds of Hungry villager, fish cakes to collect, onigiri as health.
- Sound effects and music for the title and the level.
- A bot that finishes the level silently and off-screen: `cargo run --example playtest`.
- Mac app bundle with an icon: `tools/bundle_mac.sh`.

- Story scenes, a stampede chase and the Big Gramps boss finish chapter 1.
- The hero is Kage. Prologue and epilogue are illustrated, Kage and Suzu talk in
  chat boxes during the level.
- On-screen keycaps light up and can be clicked. Esc opens the tea break.
- Chapter 2, Lantern Night: rooftops, Express couriers whose parcels can be slashed
  back, timed fireworks and the Suzu boss fight.
- Chapter 3, the Steam Keep: conveyor belts, steam vents, Kettlebots that lob hot rice,
  the Shogun Kurogane boss fight and the end of the story.
- Daylight and ground colours change along the level.

## Next

1. Endless Delivery mode and autosave.

## Known gaps

- The owner has played an early version of level 1 only. Boss difficulty and all of
  chapters 2 and 3 have been tried by the bot, not by a person.
- The results screen is plain text.
- `tools/make_audio.py` still has more comments than the conventions allow.
