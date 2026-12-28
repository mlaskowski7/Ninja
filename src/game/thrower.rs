use bevy::prelude::*;

use super::body::{Body, Solids};
use super::effects::Burst;
use super::foe::{Foe, Grit};
use super::gallery::Gallery;
use super::hero::{Action, Hero};
use super::i18n::{Phrase, phrase};
use super::puppet::{Puppet, spawn_puppet};
use super::rig::Rig;
use super::sound::Sound;
use super::whispers::Whisper;
use super::{Screen, Step, kettle, parcel};

const SIGHT: Vec2 = vec2(620.0, 260.0);
const PARCEL_SPEED: f32 = 430.0;
const SPIT_AIRTIME: f32 = 0.95;
const REST_SECONDS: f32 = 1.3;
const AIM_SECONDS: f32 = 0.55;
const FOLLOW_THROUGH_SECONDS: f32 = 0.25;
const STAGGER_SECONDS: f32 = 0.35;
const GOODBYE_SECONDS: f32 = 1.0;
const GRAVITY: f32 = 2200.0;
const FRICTION: f32 = 7.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trade {
    Courier,
    Kettlebot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mien {
    Calm,
    Aiming,
    Thrown,
    Dazed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Duty {
    Rest { left: f32 },
    Aim { left: f32 },
    FollowThrough { left: f32 },
    Stagger { left: f32 },
    Quit { left: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    Throw,
    Vanish,
}

#[derive(Component, Debug)]
pub struct Thrower {
    trade: Trade,
    duty: Duty,
    pub facing: f32,
}

impl Thrower {
    fn new(trade: Trade) -> Self {
        Self {
            trade,
            duty: Duty::Rest { left: 0.3 },
            facing: -1.0,
        }
    }

    pub fn mien(&self) -> Mien {
        match self.duty {
            Duty::Rest { .. } => Mien::Calm,
            Duty::Aim { .. } => Mien::Aiming,
            Duty::FollowThrough { .. } => Mien::Thrown,
            Duty::Stagger { .. } | Duty::Quit { .. } => Mien::Dazed,
        }
    }

    fn work(&mut self, to_hero: Vec2, seconds: f32) -> Option<Cue> {
        let is_hero_in_sight = to_hero.x.abs() < SIGHT.x && to_hero.y.abs() < SIGHT.y;
        let (duty, cue) = match self.duty {
            Duty::Rest { left } if left <= 0.0 && is_hero_in_sight => {
                (Duty::Aim { left: AIM_SECONDS }, None)
            }
            Duty::Aim { left } if left <= 0.0 => (
                Duty::FollowThrough {
                    left: FOLLOW_THROUGH_SECONDS,
                },
                Some(Cue::Throw),
            ),
            Duty::FollowThrough { left } | Duty::Stagger { left } if left <= 0.0 => {
                (Duty::Rest { left: REST_SECONDS }, None)
            }
            Duty::Quit { left } if left <= 0.0 => (self.duty, Some(Cue::Vanish)),
            duty => (duty.after(seconds), None),
        };
        self.duty = duty;
        if matches!(duty, Duty::Rest { .. } | Duty::Aim { .. }) {
            self.facing = to_hero.x.signum();
        }
        cue
    }

    fn pose(&self) -> Action {
        match self.mien() {
            Mien::Calm => Action::Free,
            Mien::Aiming => Action::Slashing {
                elapsed: 0.0,
                swing: 0,
            },
            Mien::Thrown => Action::Throwing { elapsed: 0.0 },
            Mien::Dazed => Action::Hurt { elapsed: 0.0 },
        }
    }
}

impl Trade {
    fn health(self) -> u8 {
        match self {
            Self::Courier => 2,
            Self::Kettlebot => 3,
        }
    }

    fn goodbye(self) -> Phrase {
        match self {
            Self::Courier => phrase("Yum. I quit!", "Mniam! Rzucam tę robotę!"),
            Self::Kettlebot => phrase("Phew. Tea time!", "Uff! Czas na herbatę!"),
        }
    }
}

impl Duty {
    fn after(self, seconds: f32) -> Self {
        match self {
            Self::Rest { left } => Self::Rest {
                left: left - seconds,
            },
            Self::Aim { left } => Self::Aim {
                left: left - seconds,
            },
            Self::FollowThrough { left } => Self::FollowThrough {
                left: left - seconds,
            },
            Self::Stagger { left } => Self::Stagger {
                left: left - seconds,
            },
            Self::Quit { left } => Self::Quit {
                left: left - seconds,
            },
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, work.in_set(Step::Think))
        .add_systems(Update, tumble.in_set(Step::Move))
        .add_systems(
            Update,
            react.after(super::combat::serve_foes).in_set(Step::Fight),
        );
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, trade: Trade, at: Vec2) {
    commands
        .spawn((
            Thrower::new(trade),
            Foe::new(trade.health(), Grit::Flinches),
            Body::new(36.0, 82.0),
            Transform::from_translation(at.extend(7.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| match trade {
            Trade::Courier => {
                spawn_puppet(parent, &gallery.courier, &gallery.town.parcel);
            }
            Trade::Kettlebot => kettle::spawn_rig(parent, gallery),
        });
}

fn work(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    hero: Single<&Transform, With<Hero>>,
    mut throwers: Query<(Entity, &mut Thrower, &Transform), Without<Hero>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let target = hero.translation.truncate() + Vec2::Y * 40.0;
    for (entity, mut thrower, transform) in &mut throwers {
        let feet = transform.translation.truncate();
        let to_hero = hero.translation.truncate() - feet;
        match thrower.work(to_hero, time.delta_secs()) {
            Some(Cue::Throw) => {
                hurl(&mut commands, &gallery, &thrower, feet, target);
                sounds.write(Sound::Throw);
            }
            Some(Cue::Vanish) => {
                bursts.write(Burst::Steam(feet + Vec2::Y * 40.0));
                commands.entity(entity).despawn();
            }
            None => {}
        }
    }
}

fn hurl(commands: &mut Commands, gallery: &Gallery, thrower: &Thrower, feet: Vec2, target: Vec2) {
    match thrower.trade {
        Trade::Courier => {
            let from = feet + vec2(thrower.facing * 30.0, 48.0);
            let velocity = (target - from).normalize_or(Vec2::NEG_X) * PARCEL_SPEED;
            parcel::throw(commands, &gallery.town.parcel, from, velocity, 0.0);
        }
        Trade::Kettlebot => {
            let from = feet + vec2(thrower.facing * 56.0, 74.0);
            let velocity = parcel::lob(from, target, SPIT_AIRTIME);
            let weight = parcel::LOB_WEIGHT;
            parcel::throw(commands, &gallery.keep.hot_rice, from, velocity, weight);
        }
    }
}

fn tumble(
    time: Res<Time>,
    solids: Res<Solids>,
    mut throwers: Query<(&Thrower, &mut Body, &mut Transform, &Children)>,
    mut puppets: Query<(&mut Puppet, &mut Rig)>,
) {
    let seconds = time.delta_secs();
    for (thrower, mut body, mut transform, children) in &mut throwers {
        body.velocity.y -= GRAVITY * seconds;
        body.velocity.x -= body.velocity.x * (FRICTION * seconds).min(1.0);
        let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
        transform.translation = feet.extend(transform.translation.z);
        for child in children {
            if let Ok((mut puppet, mut rig)) = puppets.get_mut(*child) {
                puppet.action = thrower.pose();
                puppet.is_grounded = body.is_grounded;
                rig.facing = thrower.facing;
            }
        }
    }
}

fn react(
    mut throwers: Query<(&mut Thrower, &mut Foe, &Transform)>,
    mut whispers: MessageWriter<Whisper>,
) {
    for (mut thrower, mut foe, transform) in &mut throwers {
        if foe.is_fed() && !matches!(thrower.duty, Duty::Quit { .. }) {
            thrower.duty = Duty::Quit {
                left: GOODBYE_SECONDS,
            };
            whispers.write(Whisper {
                words: thrower.trade.goodbye(),
                at: transform.translation.truncate() + Vec2::Y * 120.0,
                seconds: 1.3,
            });
        } else if foe.is_reeling && !foe.is_fed() {
            thrower.duty = Duty::Stagger {
                left: STAGGER_SECONDS,
            };
        }
        foe.is_reeling = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn courier_raises_the_parcel_before_throwing_it() {
        let mut courier = Thrower::new(Trade::Courier);
        let mut aimed_for = 0.0;
        for _ in 0..600 {
            if courier.work(vec2(-300.0, 0.0), FRAME) == Some(Cue::Throw) {
                assert!(aimed_for >= AIM_SECONDS);
                return;
            }
            if matches!(courier.duty, Duty::Aim { .. }) {
                aimed_for += FRAME;
            }
        }
        panic!("the courier never threw anything");
    }

    #[test]
    fn courier_ignores_a_hero_far_away() {
        let mut courier = Thrower::new(Trade::Courier);
        for _ in 0..600 {
            assert_eq!(courier.work(vec2(-900.0, 0.0), FRAME), None);
        }
    }
}
