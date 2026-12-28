# Ninja

A cartoon ninja platformer for macOS, written entirely in Rust with
[Bevy](https://bevy.org). Kage, the noodle shop's last delivery ninja, has to
get the village's stolen soup back before the hungry dead eat everything else.

![Choosing Lantern Night on the title screen](docs/images/title.png)

**Po polsku** · Na ekranie tytułowym kliknij **Polski**, naciśnij **L** albo
użyj **RB / R1** na padzie. Gra zapamięta twój wybór.

## Play

On macOS, install [Rust](https://rustup.rs) 1.97 or newer.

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

## Controls

| Action | Keyboard | Controller |
| --- | --- | --- |
| Switch between English and Polish on the title screen | L | Right bumper |
| Run or choose a chapter | Left / Right or A / D | Left stick or D-pad |
| Confirm or advance dialogue | Space or Enter | Bottom face button |
| Jump, then jump again in midair | Space, W or Up | Bottom face button |
| Slash or return a projectile | J, X or Q | Left face button |
| Slide | Down or S | Right face button |
| Throw chopsticks after finding a bundle | K, C or E | Top face button |
| Take a tea break, resume or skip a story scene | Esc | Start |
| Retry a chapter or repeat an Endless route from results | J | Left face button |
| Return to the title from tea or results | Backspace | Select |

The gold dot on a controller prompt marks the face button to press. You can
also click the chapter signs and on-screen controls.

### Language

English is the default. Choose **Polski** on the title screen to switch the
story, signs, menus and controls to Polish. Choose **English** to switch back.
Both languages use the same progress and records.

<details>
<summary>See the Polish opening scene</summary>

![The opening of the story in Polish](docs/images/story-pl.png)

</details>

### The delivery

Follow the gold diamonds to the next noodle stand. Each stand refills your
health the first time you visit and becomes your checkpoint. Pick up onigiri
to recover health between stands. Watch the shadow below Kage to line up
landings. A growing red triangle means a vent or firework is about to go off.

![A warning over the first steam vent in the Keep](docs/images/steam-keep.png)

Earn a medal for finishing, another for collecting at least 80% of the fish
cakes, and a third for finishing without fainting. The results card gives
the exact cake target. Best times, medal counts and cake totals are saved
independently.

### Endless Run

Outrun the crowd for a point per metre, five per fish cake and ten per guest
fed. On the results card press **J** to try the same layout again or **Space**
for a new road. Look for an upper path above the couriers.

### Tea break

Click a percentage to cycle from full strength to off in 25% steps.
Use **M** for music, **V** for sound effects and **R** for camera shake.
On a controller use D-pad up, D-pad down and the left bumper. The game also
pauses when you switch windows. Resume when you are ready.

![Kage having tea with the three settings at 75 percent](docs/images/tea-break.png)

## Off-screen playtests

The bot runs silently and never touches player saves. The first command
captures frames in `target/playtest/`. The others simulate 60 updates per
second without a window or graphics device.

```bash
cargo run --example playtest -- tea --lang=pl
cargo run --example playtest -- shogun --fast
cargo run --example playtest -- endless --fast --seed=1626
```

On Linux add `--features bevy/x11` before the argument separator. Building
also needs the ALSA, udev and fontconfig development libraries.

## Documentation

| File | What it covers |
| --- | --- |
| [AGENTS.md](AGENTS.md) | How to work in this repository, for people and coding agents |
| [docs/STATUS.md](docs/STATUS.md) | What works today and what comes next |
| [docs/DESIGN.md](docs/DESIGN.md) | Story, look and rules of the game |

All art is drawn by code in `src/art` and all audio is synthesised by
`tools/make_audio.py`, so nothing in here is third-party.
