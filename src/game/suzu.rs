use bevy::prelude::*;

use super::arena::{ARENA_LEFT, ARENA_RIGHT, ArenaProp, Boss, Fight, Temper};
use super::body::{Body, Solids};
use super::cast::Speaker;
use super::combat::{Bump, slash_area};
use super::effects::{Burst, Mote};
use super::foe::{Foe, Grit};
use super::gallery::Gallery;
use super::hero::{Action, Hero, SLASH_SECONDS};
use super::i18n::{Phrase, phrase};
use super::puppet::{Puppet, spawn_puppet};
use super::rig::Rig;
use super::sound::Sound;
use super::{Screen, Step, parcel};

const HEALTH: u8 = 24;
const GRAVITY: f32 = 2000.0;
const WALK_SPEED: f32 = 190.0;
const COMFORT: std::ops::Range<f32> = 210.0..330.0;
const DASH_SPEED: f32 = 1020.0;
const LEAP_SPEED: f32 = 1000.0;
const PATIENCE_SECONDS: f32 = 0.8;
const AIM_SECONDS: f32 = 0.55;
const DASH_SECONDS: f32 = 0.55;
const HIDE_SECONDS: f32 = 0.75;
const RAISE_SECONDS: f32 = 0.42;
const TIRED_SECONDS: f32 = 1.35;
const ANGRY_TEMPO: f32 = 0.72;
const PARCEL_SPEED: f32 = 430.0;
const THROWS: usize = 3;
const HIDING_HEIGHT: f32 = 1600.0;
const BEHIND: f32 = 95.0;
const OUTBURSTS: &[(f32, Phrase)] = &[
    (
        0.66,
        phrase(
            "Stop following me!\nYou were supposed to stay safe!",
            "Przestań mnie gonić!\nW domu nic ci nie groziło!",
        ),
    ),
    (
        0.33,
        phrase(
            "I do not want to fight you!\nI never wanted any of this!",
            "Nie chcę z tobą walczyć!\nWcale tego nie chciałam!",
        ),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Ploy {
    Circle { left: f32 },
    Aim { left: f32 },
    Dash { left: f32 },
    Toss { thrown: usize },
    Hide { left: f32 },
    Raise { left: f32 },
    Strike { left: f32 },
    Tired { left: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    Leap,
    Throw,
    Dash,
    Vanish,
    Appear,
    Strike,
}

#[derive(Component, Debug)]
pub struct Suzu {
    ploy: Ploy,
    turn: usize,
    facing: f32,
}

impl Default for Suzu {
    fn default() -> Self {
        Self {
            ploy: Ploy::Circle {
                left: PATIENCE_SECONDS,
            },
            turn: 0,
            facing: -1.0,
        }
    }
}

impl Suzu {
    fn scheme(&mut self, hunger: f32, body: &Body, seconds: f32) -> Option<Cue> {
        let tempo = if hunger <= 0.5 { ANGRY_TEMPO } else { 1.0 };
        let tired = Ploy::Tired {
            left: TIRED_SECONDS * tempo,
        };
        let (ploy, cue) = match self.ploy {
            Ploy::Circle { left } if left <= 0.0 => self.next_attack(tempo),
            Ploy::Aim { left } if left <= 0.0 => {
                (Ploy::Dash { left: DASH_SECONDS }, Some(Cue::Dash))
            }
            Ploy::Dash { left } if left <= 0.0 || body.is_against_wall => (tired, None),
            Ploy::Toss { thrown } if body.is_grounded && thrown > 0 => (tired, None),
            Ploy::Toss { thrown }
                if thrown < THROWS && body.velocity.y < 420.0 - 380.0 * thrown as f32 =>
            {
                (Ploy::Toss { thrown: thrown + 1 }, Some(Cue::Throw))
            }
            Ploy::Hide { left } if left <= 0.0 => (
                Ploy::Raise {
                    left: RAISE_SECONDS,
                },
                Some(Cue::Appear),
            ),
            Ploy::Raise { left } if left <= 0.0 => (
                Ploy::Strike {
                    left: SLASH_SECONDS,
                },
                Some(Cue::Strike),
            ),
            Ploy::Strike { left } if left <= 0.0 => (tired, None),
            Ploy::Tired { left } if left <= 0.0 => (
                Ploy::Circle {
                    left: PATIENCE_SECONDS * tempo,
                },
                None,
            ),
            ploy => (ploy.after(seconds), None),
        };
        self.ploy = ploy;
        cue
    }

    fn next_attack(&mut self, tempo: f32) -> (Ploy, Option<Cue>) {
        self.turn += 1;
        match self.turn % 3 {
            1 => (
                Ploy::Aim {
                    left: AIM_SECONDS * tempo,
                },
                None,
            ),
            2 => (Ploy::Toss { thrown: 0 }, Some(Cue::Leap)),
            _ => (Ploy::Hide { left: HIDE_SECONDS }, Some(Cue::Vanish)),
        }
    }

    fn is_hidden(&self) -> bool {
        matches!(self.ploy, Ploy::Hide { .. })
    }

    fn walk(&self, distance: f32) -> f32 {
        match self.ploy {
            Ploy::Circle { .. } if distance > COMFORT.end => self.facing * WALK_SPEED,
            Ploy::Circle { .. } if distance < COMFORT.start => -self.facing * WALK_SPEED,
            Ploy::Dash { .. } => self.facing * DASH_SPEED,
            _ => 0.0,
        }
    }

    fn pose(&self) -> Action {
        match self.ploy {
            Ploy::Circle { .. } | Ploy::Hide { .. } => Action::Free,
            Ploy::Aim { .. } | Ploy::Dash { .. } => Action::Sliding { elapsed: 0.0 },
            Ploy::Toss { .. } => Action::Throwing { elapsed: 0.0 },
            Ploy::Raise { .. } => Action::Slashing {
                elapsed: 0.0,
                swing: 0,
            },
            Ploy::Strike { left } => Action::Slashing {
                elapsed: SLASH_SECONDS - left,
                swing: 0,
            },
            Ploy::Tired { .. } => Action::Hurt { elapsed: 0.0 },
        }
    }
}

impl Ploy {
    fn after(self, seconds: f32) -> Self {
        match self {
            Self::Circle { left } => Self::Circle {
                left: left - seconds,
            },
            Self::Aim { left } => Self::Aim {
                left: left - seconds,
            },
            Self::Dash { left } => Self::Dash {
                left: left - seconds,
            },
            Self::Toss { .. } => self,
            Self::Hide { left } => Self::Hide {
                left: left - seconds,
            },
            Self::Raise { left } => Self::Raise {
                left: left - seconds,
            },
            Self::Strike { left } => Self::Strike {
                left: left - seconds,
            },
            Self::Tired { left } => Self::Tired {
                left: left - seconds,
            },
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, scheme.in_set(Step::Think))
        .add_systems(Update, (prowl, pose).chain().in_set(Step::Move))
        .add_systems(
            Update,
            strike.before(super::combat::serve_foes).in_set(Step::Fight),
        );
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    commands
        .spawn((
            Suzu::default(),
            Boss::new(
                at,
                phrase(
                    "Suzu, fastest courier of the Express",
                    "Suzu, najszybsza kurierka Ekspresu",
                ),
            ),
            Temper::new(Speaker::Suzu, OUTBURSTS),
            Foe::new(HEALTH, Grit::Steadfast),
            Body::new(40.0, 84.0),
            Transform::from_translation(at.extend(8.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| {
            spawn_puppet(parent, &gallery.suzu, &gallery.suzu.sword);
        });
}

fn scheme(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    hero: Single<(&Transform, &Hero)>,
    boss: Single<(&mut Suzu, &Boss, &mut Foe, &mut Body, &mut Transform), Without<Hero>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (target, hero) = *hero;
    let (mut suzu, boss, mut foe, mut body, mut transform) = boss.into_inner();
    foe.is_harmful = false;
    if boss.fight != Fight::On {
        *suzu = Suzu::default();
        return;
    }
    if hero.is_fainted() {
        return;
    }
    let feet = transform.translation.truncate();
    let to_hero = target.translation.truncate() - feet;
    let cue = suzu.scheme(foe.hunger(), &body, time.delta_secs());
    foe.is_harmful = matches!(suzu.ploy, Ploy::Dash { .. });
    if !matches!(suzu.ploy, Ploy::Dash { .. } | Ploy::Strike { .. }) {
        suzu.facing = to_hero.x.signum();
    }
    match cue {
        Some(Cue::Leap) => {
            body.velocity.y = LEAP_SPEED;
            body.is_grounded = false;
            sounds.write(Sound::Jump);
        }
        Some(Cue::Throw) => {
            let from = feet + vec2(suzu.facing * 30.0, 45.0);
            let chest = target.translation.truncate() + Vec2::Y * 40.0;
            let velocity = (chest - from).normalize_or(Vec2::NEG_Y) * PARCEL_SPEED;
            let parcel = parcel::throw(&mut commands, &gallery.town.parcel, from, velocity, 0.0);
            commands.entity(parcel).insert(ArenaProp);
            sounds.write(Sound::Throw);
        }
        Some(Cue::Dash) => {
            bursts.write(Burst::Dust(feet));
            sounds.write(Sound::Dash);
        }
        Some(Cue::Vanish) => {
            bursts.write(Burst::Steam(feet + Vec2::Y * 40.0));
            sounds.write(Sound::Dash);
            transform.translation.y = boss.home.y + HIDING_HEIGHT;
        }
        Some(Cue::Appear) => {
            let spot = spot_behind(target.translation.x, hero.facing, boss.home);
            transform.translation = spot.extend(transform.translation.z);
            suzu.facing = (target.translation.x - spot.x).signum();
            bursts.write(Burst::Steam(spot + Vec2::Y * 40.0));
            sounds.write(Sound::Alert);
        }
        Some(Cue::Strike) => {
            sounds.write(Sound::Slash);
            spawn_crescent(&mut commands, &gallery, feet, suzu.facing);
        }
        None => {}
    }
}

fn spot_behind(hero_x: f32, hero_facing: f32, home: Vec2) -> Vec2 {
    let inside = home.x - ARENA_LEFT + 40.0..=home.x + ARENA_RIGHT - 40.0;
    let behind = hero_x - hero_facing * BEHIND;
    let ahead = hero_x + hero_facing * BEHIND;
    let x = if inside.contains(&behind) {
        behind
    } else {
        ahead
    };
    vec2(x, home.y)
}

fn spawn_crescent(commands: &mut Commands, gallery: &Gallery, feet: Vec2, facing: f32) {
    commands.spawn((
        Mote {
            velocity: vec2(facing * 60.0, 0.0),
            gravity: 0.0,
            spin: 0.0,
            growth: 0.0,
            age: 0.0,
            lifetime: 0.18,
        },
        gallery.items.slash.sprite(),
        Transform::from_translation((feet + vec2(facing * 34.0, 40.0)).extend(12.0))
            .with_scale(vec3(facing, 1.0, 1.0)),
        DespawnOnExit(Screen::Playing),
    ));
}

fn prowl(
    time: Res<Time>,
    solids: Res<Solids>,
    hero: Single<&Transform, With<Hero>>,
    boss: Single<(&Suzu, &Boss, &mut Body, &mut Transform), Without<Hero>>,
) {
    let (suzu, boss, mut body, mut transform) = boss.into_inner();
    if suzu.is_hidden() {
        body.velocity = Vec2::ZERO;
        return;
    }
    let seconds = time.delta_secs();
    let distance = (hero.translation.x - transform.translation.x).abs();
    body.velocity.x = if boss.fight == Fight::On {
        suzu.walk(distance)
    } else {
        0.0
    };
    body.velocity.y -= GRAVITY * seconds;
    let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
    transform.translation = feet.extend(transform.translation.z);
}

fn pose(
    boss: Single<(&Suzu, &Boss, &Body, &Children)>,
    mut puppets: Query<(&mut Puppet, &mut Rig)>,
) {
    let (suzu, boss, body, children) = *boss;
    for child in children {
        if let Ok((mut puppet, mut rig)) = puppets.get_mut(*child) {
            puppet.action = match boss.fight {
                Fight::Waiting => Action::Free,
                Fight::On => suzu.pose(),
                Fight::Won => Action::Hurt { elapsed: 0.0 },
            };
            puppet.velocity = body.velocity;
            puppet.is_grounded = body.is_grounded;
            rig.facing = suzu.facing;
        }
    }
}

fn strike(
    boss: Single<(&Suzu, &Transform)>,
    player: Single<(&Hero, &Body, &Transform)>,
    mut bumps: MessageWriter<Bump>,
) {
    let (suzu, place) = *boss;
    let (hero, body, transform) = *player;
    if !matches!(suzu.ploy, Ploy::Strike { .. }) || !hero.is_vulnerable() {
        return;
    }
    let from = place.translation.truncate();
    let target = body.area(transform.translation.truncate());
    if !slash_area(from, suzu.facing).intersect(target).is_empty() {
        bumps.write(Bump { from });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn every_attack_is_telegraphed() {
        let mut suzu = Suzu::default();
        let body = Body {
            is_grounded: true,
            ..Body::new(40.0, 84.0)
        };
        let mut previous = suzu.ploy;
        for _ in 0..3000 {
            suzu.scheme(1.0, &body, FRAME);
            match suzu.ploy {
                Ploy::Dash { .. } => {
                    assert!(matches!(previous, Ploy::Aim { .. } | Ploy::Dash { .. }));
                }
                Ploy::Strike { .. } => {
                    assert!(matches!(previous, Ploy::Raise { .. } | Ploy::Strike { .. }));
                }
                _ => {}
            }
            previous = suzu.ploy;
        }
        assert!(suzu.turn >= 3);
    }

    #[test]
    fn suzu_never_appears_inside_a_wall() {
        let home = vec2(1000.0, 0.0);
        let left_edge = home.x - ARENA_LEFT + 20.0;
        assert!(spot_behind(left_edge, 1.0, home).x > left_edge);
        let right_edge = home.x + ARENA_RIGHT - 20.0;
        assert!(spot_behind(right_edge, -1.0, home).x < right_edge);
    }
}
