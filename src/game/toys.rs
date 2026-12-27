use bevy::prelude::*;

use super::Step;
use super::body::Body;
use super::effects::Burst;
use super::mochi::Mochi;
use super::mochi_rig::MochiRig;
use super::rig::Rig;
use super::sound::Sound;

pub const DRUM_SIZE: Vec2 = vec2(96.0, 54.0);
const DRUM_LIFT: f32 = 1080.0;
const SWING_REACH: f32 = 0.36;
const SWING_PACE: f32 = 1.9;

#[derive(Component, Debug)]
pub struct Drum;

#[derive(Component, Debug)]
pub struct Pendulum {
    pub pivot: Vec2,
    pub length: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (swing, bounce).in_set(Step::Move));
}

fn swing(time: Res<Time>, mut pendulums: Query<(&Pendulum, &mut Transform)>) {
    for (pendulum, mut transform) in &mut pendulums {
        let angle = (time.elapsed_secs() * SWING_PACE + pendulum.pivot.x).sin() * SWING_REACH;
        let hanging = Vec2::from_angle(angle).rotate(Vec2::NEG_Y * pendulum.length);
        transform.translation = (pendulum.pivot + hanging).extend(transform.translation.z);
        transform.rotation = Quat::from_rotation_z(angle);
    }
}

fn bounce(
    player: Single<(&mut Mochi, &mut Body, &Transform)>,
    mut rig: Single<&mut Rig, With<MochiRig>>,
    mut drums: Query<&mut Transform, (With<Drum>, Without<Mochi>)>,
    time: Res<Time>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut mochi, mut body, transform) = player.into_inner();
    let area = body.area(transform.translation.truncate());
    for mut drum in &mut drums {
        let skin = Rect::from_center_size(drum.translation.truncate(), DRUM_SIZE);
        let is_landing = body.velocity.y < -40.0 && area.min.y > skin.min.y + 10.0;
        if is_landing && !skin.intersect(area).is_empty() {
            body.velocity.y = DRUM_LIFT;
            mochi.bounce();
            rig.squash = vec2(0.7, 1.35);
            drum.scale = vec3(1.2, 0.6, 1.0);
            bursts.write(Burst::Dust(skin.center()));
            sounds.write(Sound::Slam);
        }
        drum.scale.smooth_nudge(&Vec3::ONE, 9.0, time.delta_secs());
    }
}
