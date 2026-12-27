use bevy::prelude::*;

use super::body::Body;
use super::effects::Burst;
use super::gallery::{Gallery, Picture};
use super::hero::Hero;
use super::pickups::Hazard;
use super::puppet::HeroPuppet;
use super::rig::Rig;
use super::sound::Sound;
use super::{Screen, Step};

pub const DRUM_SIZE: Vec2 = vec2(96.0, 54.0);
const DRUM_LIFT: f32 = 1080.0;
const FIREWORK_CYCLE: f32 = 2.7;
const QUIET_SECONDS: f32 = 1.9;
const FIZZ_SECONDS: f32 = 0.6;
const JET_SIZE: Vec2 = vec2(46.0, 210.0);
const JET_RISE: f32 = 146.0;
const EARSHOT: f32 = 700.0;
const SWING_REACH: f32 = 0.36;
const SWING_PACE: f32 = 1.9;

#[derive(Component, Debug)]
pub struct Drum;

#[derive(Component, Debug)]
pub struct Firework {
    phase: f32,
    is_roaring: bool,
}

impl Firework {
    pub fn seconds_until_roar(&self, now: f32) -> f32 {
        let moment = (now + self.phase).rem_euclid(FIREWORK_CYCLE);
        (QUIET_SECONDS - moment).max(0.0)
    }
}

#[derive(Component, Debug)]
pub struct Pendulum {
    pub pivot: Vec2,
    pub length: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (swing, bounce, launch_fireworks).in_set(Step::Move));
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
    player: Single<(&mut Hero, &mut Body, &Transform)>,
    mut rig: Single<&mut Rig, With<HeroPuppet>>,
    mut drums: Query<&mut Transform, (With<Drum>, Without<Hero>)>,
    time: Res<Time>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut hero, mut body, transform) = player.into_inner();
    let area = body.area(transform.translation.truncate());
    for mut drum in &mut drums {
        let skin = Rect::from_center_size(drum.translation.truncate(), DRUM_SIZE);
        let is_landing = body.velocity.y < -40.0 && area.min.y > skin.min.y + 10.0;
        if is_landing && !skin.intersect(area).is_empty() {
            body.velocity.y = DRUM_LIFT;
            hero.bounce();
            rig.squash = vec2(0.7, 1.35);
            drum.scale = vec3(1.2, 0.6, 1.0);
            bursts.write(Burst::Dust(skin.center()));
            sounds.write(Sound::Slam);
        }
        drum.scale.smooth_nudge(&Vec3::ONE, 9.0, time.delta_secs());
    }
}

pub fn spawn_firework(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    let art = &gallery.town;
    spawn_geyser(commands, (&art.mortar, 30.0), &art.fountain, at);
}

pub fn spawn_steam_vent(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    let art = &gallery.keep;
    spawn_geyser(commands, (&art.vent, 12.0), &art.steam_jet, at);
}

fn spawn_geyser(commands: &mut Commands, nozzle: (&Picture, f32), jet: &Picture, at: Vec2) {
    let (picture, lift) = nozzle;
    let rise = lift + JET_RISE;
    commands.spawn((
        picture.sprite(),
        Transform::from_translation((at + Vec2::Y * lift).extend(3.6)),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        Firework {
            phase: at.x * 0.0021,
            is_roaring: false,
        },
        Hazard { size: Vec2::ZERO },
        jet.sprite(),
        Transform::from_translation((at + Vec2::Y * rise).extend(3.5)),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
}

fn launch_fireworks(
    time: Res<Time>,
    hero: Single<&Transform, With<Hero>>,
    mut fireworks: Query<
        (&mut Firework, &mut Hazard, &mut Transform, &mut Visibility),
        Without<Hero>,
    >,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let now = time.elapsed_secs();
    for (mut firework, mut hazard, mut transform, mut visibility) in &mut fireworks {
        let wait = firework.seconds_until_roar(now);
        let muzzle = transform.translation.truncate() - Vec2::Y * (JET_RISE - 30.0);
        let was_roaring = firework.is_roaring;
        firework.is_roaring = wait == 0.0;
        hazard.size = if firework.is_roaring {
            JET_SIZE
        } else {
            Vec2::ZERO
        };
        *visibility = if firework.is_roaring {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        transform.scale = vec3(1.0 + (now * 50.0).sin() * 0.1, 1.0, 1.0);
        let is_near = (hero.translation.x - muzzle.x).abs() < EARSHOT;
        if firework.is_roaring && !was_roaring && is_near {
            sounds.write(Sound::Firework);
        }
        let fizzes = (0.0..FIZZ_SECONDS).contains(&wait) && !firework.is_roaring;
        if fizzes && is_near && (wait * 10.0).fract() < time.delta_secs() * 10.0 {
            bursts.write(Burst::Sparks(muzzle));
        }
    }
}
