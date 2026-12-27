use bevy::prelude::*;

use super::body::{Body, Solids};
use super::effects::Burst;
use super::foe::{Foe, Grit};
use super::gallery::Gallery;
use super::hero::{Action, Hero};
use super::puppet::{Puppet, spawn_puppet};
use super::rig::Rig;
use super::sound::Sound;
use super::whispers::Whisper;
use super::{Screen, Step, parcel};

const SIGHT: Vec2 = vec2(620.0, 260.0);
const HEALTH: u8 = 2;
const REST_SECONDS: f32 = 1.3;
const AIM_SECONDS: f32 = 0.55;
const FOLLOW_THROUGH_SECONDS: f32 = 0.25;
const STAGGER_SECONDS: f32 = 0.35;
const GOODBYE_SECONDS: f32 = 1.0;
const GRAVITY: f32 = 2200.0;
const FRICTION: f32 = 7.0;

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
pub struct Courier {
    duty: Duty,
    facing: f32,
}

impl Default for Courier {
    fn default() -> Self {
        Self {
            duty: Duty::Rest { left: 0.3 },
            facing: -1.0,
        }
    }
}

impl Courier {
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
        match self.duty {
            Duty::Rest { .. } => Action::Free,
            Duty::Aim { .. } => Action::Slashing {
                elapsed: 0.0,
                swing: 0,
            },
            Duty::FollowThrough { .. } => Action::Throwing { elapsed: 0.0 },
            Duty::Stagger { .. } | Duty::Quit { .. } => Action::Hurt { elapsed: 0.0 },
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

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    commands
        .spawn((
            Courier::default(),
            Foe::new(HEALTH, Grit::Flinches),
            Body::new(36.0, 82.0),
            Transform::from_translation(at.extend(7.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| {
            spawn_puppet(parent, &gallery.courier, &gallery.town.parcel);
        });
}

fn work(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    hero: Single<&Transform, With<Hero>>,
    mut couriers: Query<(Entity, &mut Courier, &Transform), Without<Hero>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let target = hero.translation.truncate() + Vec2::Y * 40.0;
    for (entity, mut courier, transform) in &mut couriers {
        let feet = transform.translation.truncate();
        let to_hero = hero.translation.truncate() - feet;
        match courier.work(to_hero, time.delta_secs()) {
            Some(Cue::Throw) => {
                let from = feet + vec2(courier.facing * 30.0, 48.0);
                parcel::throw(&mut commands, &gallery, from, target);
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

fn tumble(
    time: Res<Time>,
    solids: Res<Solids>,
    mut couriers: Query<(&Courier, &mut Body, &mut Transform, &Children)>,
    mut puppets: Query<(&mut Puppet, &mut Rig)>,
) {
    let seconds = time.delta_secs().min(1.0 / 30.0);
    for (courier, mut body, mut transform, children) in &mut couriers {
        body.velocity.y -= GRAVITY * seconds;
        body.velocity.x -= body.velocity.x * (FRICTION * seconds).min(1.0);
        let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
        transform.translation = feet.extend(transform.translation.z);
        for child in children {
            if let Ok((mut puppet, mut rig)) = puppets.get_mut(*child) {
                puppet.action = courier.pose();
                puppet.is_grounded = body.is_grounded;
                rig.facing = courier.facing;
            }
        }
    }
}

fn react(
    mut couriers: Query<(&mut Courier, &mut Foe, &Transform)>,
    mut whispers: MessageWriter<Whisper>,
) {
    for (mut courier, mut foe, transform) in &mut couriers {
        if foe.is_fed() && !matches!(courier.duty, Duty::Quit { .. }) {
            courier.duty = Duty::Quit {
                left: GOODBYE_SECONDS,
            };
            whispers.write(Whisper {
                words: "Yum. I quit!",
                at: transform.translation.truncate() + Vec2::Y * 120.0,
                seconds: 1.3,
            });
        } else if foe.is_reeling && !foe.is_fed() {
            courier.duty = Duty::Stagger {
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
        let mut courier = Courier::default();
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
        let mut courier = Courier::default();
        for _ in 0..600 {
            assert_eq!(courier.work(vec2(-900.0, 0.0), FRAME), None);
        }
    }
}
