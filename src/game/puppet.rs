use bevy::prelude::*;

use super::body::{Body, Solid, Solids};
use super::foe::Foe;
use super::gallery::{Gallery, NinjaPictures, Picture};
use super::hero::{Action, Hero, SLASH_SECONDS};
use super::rig::{Pose, Rig};
use super::sound::Sound;
use super::{Step, is_awake};

const STRIDE_RATE: f32 = 0.048;
const FULL_PACE: f32 = 345.0;
const FLASH_COLOR: Color = Color::srgb(4.0, 4.0, 4.0);
const BLINK_EVERY: f32 = 3.1;
const BLINK_SECONDS: f32 = 0.12;

#[derive(Component, Debug)]
#[require(Rig)]
pub struct Puppet {
    pub action: Action,
    pub velocity: Vec2,
    pub is_grounded: bool,
    stride: f32,
}

impl Default for Puppet {
    fn default() -> Self {
        Self {
            action: Action::Free,
            velocity: Vec2::ZERO,
            is_grounded: true,
            stride: 0.0,
        }
    }
}

#[derive(Component, Debug)]
pub struct HeroPuppet;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Head,
    Eyes,
    Body,
    FrontHand,
    BackHand,
    FrontFoot,
    BackFoot,
    Sword,
}

impl Part {
    pub(super) fn depth(self) -> f32 {
        match self {
            Self::BackHand => -0.4,
            Self::BackFoot => -0.3,
            Self::FrontFoot => -0.2,
            Self::Body => 0.0,
            Self::Head => 0.2,
            Self::Eyes => 0.3,
            Self::Sword => 0.4,
            Self::FrontHand => 0.5,
        }
    }
}

#[derive(Component)]
pub(super) struct Shadow;

fn landing_height(feet: Vec2, solids: &[Solid]) -> Option<f32> {
    solids
        .iter()
        .filter(|solid| (solid.area.min.x..solid.area.max.x).contains(&feet.x))
        .map(|solid| solid.area.max.y)
        .filter(|&y| y <= feet.y + 0.01)
        .max_by(f32::total_cmp)
}

fn cast_shadow(
    player: Single<&Transform, With<Hero>>,
    solids: Res<Solids>,
    shadow: Single<(&mut Transform, &mut Visibility), (With<Shadow>, Without<Hero>)>,
) {
    let feet = player.translation.truncate();
    let (mut place, mut visibility) = shadow.into_inner();
    let Some(y) = landing_height(feet, &solids.0) else {
        *visibility = Visibility::Hidden;
        return;
    };
    *visibility = Visibility::Inherited;
    place.translation = vec3(feet.x, y + 1.0, 1.0);
    place.scale = Vec3::splat((1.0 - (feet.y - y) / 650.0).clamp(0.45, 1.0));
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, cast_shadow.in_set(Step::Show));
    app.add_systems(
        Update,
        (
            (follow_hero, animate).chain(),
            (look_around, blink_when_hurt).run_if(is_awake),
            flash_when_fed,
        )
            .in_set(Step::Show),
    );
}

pub fn spawn_puppet(
    parent: &mut ChildSpawnerCommands,
    art: &NinjaPictures,
    held: &Picture,
) -> Entity {
    let parts = [
        (Part::BackHand, &art.hand),
        (Part::BackFoot, &art.foot),
        (Part::FrontFoot, &art.foot),
        (Part::Body, &art.body),
        (Part::Head, &art.head),
        (Part::Eyes, &art.eyes_open),
        (Part::Sword, held),
        (Part::FrontHand, &art.hand),
    ];
    parent
        .spawn(Puppet::default())
        .with_children(|rig| {
            for (part, picture) in parts {
                rig.spawn((
                    part,
                    picture.sprite(),
                    Transform::from_xyz(0.0, 40.0, part.depth()),
                ));
            }
        })
        .id()
}

struct Moment {
    action: Action,
    stride: f32,
    pace: f32,
    climb: f32,
    is_grounded: bool,
    now: f32,
}

fn follow_hero(
    player: Single<(&Hero, &Body)>,
    puppet: Single<(&mut Puppet, &mut Rig), With<HeroPuppet>>,
    time: Res<Time>,
    mut sounds: MessageWriter<Sound>,
) {
    let (hero, body) = *player;
    let (mut puppet, mut rig) = puppet.into_inner();
    rig.facing = hero.facing;
    puppet.action = hero.action;
    puppet.velocity = body.velocity;
    puppet.is_grounded = body.is_grounded;
    let next_stride = puppet.stride_after(time.delta_secs());
    if body.is_grounded && hero.action == Action::Free && has_stepped(puppet.stride, next_stride) {
        sounds.write(Sound::Step);
    }
}

fn animate(
    time: Res<Time>,
    mut puppets: Query<(&mut Puppet, &Children)>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    for (mut puppet, children) in &mut puppets {
        puppet.stride = puppet.stride_after(time.delta_secs());
        let moment = puppet.moment(time.elapsed_secs());
        for child in children {
            let Ok((part, mut transform)) = parts.get_mut(*child) else {
                continue;
            };
            if *part == Part::Sword {
                transform.translation.z = sword_depth(moment.action);
            }
            pose(*part, &moment).settle(&mut transform, time.delta_secs());
        }
    }
}

impl Puppet {
    fn stride_after(&self, seconds: f32) -> f32 {
        self.stride + self.velocity.x.abs() * STRIDE_RATE * seconds
    }

    fn moment(&self, now: f32) -> Moment {
        Moment {
            action: self.action,
            stride: self.stride,
            pace: (self.velocity.x.abs() / FULL_PACE).min(1.0),
            climb: self.velocity.y,
            is_grounded: self.is_grounded,
            now,
        }
    }
}

fn sword_depth(action: Action) -> f32 {
    match action {
        Action::Slashing { .. } => 0.4,
        _ => -0.6,
    }
}

fn has_stepped(before: f32, after: f32) -> bool {
    use std::f32::consts::PI;
    (before / PI).floor() != (after / PI).floor()
}

fn pose(part: Part, moment: &Moment) -> Pose {
    match moment.action {
        Action::Sliding { .. } => sliding(part),
        Action::Slashing { elapsed, swing } => {
            slashing(part, elapsed / SLASH_SECONDS, swing, moment)
        }
        Action::Throwing { .. } => throwing(part, moment),
        Action::Hurt { .. } => hurt(part),
        Action::Fainted { .. } => fainted(part),
        Action::Free if !moment.is_grounded => airborne(part, moment),
        Action::Free => running(part, moment),
    }
}

fn running(part: Part, moment: &Moment) -> Pose {
    let pace = moment.pace;
    let breath = (moment.now * 3.2).sin() * (1.0 - pace);
    let bounce = (moment.stride * 2.0).sin().abs() * 5.0 * pace;
    let foot = |phase: f32, rest: f32| {
        let (sin, cos) = (moment.stride + phase).sin_cos();
        Pose::at(
            rest * (1.0 - pace) + cos * 21.0 * pace,
            8.0 + sin.max(0.0) * 17.0 * pace,
        )
        .turned(sin.max(0.0) * -28.0 * pace)
    };
    let swing = moment.stride.cos() * 15.0 * pace;
    match part {
        Part::Head => Pose::at(3.0 + pace * 5.0, 63.0 + bounce + breath * 1.6).turned(-4.0 * pace),
        Part::Eyes => Pose::at(19.0 + pace * 5.0, 61.0 + bounce + breath * 1.6).turned(-4.0 * pace),
        Part::Body => Pose::at(0.0, 27.0 + bounce * 0.7 + breath * 0.8).turned(-9.0 * pace),
        Part::FrontHand => Pose::at(16.0 - swing, 26.0 + bounce + breath),
        Part::BackHand => Pose::at(-18.0 + swing, 27.0 + bounce + breath),
        Part::FrontFoot => foot(0.0, 10.0),
        Part::BackFoot => foot(std::f32::consts::PI, -9.0),
        Part::Sword => Pose::at(-17.0, 36.0 + bounce).turned(-146.0),
    }
}

fn airborne(part: Part, moment: &Moment) -> Pose {
    let rise = (moment.climb / 700.0).clamp(-1.0, 1.0);
    match part {
        Part::Head => Pose::at(5.0, 65.0 + rise * 3.0).turned(rise * 7.0),
        Part::Eyes => Pose::at(21.0, 63.0 + rise * 5.0).turned(rise * 7.0),
        Part::Body => Pose::at(0.0, 30.0).turned(-6.0),
        Part::FrontHand => Pose::at(23.0, 34.0 - rise * 14.0),
        Part::BackHand => Pose::at(-25.0, 36.0 - rise * 14.0),
        Part::FrontFoot => Pose::at(13.0, 14.0 + rise * 6.0).turned(12.0),
        Part::BackFoot => Pose::at(-13.0, 7.0 - rise * 5.0).turned(-32.0),
        Part::Sword => Pose::at(-17.0, 38.0).turned(-140.0),
    }
}

fn sliding(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(-13.0, 33.0).turned(14.0),
        Part::Eyes => Pose::at(3.0, 35.0).turned(14.0),
        Part::Body => Pose::at(-4.0, 16.0).turned(62.0),
        Part::FrontHand => Pose::at(-2.0, 10.0),
        Part::BackHand => Pose::at(-34.0, 8.0),
        Part::FrontFoot => Pose::at(33.0, 9.0).turned(16.0),
        Part::BackFoot => Pose::at(17.0, 7.0),
        Part::Sword => Pose::at(-32.0, 26.0).turned(172.0),
    }
}

fn slashing(part: Part, progress: f32, swing: u8, moment: &Moment) -> Pose {
    let sweep = 1.0 - (1.0 - (progress * 1.9).min(1.0)).powi(3);
    let (from, to) = [(120.0, -58.0), (-70.0, 96.0), (150.0, -80.0)][usize::from(swing % 3)];
    let degrees = from + (to - from) * sweep;
    let grip = vec2(10.0, 34.0) + Vec2::from_angle(f32::to_radians(degrees)) * 24.0;
    let blade = grip + Vec2::from_angle(f32::to_radians(degrees)) * 34.0;
    match part {
        Part::Sword => Pose::at(blade.x, blade.y).turned(degrees),
        Part::FrontHand => Pose::at(grip.x, grip.y),
        Part::BackHand => Pose::at(-22.0, 32.0),
        Part::Head => Pose::at(9.0, 61.0).turned(-7.0),
        Part::Eyes => Pose::at(25.0, 59.0).turned(-7.0),
        Part::Body => Pose::at(4.0, 27.0).turned(-13.0),
        Part::FrontFoot if moment.is_grounded => Pose::at(23.0, 8.0),
        Part::BackFoot if moment.is_grounded => Pose::at(-19.0, 8.0).turned(-16.0),
        Part::FrontFoot | Part::BackFoot => airborne(part, moment),
    }
}

fn throwing(part: Part, moment: &Moment) -> Pose {
    match part {
        Part::FrontHand => Pose::at(37.0, 39.0),
        Part::BackHand => Pose::at(-24.0, 36.0),
        Part::Body => Pose::at(3.0, 27.0).turned(-10.0),
        _ if moment.is_grounded => running(part, moment),
        _ => airborne(part, moment),
    }
}

fn hurt(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(-9.0, 61.0).turned(20.0),
        Part::Eyes => Pose::at(6.0, 64.0).turned(20.0),
        Part::Body => Pose::at(-2.0, 28.0).turned(14.0),
        Part::FrontHand => Pose::at(27.0, 46.0),
        Part::BackHand => Pose::at(-29.0, 48.0),
        Part::FrontFoot => Pose::at(18.0, 15.0).turned(25.0),
        Part::BackFoot => Pose::at(-6.0, 9.0),
        Part::Sword => Pose::at(-20.0, 38.0).turned(-130.0),
    }
}

fn fainted(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(-31.0, 24.0).turned(82.0),
        Part::Eyes => Pose::at(-29.0, 40.0).turned(82.0),
        Part::Body => Pose::at(4.0, 14.0).turned(88.0),
        Part::FrontHand => Pose::at(-4.0, 7.0),
        Part::BackHand => Pose::at(14.0, 7.0),
        Part::FrontFoot => Pose::at(30.0, 11.0).turned(80.0),
        Part::BackFoot => Pose::at(29.0, 21.0).turned(70.0),
        Part::Sword => Pose::at(60.0, 6.0),
    }
}

fn look_around(
    time: Res<Time>,
    gallery: Res<Gallery>,
    puppets: Query<(&Puppet, &Children)>,
    mut parts: Query<(&Part, &mut Sprite)>,
) {
    let art = &gallery.hero;
    let is_blinking = time.elapsed_secs() % BLINK_EVERY < BLINK_SECONDS;
    for (puppet, children) in &puppets {
        let eyes = match puppet.action {
            Action::Hurt { .. } | Action::Fainted { .. } => &art.eyes_hurt,
            Action::Slashing { .. } | Action::Throwing { .. } | Action::Sliding { .. } => {
                &art.eyes_fierce
            }
            Action::Free if is_blinking => &art.eyes_blink,
            Action::Free => &art.eyes_open,
        };
        for child in children {
            if let Ok((Part::Eyes, mut sprite)) = parts.get_mut(*child)
                && sprite.image != *eyes.image()
            {
                sprite.image = eyes.image().clone();
            }
        }
    }
}

fn flash_when_fed(
    foes: Query<&Foe>,
    puppets: Query<(&ChildOf, &Children), With<Puppet>>,
    mut sprites: Query<&mut Sprite, With<Part>>,
) {
    for (owner, children) in &puppets {
        let Ok(foe) = foes.get(owner.parent()) else {
            continue;
        };
        for child in children {
            if let Ok(mut sprite) = sprites.get_mut(*child) {
                sprite.color = if foe.is_flashing() {
                    FLASH_COLOR
                } else {
                    Color::WHITE
                };
            }
        }
    }
}

fn blink_when_hurt(hero: Single<&Hero>, mut puppet: Single<&mut Visibility, With<HeroPuppet>>) {
    let is_flickering = hero.mercy > 0.0 && !hero.is_fainted() && (hero.mercy * 14.0).sin() < -0.2;
    **puppet = if is_flickering {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
}

#[cfg(test)]
mod shadow_tests {
    use super::*;
    use crate::game::course::Course;

    #[test]
    fn shadow_only_marks_a_landing_below_the_hero() {
        let path = Course::default().ground(200.0).ledge(40.0, 120.0, 100.0);
        assert_eq!(landing_height(vec2(90.0, 145.0), &path.solids), Some(120.0));
        assert_eq!(landing_height(vec2(90.0, 90.0), &path.solids), Some(0.0));
        assert_eq!(landing_height(vec2(210.0, 90.0), &path.solids), None);
    }
}
