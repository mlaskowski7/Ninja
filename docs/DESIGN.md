# Ninja: design

A bright, silly cartoon platformer with tight controls. Jokes in the drawing and
the story, never in the handling.

## Story

For four hundred years the village of Nabe has kept one pot of soup simmering:
the Eternal Broth. It is so good that even the dead come back once a year for a
bowl, then go politely back to bed.

Last night somebody in very shiny shoes stole the pot. Now the dead are up, unfed
and nibbling the neighbours. Only one ninja is left to fetch it back: **Kage**,
who lost one race to their sister Suzu years ago and never ran again.

Suzu left the noodle shop for the Express, and she is the thief. She does not want
to be: the Shogun has threatened to boil the whole valley if he does not get his
soup. She turns up along the way, always one leap ahead and visibly scared.

The hero's name lives in one place: `HERO_NAME` in `src/game/cast.rs`. Story lines
in `src/game/script.rs` use `{hero}`.

Story is told three ways: illustrated scenes between levels, short non-blocking
chat boxes while running, and Suzu's appearances in the level.

| Chapter | World | Enemies | Boss |
| --- | --- | --- | --- |
| 1. The Bamboo Road | Golden morning, bamboo, mist | The Hungry: undead villagers in bibs | Big Gramps, first in the queue since 1626 |
| 2. Lantern Night | Festival rooftops, giant moon | Express ninjas, a rival delivery firm | Suzu, Kage's sister and the Express's star courier |
| 3. The Steam Keep | Copper pipes, crimson sky | Kettlebots that spit hot bolts | Shogun Kurogane, a rice cooker the size of a house |

The Shogun cannot taste anything. He stole the soup to find out what everyone
was so happy about, and because nobody had ever invited him to dinner. The
ending is a very long table with the village, the dead, the Express and one
enormous rice cooker sitting at it.

**Endless Run** is a score run in the spirit of the original game: the road never ends,
the hungry crowd is always behind, and new dangers join every second section.

## Look

- Thick dark outlines, flat colour, one soft shadow shape, one highlight.
- Rayman-style bodies: big head, small body, floating hands and feet, no limbs.
  This is funnier and lets code animate everything with squash and stretch.
- Huge expressive eyes. Every character blinks, looks at its target and panics.
- Backgrounds are light, hazy and low contrast so the characters always pop.
- Kage owns purple with a red scarf. Enemy danger is always orange-red.
- Defeated enemies are fed, not killed: a blissful face, then a puff of steam.

## Feel

- Forgiving input: coyote time, jump buffering, variable jump height.
- Weight: hit-stop, camera shake, sparks and knockback on every hit.
- Every attack is telegraphed and every threat has an answer: slide under, jump
  over, cut down, or bat back.
- Slashing a projectile returns it to its sender.
- Failure costs seconds: noodle stands are frequent checkpoints.

## From the old game

| Old game | This game |
| --- | --- |
| Jump, slide, melee, throw | Same verbs, plus combo, double jump, deflect, dash |
| Knife pickup unlocks throwing | Throwing chopsticks found in chapter 1 |
| Zombie chasing from the left | Stampede sequences |
| Enemy ninja, robot with a gun | Chapters 2 and 3 |
| Bushes slow you unless cut | Sticky rice bushes, same rule |
| Score, high score, save | Fish cakes, endless mode, autosave |
