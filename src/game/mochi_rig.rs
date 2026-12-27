use bevy::prelude::*;

use super::Step;
use super::body::Body;
use super::gallery::Gallery;
use super::mochi::{Action, Mochi, SLASH_SECONDS};
use super::rig::{Pose, Rig};
use super::sound::Sound;

const STRIDE_RATE: f32 = 0.048;
const BLINK_EVERY: f32 = 3.1;
const BLINK_SECONDS: f32 = 0.12;

#[derive(Component, Debug, Default)]
pub struct MochiRig {
    stride: f32,
}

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

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (animate, look_around, blink_when_hurt).in_set(Step::Show),
    );
}

pub fn spawn_rig(parent: &mut ChildSpawnerCommands, gallery: &Gallery) {
    let art = &gallery.mochi;
    let parts = [
        (Part::BackHand, &art.hand, -0.4),
        (Part::BackFoot, &art.foot, -0.3),
        (Part::FrontFoot, &art.foot, -0.2),
        (Part::Body, &art.body, 0.0),
        (Part::Head, &art.head, 0.2),
        (Part::Eyes, &art.eyes_open, 0.3),
        (Part::Sword, &art.sword, 0.4),
        (Part::FrontHand, &art.hand, 0.5),
    ];
    parent
        .spawn((MochiRig::default(), Rig::default()))
        .with_children(|rig| {
            for (part, picture, depth) in parts {
                rig.spawn((
                    part,
                    picture.sprite(),
                    Transform::from_xyz(0.0, 40.0, depth),
                ));
            }
        });
}

struct Moment {
    action: Action,
    stride: f32,
    pace: f32,
    climb: f32,
    is_grounded: bool,
    now: f32,
}

fn animate(
    time: Res<Time>,
    player: Single<(&Mochi, &Body)>,
    rig: Single<(&mut MochiRig, &mut Rig)>,
    mut parts: Query<(&Part, &mut Transform)>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mochi, body) = *player;
    let (mut gait, mut rig) = rig.into_inner();
    rig.facing = mochi.facing;
    let previous_stride = gait.stride;
    gait.stride += body.velocity.x.abs() * STRIDE_RATE * time.delta_secs();
    if body.is_grounded && mochi.action == Action::Free && has_stepped(previous_stride, gait.stride)
    {
        sounds.write(Sound::Step);
    }
    let moment = Moment {
        action: mochi.action,
        stride: gait.stride,
        pace: (body.velocity.x.abs() / 345.0).min(1.0),
        climb: body.velocity.y,
        is_grounded: body.is_grounded,
        now: time.elapsed_secs(),
    };
    for (part, mut transform) in &mut parts {
        if *part == Part::Sword {
            transform.translation.z = sword_depth(moment.action);
        }
        pose(*part, &moment).settle(&mut transform, time.delta_secs());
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
    mochi: Single<&Mochi>,
    mut parts: Query<(&Part, &mut Sprite)>,
) {
    let art = &gallery.mochi;
    let is_blinking = time.elapsed_secs() % BLINK_EVERY < BLINK_SECONDS;
    let eyes = match mochi.action {
        Action::Hurt { .. } | Action::Fainted { .. } => &art.eyes_hurt,
        Action::Slashing { .. } | Action::Throwing { .. } | Action::Sliding { .. } => {
            &art.eyes_fierce
        }
        Action::Free if is_blinking => &art.eyes_blink,
        Action::Free => &art.eyes_open,
    };
    for (part, mut sprite) in &mut parts {
        if *part == Part::Eyes && sprite.image != *eyes.image() {
            sprite.image = eyes.image().clone();
        }
    }
}

fn blink_when_hurt(mochi: Single<&Mochi>, mut rig: Single<&mut Visibility, With<MochiRig>>) {
    let is_flickering =
        mochi.mercy > 0.0 && !mochi.is_fainted() && (mochi.mercy * 14.0).sin() < -0.2;
    **rig = if is_flickering {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
}
