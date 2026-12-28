# Status

Updated 2026-12-28.

## Works today

- On the title screen, click Polski or English, press L or use the right bumper.
  The game saves the language with music, effects and screen shake in
  `settings.txt`. Existing preferences keep their values and default to English.
- Story scenes, chat, signs, pickups and boss hints have Polish and English
  text. The typewriter and chat timing count characters in the selected language.
  Kurogane's hint now updates on the label attached to his health bar.
- The HUD, tea break, settings, button prompts and both results cards follow
  the chosen language. Polish scores use punkt, punkty or punktów and times
  use a decimal comma. Append `--lang=pl` to a playtest to see the Polish UI.
- An outlined, hand-drawn title and scarf ribbon keep the name legible across
  all chapter backgrounds. Three full levels and a results card with medals.
- Running, coyote time, jump buffering, double jump, slide, three-hit combo and
  throwing chopsticks. Noodle stands are checkpoints.
- Slash, throw and slide accept taps up to 110 ms early. Parrying a parcel or
  feeding a lunging villager beats contact damage in the same frame. Rice balls
  wait for a hungry hero. Long frames slow threats and movement together.
- Three kinds of Hungry villager, fish cakes to collect, onigiri as health.
- Sound effects and music for the title and the level.
- A bot that finishes the level silently and off-screen: `cargo run --example playtest`.
  Append `--fast` for a 60 Hz simulation without graphics, screenshots or a window.
  Use `endless --fast --seed=1626` to repeat a layout. The bot now measures
  timeout in game time and fails if the crowd catches it before 350 m.
- The camera snaps to the player when starting or returning across a long gap.
  The HUD stays still during hits.
- Mac app bundle with an icon: `tools/bundle_mac.sh`.
- Story scenes, a stampede chase and the Big Gramps boss finish chapter 1.
- The hero is Kage. Prologue and epilogue are illustrated, Kage and Suzu talk in
  chat boxes during the level.
- On-screen keycaps light up and can be clicked. The row shows only what the hero can
  do right now, so Throw appears with the first chopsticks. Esc opens the tea break:
  the hero in the level sits down and drinks, there is no second figure.
- Chapter 2, Lantern Night: rooftops, Express couriers whose parcels can be slashed
  back, timed fireworks and the Suzu boss fight.
- Chapter 3, the Steam Keep: conveyor belts, steam vents, Kettlebots that lob hot rice,
  the Shogun Kurogane boss fight and the end of the story.
- Endless Run (`src/game/endless.rs`): random sections are appended ahead of the hero and
  swept up behind, a stampede chases, each metre earns one point, each cake five and each guest ten.
  Fourteen sections include Express Lane, Rooftop Shortcut, Festival Crossing
  and Last Orders. Districts change terrain and decoration.
- J or the left face button retries a chapter or the same Endless route from
  results. Space picks a fresh route in Endless. Trap cycles restart each run.
- Chapter results show the cake target and keep the fastest game time to
  hundredths of a second alongside medals and cakes. Older saves still work.
- Best results are saved to `~/Library/Application Support/Ninja/save.txt`
  (`src/game/save.rs`). Hidden runs never read or write it.
- Daylight and ground colours change along the level.
- Kurogane's bar signals when to return rice and when to slash. A final hit
  on a boss cancels simultaneous damage and clears outstanding boss projectiles.
- A shadow marks the next landing surface. Steam vents and fireworks show a
  growing warning before firing. The HUD maps noodle stands and the finish,
  or tracks distance, guests and the personal best in Endless Run.
- Keyboard, mouse and controller prompts follow the last input. Use the stick
  or D-pad to choose a chapter, Start or Esc to skip a scene, Select or Backspace
  to return to the title from tea or results. Direction keys take priority
  over a held stick, and button pictures use the same bindings as movement.
- In the tea break, click the controls or press M, V and R to adjust music,
  effects and camera shake independently. Settings live beside the save in
  `settings.txt`. Switching away pauses play until you choose to resume.
  Hidden runs skip the audio device and never read or write either file.

## Verification

- Tests cover language-only preference changes, clicks on the language
  button, both versions of every story page, tied times and the Polish guard hints.
- Measured the width of all 47 story pages, signs, tutorial prompts, chapter
  names and level dialogue in both languages with Bevy on Linux. See the
  [Polish prologue](images/story-pl.png).
- All twelve bot scenes passed off-screen on Linux with Bevy's X11 feature.
  The three boss runs began at their checkpoints. The Endless Run bot reached
  350 m. The separate `caught` scene deliberately stops and checks the results.
- The [README](../README.md) shows the title, a steam warning and the tea
  controls captured in the game. The controller checks used simulated input.

## Next

1. Balance everything after the owner has played it.
2. Try the new high routes and check chase pressure on the moving belts.

## Known gaps

- The owner has played an early version of level 1 only. Boss difficulty and all of
  chapters 2 and 3 have been tried by the bot, not by a person.
- Only best results are saved, not the position inside a level.
- `tools/make_audio.py` still has more comments than the conventions allow.
