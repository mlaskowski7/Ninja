use bevy::prelude::*;

use super::arena::{ARENA_LEFT, ARENA_RIGHT, ArenaProp, Boss, Fight};
use super::body::{Body, Solids};
use super::effects::{Burst, Shake};
use super::foe::Foe;
use super::gallery::Gallery;
use super::hero::Hero;
use super::hungry::{self, Hungry, Mood};
use super::i18n::phrase;
use super::pickups::Hazard;
use super::sound::Sound;
use super::whispers::Whisper;
use super::{Screen, Step};
use crate::art::Villager;

const GRAVITY: f32 = 2400.0;

const PATIENCE_SECONDS: f32 = 1.0;
const WINDUP_SECONDS: f32 = 0.75;
const CHARGE_SECONDS: f32 = 0.9;
const CROUCH_SECONDS: f32 = 0.6;
const DIZZY_SECONDS: f32 = 1.7;
const RECOVER_SECONDS: f32 = 0.9;
const ENRAGED_TEMPO: f32 = 0.7;
const LEAP_SPEED: f32 = 1050.0;
const LEAP_REACH: f32 = 620.0;

const WAVE_SPEED: f32 = 400.0;
const WAVE_SECONDS: f32 = 1.3;
const WAVE_SIZE: Vec2 = vec2(34.0, 34.0);
const GRANDKID_CALLS: [f32; 2] = [0.66, 0.33];

#[derive(Component, Debug)]
pub struct Gramps {
    patience: f32,
    turn: usize,
    calls: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    WakeUp,
    Charge,
    Jump,
    Land,
}

#[derive(Component, Debug)]
struct Shockwave {
    direction: f32,
    left: f32,
}

impl Default for Gramps {
    fn default() -> Self {
        Self {
            patience: PATIENCE_SECONDS,
            turn: 0,
            calls: 0,
        }
    }
}

impl Gramps {
    fn decide(
        &mut self,
        hungry: &mut Hungry,
        hunger: f32,
        body: &Body,
        seconds: f32,
    ) -> Option<Cue> {
        let tempo = if hunger <= 0.5 { ENRAGED_TEMPO } else { 1.0 };
        let (mood, cue) = match hungry.mood {
            Mood::Asleep => (Mood::Chase, Some(Cue::WakeUp)),
            Mood::Chase => (self.lose_patience(tempo, seconds), None),
            Mood::Windup { left } if left <= 0.0 => (
                Mood::Lunge {
                    left: CHARGE_SECONDS,
                },
                Some(Cue::Charge),
            ),
            Mood::Lunge { left } if left <= 0.0 || body.is_against_wall => (
                Mood::Dizzy {
                    left: DIZZY_SECONDS * tempo,
                },
                None,
            ),
            Mood::Crouch { left } if left <= 0.0 => (Mood::Leap, Some(Cue::Jump)),
            Mood::Leap if body.is_grounded => (
                Mood::Recover {
                    left: RECOVER_SECONDS * tempo,
                },
                Some(Cue::Land),
            ),
            Mood::Dizzy { left } | Mood::Recover { left } if left <= 0.0 => {
                self.patience = PATIENCE_SECONDS * tempo;
                (Mood::Chase, None)
            }
            mood => (mood.after(seconds), None),
        };
        hungry.mood = mood;
        cue
    }

    fn lose_patience(&mut self, tempo: f32, seconds: f32) -> Mood {
        self.patience -= seconds;
        if self.patience > 0.0 {
            return Mood::Chase;
        }
        self.turn += 1;
        if self.turn % 3 == 1 {
            Mood::Windup {
                left: WINDUP_SECONDS * tempo,
            }
        } else {
            Mood::Crouch {
                left: CROUCH_SECONDS * tempo,
            }
        }
    }

    fn wants_grandkids(&self, hunger: f32) -> bool {
        GRANDKID_CALLS
            .get(self.calls)
            .is_some_and(|threshold| hunger <= *threshold)
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, scheme.in_set(Step::Think))
        .add_systems(Update, (stomp, roll_waves).in_set(Step::Move))
        .add_systems(Update, call_grandkids.in_set(Step::Fight));
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    let entity = hungry::spawn(commands, gallery, Villager::BigGramps, at);
    commands.entity(entity).insert((
        Gramps::default(),
        Boss::new(
            at,
            phrase(
                "Big Gramps, first in the queue since 1626",
                "Wielki Dziadek, pierwszy w kolejce od 1626 roku",
            ),
        ),
        sleeping_gramps(),
    ));
}

fn sleeping_gramps() -> Hungry {
    Hungry::new(Villager::BigGramps).in_mood(Mood::Asleep)
}

fn scheme(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    hero: Single<(&Transform, &Hero)>,
    boss: Single<(&mut Gramps, &mut Hungry, &mut Body, &Transform, &Boss, &Foe), Without<Hero>>,
    mut shake: ResMut<Shake>,
    mut sounds: MessageWriter<Sound>,
    mut whispers: MessageWriter<Whisper>,
) {
    let (target, hero) = *hero;
    let (mut gramps, mut hungry, mut body, transform, boss, foe) = boss.into_inner();
    if boss.fight == Fight::Waiting {
        *gramps = Gramps::default();
        *hungry = sleeping_gramps();
        return;
    }
    if hero.is_fainted() {
        return;
    }
    let feet = transform.translation.truncate();
    let to_hero = target.translation.truncate() - feet;
    let cue = gramps.decide(&mut hungry, foe.hunger(), &body, time.delta_secs());
    if matches!(
        hungry.mood,
        Mood::Chase | Mood::Windup { .. } | Mood::Crouch { .. }
    ) {
        hungry.facing = to_hero.x.signum();
    }
    match cue {
        Some(Cue::WakeUp) => {
            whispers.write(Whisper {
                words: phrase("NO CUTTING IN LINE!", "PROSZĘ SIĘ NIE WPYCHAĆ!"),
                at: feet + vec2(-60.0, 290.0),
                seconds: 2.4,
            });
        }
        Some(Cue::Charge) => {
            sounds.write(Sound::Dash);
        }
        Some(Cue::Jump) => {
            let airtime = 2.0 * LEAP_SPEED / GRAVITY;
            let across = to_hero.x.clamp(-LEAP_REACH, LEAP_REACH) / airtime;
            body.velocity = vec2(across, LEAP_SPEED);
            sounds.write(Sound::Jump);
        }
        Some(Cue::Land) => {
            shake.jolt(0.8);
            sounds.write(Sound::Slam);
            spawn_waves(&mut commands, &gallery, feet);
        }
        None => {}
    }
}

fn stomp(
    time: Res<Time>,
    solids: Res<Solids>,
    boss: Single<(&mut Hungry, &mut Body, &mut Transform), With<Gramps>>,
) {
    let (mut hungry, mut body, mut transform) = boss.into_inner();
    let seconds = time.delta_secs();
    if let Some(speed) = hungry.speed() {
        body.velocity.x = hungry.facing * speed;
    }
    body.velocity.y -= GRAVITY * seconds;
    hungry.stride_along(body.velocity.x, seconds);
    let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
    transform.translation = feet.extend(transform.translation.z);
}

pub fn spawn_waves(commands: &mut Commands, gallery: &Gallery, feet: Vec2) {
    for direction in [-1.0, 1.0] {
        commands.spawn((
            Shockwave {
                direction,
                left: WAVE_SECONDS,
            },
            ArenaProp,
            Hazard { size: WAVE_SIZE },
            gallery.items.shockwave.sprite(),
            Transform::from_translation((feet + vec2(direction * 60.0, 30.0)).extend(6.0))
                .with_scale(vec3(direction, 1.0, 1.0)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn roll_waves(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Shockwave, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut wave, mut transform, mut sprite) in &mut waves {
        wave.left -= time.delta_secs();
        if wave.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.x += wave.direction * WAVE_SPEED * time.delta_secs();
        transform.scale.y = 1.0 + (wave.left * 24.0).sin() * 0.12;
        sprite.color.set_alpha((wave.left * 5.0).min(1.0));
    }
}

fn call_grandkids(
    mut commands: Commands,
    gallery: Res<Gallery>,
    boss: Single<(&mut Gramps, &Boss, &Foe)>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut gramps, boss, foe) = boss.into_inner();
    if boss.fight != Fight::On || !gramps.wants_grandkids(foe.hunger()) {
        return;
    }
    gramps.calls += 1;
    sounds.write(Sound::Groan);
    for offset in [90.0 - ARENA_LEFT, ARENA_RIGHT - 90.0] {
        let at = boss.home + vec2(offset, 4.0);
        let kid = hungry::spawn(&mut commands, &gallery, Villager::Kid, at);
        commands.entity(kid).insert(ArenaProp);
        bursts.write(Burst::Steam(at + Vec2::Y * 40.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn grounded_body() -> Body {
        Body {
            is_grounded: true,
            ..Body::new(90.0, 230.0)
        }
    }

    #[test]
    fn every_attack_is_telegraphed_and_leaves_an_opening() {
        let mut gramps = Gramps::default();
        let mut hungry = sleeping_gramps();
        let mut previous = hungry.mood;
        for _ in 0..1200 {
            gramps.decide(&mut hungry, 1.0, &grounded_body(), FRAME);
            match hungry.mood {
                Mood::Lunge { .. } => {
                    assert!(matches!(previous, Mood::Windup { .. } | Mood::Lunge { .. }));
                }
                Mood::Leap => assert!(matches!(previous, Mood::Crouch { .. })),
                Mood::Chase if previous != Mood::Chase => assert!(matches!(
                    previous,
                    Mood::Asleep | Mood::Dizzy { .. } | Mood::Recover { .. }
                )),
                _ => {}
            }
            previous = hungry.mood;
        }
        assert!(gramps.turn >= 3);
    }
}
