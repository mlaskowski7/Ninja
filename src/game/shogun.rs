use bevy::prelude::*;

use super::arena::{ARENA_LEFT, ArenaProp, Boss, Fight, Temper};
use super::body::Body;
use super::cast::Speaker;
use super::effects::{Burst, Shake};
use super::foe::{Foe, Grit};
use super::gallery::Gallery;
use super::gramps::spawn_waves;
use super::hero::Hero;
use super::i18n::{Phrase, phrase};
use super::parcel;
use super::pickups::Hazard;
use super::sound::Sound;
use super::{Screen, Step};

const HEALTH: u8 = 26;
const IDLE_SECONDS: f32 = 0.7;
const HOVER_SECONDS: f32 = 0.95;
const STUCK_SECONDS: f32 = 0.6;
const WIND_UP_SECONDS: f32 = 0.85;
const LOB_EVERY_SECONDS: f32 = 0.42;
const LOBS: u8 = 4;
const LOB_AIRTIME: f32 = 1.15;
const OVERHEAT_SECONDS: f32 = 3.4;
const ANGRY_TEMPO: f32 = 0.75;
const FALL_SPEED: f32 = 1700.0;
const SWEEP_SPEED: f32 = 640.0;
const FIST_FLOOR: f32 = 80.0;
const FIST_CEILING: f32 = 350.0;
const FIST_SIZE: Vec2 = vec2(110.0, 130.0);
const FIST_REST: Vec2 = vec2(205.0, 200.0);
const SWEEP_END: f32 = 190.0;
const FLASH_COLOR: Color = Color::srgb(4.0, 4.0, 4.0);
const OUTBURSTS: &[(f32, Phrase)] = &[
    (
        0.7,
        phrase(
            "Four hundred years of soup and I taste NOTHING!\nBring me more salt!",
            "Czterysta lat, a ja NIC nie czuję!\nWięcej soli!",
        ),
    ),
    (
        0.35,
        phrase(
            "Why do they always smile when they eat?\nWhat is it they KNOW?",
            "Czemu się uśmiechają, gdy jedzą?\nCo oni wiedzą, czego JA nie wiem?",
        ),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Ploy {
    Idle { left: f32 },
    Hover { left: f32 },
    Slam,
    Stuck { left: f32 },
    WindUp { left: f32 },
    Sweep,
    Lob { thrown: u8, left: f32 },
    Overheat { left: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    Lob,
    Crash,
    Overheat,
}

#[derive(Component, Debug)]
pub struct Shogun {
    ploy: Ploy,
    turn: usize,
}

#[derive(Component, Debug)]
struct Fist {
    index: usize,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Pot,
    Face,
    Helmet,
}

impl Default for Shogun {
    fn default() -> Self {
        Self {
            ploy: Ploy::Idle { left: IDLE_SECONDS },
            turn: 0,
        }
    }
}

impl Shogun {
    fn scheme(&mut self, hunger: f32, fist: Vec2, home: Vec2, seconds: f32) -> Option<Cue> {
        let tempo = if hunger <= 0.5 { ANGRY_TEMPO } else { 1.0 };
        let idle = Ploy::Idle {
            left: IDLE_SECONDS * tempo,
        };
        let (ploy, cue) = match self.ploy {
            Ploy::Idle { left } if left <= 0.0 => self.next_attack(tempo),
            Ploy::Hover { left } if left <= 0.0 => (Ploy::Slam, None),
            Ploy::Slam if fist.y <= home.y + FIST_FLOOR => (
                Ploy::Stuck {
                    left: STUCK_SECONDS * tempo,
                },
                Some(Cue::Crash),
            ),
            Ploy::Stuck { left } if left <= 0.0 => (idle, None),
            Ploy::WindUp { left } if left <= 0.0 => (Ploy::Sweep, None),
            Ploy::Sweep if fist.x >= home.x - SWEEP_END => (idle, None),
            Ploy::Lob { thrown: LOBS, left } if left <= 0.0 => (idle, None),
            Ploy::Lob { thrown, left } if left <= 0.0 => (
                Ploy::Lob {
                    thrown: thrown + 1,
                    left: LOB_EVERY_SECONDS,
                },
                Some(Cue::Lob),
            ),
            Ploy::Overheat { left } if left <= 0.0 => (idle, None),
            ploy => (ploy.after(seconds), None),
        };
        self.ploy = ploy;
        cue
    }

    fn next_attack(&mut self, tempo: f32) -> (Ploy, Option<Cue>) {
        self.turn += 1;
        let hover = Ploy::Hover {
            left: HOVER_SECONDS * tempo,
        };
        match self.turn % 5 {
            1 | 3 => (hover, None),
            2 => (
                Ploy::Lob {
                    thrown: 0,
                    left: 0.4,
                },
                None,
            ),
            4 => (
                Ploy::WindUp {
                    left: WIND_UP_SECONDS * tempo,
                },
                None,
            ),
            _ => (
                Ploy::Overheat {
                    left: OVERHEAT_SECONDS,
                },
                Some(Cue::Overheat),
            ),
        }
    }

    fn is_overheated(&self) -> bool {
        matches!(self.ploy, Ploy::Overheat { .. })
    }

    fn active_fist(&self) -> usize {
        self.turn / 2 % 2
    }
}

impl Ploy {
    fn after(self, seconds: f32) -> Self {
        match self {
            Self::Slam | Self::Sweep => self,
            Self::Idle { left } => Self::Idle {
                left: left - seconds,
            },
            Self::Hover { left } => Self::Hover {
                left: left - seconds,
            },
            Self::Stuck { left } => Self::Stuck {
                left: left - seconds,
            },
            Self::WindUp { left } => Self::WindUp {
                left: left - seconds,
            },
            Self::Lob { thrown, left } => Self::Lob {
                thrown,
                left: left - seconds,
            },
            Self::Overheat { left } => Self::Overheat {
                left: left - seconds,
            },
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, scheme.in_set(Step::Think))
        .add_systems(Update, swing_fists.in_set(Step::Move))
        .add_systems(Update, make_faces.in_set(Step::Show));
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    let art = &gallery.keep;
    commands
        .spawn((
            Shogun::default(),
            Boss::new(
                at,
                phrase(
                    "Shogun Kurogane, who eats alone",
                    "Szogun Kurogane, który jada sam",
                ),
            ),
            Temper::new(Speaker::Shogun, OUTBURSTS),
            Foe::new(HEALTH, Grit::Steadfast),
            Body::new(250.0, 300.0),
            Transform::from_translation(at.extend(5.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| {
            for (part, picture, y, depth) in [
                (Part::Pot, &art.shogun_body, 159.0, 0.0),
                (Part::Face, &art.shogun_angry, 181.0, 0.1),
                (Part::Helmet, &art.shogun_helmet, 349.0, 0.2),
            ] {
                parent.spawn((part, picture.sprite(), Transform::from_xyz(0.0, y, depth)));
            }
        });
    for index in 0..2 {
        commands.spawn((
            Fist { index },
            Hazard { size: Vec2::ZERO },
            art.gauntlet.sprite(),
            Transform::from_translation(resting_place(at, index).extend(9.0)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn resting_place(home: Vec2, index: usize) -> Vec2 {
    let side = if index == 0 { -1.0 } else { 1.0 };
    home + FIST_REST * vec2(side, 1.0)
}

fn scheme(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    hero: Single<(&Transform, &Hero)>,
    boss: Single<(&mut Shogun, &Boss, &mut Foe)>,
    fists: Query<(&Fist, &Transform)>,
    mut shake: ResMut<Shake>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (target, hero) = *hero;
    let (mut shogun, boss, mut foe) = boss.into_inner();
    if boss.fight != Fight::On {
        *shogun = Shogun::default();
        foe.is_guarded = boss.fight == Fight::Waiting;
        return;
    }
    if hero.is_fainted() {
        return;
    }
    let fist = fists
        .iter()
        .find(|(fist, _)| fist.index == shogun.active_fist())
        .map_or(boss.home, |(_, place)| place.translation.truncate());
    let cue = shogun.scheme(foe.hunger(), fist, boss.home, time.delta_secs());
    foe.is_guarded = !shogun.is_overheated();
    let lid = boss.home + Vec2::Y * 330.0;
    match cue {
        Some(Cue::Lob) => {
            let chest = target.translation.truncate() + Vec2::Y * 40.0;
            let velocity = parcel::lob(lid, chest, LOB_AIRTIME);
            let parcel = parcel::throw(
                &mut commands,
                &gallery.keep.hot_rice,
                lid,
                velocity,
                parcel::LOB_WEIGHT,
            );
            commands.entity(parcel).insert(ArenaProp);
            bursts.write(Burst::Steam(lid));
            sounds.write(Sound::Firework);
        }
        Some(Cue::Crash) => {
            shake.jolt(0.8);
            sounds.write(Sound::Slam);
            spawn_waves(&mut commands, &gallery, vec2(fist.x, boss.home.y));
        }
        Some(Cue::Overheat) => {
            for x in [-90.0, 0.0, 90.0] {
                bursts.write(Burst::Steam(lid + vec2(x, 0.0)));
            }
            sounds.write(Sound::Unlock);
        }
        None => {}
    }
}

fn swing_fists(
    time: Res<Time>,
    hero: Single<&Transform, With<Hero>>,
    boss: Single<(&Shogun, &Boss)>,
    mut fists: Query<(&Fist, &mut Hazard, &mut Transform), Without<Hero>>,
) {
    let (shogun, boss) = *boss;
    let (home, seconds) = (boss.home, time.delta_secs());
    let left_edge = home.x - ARENA_LEFT + 80.0;
    for (fist, mut hazard, mut transform) in &mut fists {
        let is_active = boss.fight == Fight::On && fist.index == shogun.active_fist();
        let ploy = if is_active {
            shogun.ploy
        } else {
            Ploy::Idle { left: 0.0 }
        };
        hazard.size = match ploy {
            Ploy::Slam | Ploy::Sweep => FIST_SIZE,
            _ => Vec2::ZERO,
        };
        let spot = &mut transform.translation;
        match ploy {
            Ploy::Slam => spot.y = (spot.y - FALL_SPEED * seconds).max(home.y + FIST_FLOOR),
            Ploy::Sweep => spot.x += SWEEP_SPEED * seconds,
            Ploy::Stuck { .. } => {}
            Ploy::Hover { left } => {
                if left > 0.25 {
                    let x = hero.translation.x.clamp(left_edge, home.x - 60.0);
                    spot.x.smooth_nudge(&x, 9.0, seconds);
                }
                spot.y.smooth_nudge(&(home.y + FIST_CEILING), 9.0, seconds);
            }
            Ploy::WindUp { .. } => {
                let shiver = (time.elapsed_secs() * 60.0).sin() * 4.0;
                spot.x.smooth_nudge(&(left_edge + shiver), 9.0, seconds);
                spot.y.smooth_nudge(&(home.y + FIST_FLOOR), 6.0, seconds);
            }
            Ploy::Idle { .. } | Ploy::Lob { .. } | Ploy::Overheat { .. } => {
                let sag = if shogun.is_overheated() { -110.0 } else { 0.0 };
                let bob = (time.elapsed_secs() * 2.6 + fist.index as f32 * 2.0).sin() * 10.0;
                let rest = resting_place(home, fist.index) + Vec2::Y * (bob + sag);
                spot.x.smooth_nudge(&rest.x, 6.0, seconds);
                spot.y.smooth_nudge(&rest.y, 6.0, seconds);
            }
        }
    }
}

fn make_faces(
    time: Res<Time>,
    gallery: Res<Gallery>,
    boss: Single<(&Shogun, &Boss, &Foe, &Children)>,
    mut parts: Query<(&Part, &mut Sprite, &mut Transform)>,
) {
    let (shogun, boss, foe, children) = *boss;
    let now = time.elapsed_secs();
    let is_spitting = matches!(shogun.ploy, Ploy::Lob { .. });
    let face = match boss.fight {
        Fight::Won => &gallery.keep.shogun_happy,
        _ if shogun.is_overheated() => &gallery.keep.shogun_tired,
        _ => &gallery.keep.shogun_angry,
    };
    for child in children {
        let Ok((part, mut sprite, mut transform)) = parts.get_mut(*child) else {
            continue;
        };
        sprite.color = if foe.is_flashing() {
            FLASH_COLOR
        } else {
            Color::WHITE
        };
        match part {
            Part::Face if sprite.image != *face.image() => sprite.image = face.image().clone(),
            Part::Helmet => {
                let lift = if is_spitting || shogun.is_overheated() {
                    30.0 + (now * 40.0).sin() * 4.0
                } else {
                    (now * 2.6).sin() * 3.0
                };
                transform
                    .translation
                    .y
                    .smooth_nudge(&(349.0 + lift), 12.0, time.delta_secs());
            }
            Part::Pot | Part::Face => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn shogun_overheats_after_every_four_attacks() {
        let mut shogun = Shogun::default();
        let landed = vec2(0.0, FIST_FLOOR);
        let mut overheated_on = Vec::new();
        for _ in 0..6000 {
            if shogun.scheme(1.0, landed, Vec2::ZERO, FRAME) == Some(Cue::Overheat) {
                overheated_on.push(shogun.turn);
            }
        }
        assert!(overheated_on.len() >= 2);
        assert!(overheated_on.iter().all(|turn| turn % 5 == 0));
    }

    #[test]
    fn fist_hovers_before_it_falls() {
        let mut shogun = Shogun::default();
        let mut previous = shogun.ploy;
        for _ in 0..3000 {
            shogun.scheme(1.0, vec2(0.0, FIST_FLOOR), Vec2::ZERO, FRAME);
            if shogun.ploy == Ploy::Slam {
                assert!(matches!(previous, Ploy::Hover { .. } | Ploy::Slam));
            }
            previous = shogun.ploy;
        }
    }
}
