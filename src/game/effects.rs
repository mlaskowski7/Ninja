use bevy::prelude::*;
use rand::Rng;

use super::gallery::{Gallery, Picture};
use super::{Screen, Step};

const SHAKE_FADE: f32 = 2.6;
const FROZEN_SPEED: f32 = 0.04;

#[derive(Resource, Debug, Default)]
pub struct Shake(f32);

impl Shake {
    pub fn jolt(&mut self, strength: f32) {
        self.0 = (self.0 + strength).min(1.0);
    }

    pub fn offset(&self) -> Vec2 {
        let mut rng = rand::rng();
        vec2(rng.random_range(-1.0..=1.0), rng.random_range(-1.0..=1.0)) * self.0 * self.0
    }
}

#[derive(Resource, Debug, Default)]
pub struct HitStop(f32);

impl HitStop {
    pub fn freeze(&mut self, seconds: f32) {
        self.0 = self.0.max(seconds);
    }
}

#[derive(Message, Debug, Clone, Copy)]
pub enum Burst {
    Sparks(Vec2),
    Steam(Vec2),
    Dust(Vec2),
    Leaves(Vec2),
}

#[derive(Component, Debug)]
pub struct Mote {
    pub velocity: Vec2,
    pub gravity: f32,
    pub spin: f32,
    pub growth: f32,
    pub age: f32,
    pub lifetime: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Shake>()
        .init_resource::<HitStop>()
        .add_message::<Burst>()
        .add_systems(
            Update,
            (apply_hit_stop, scatter_bursts, drift_motes).in_set(Step::Show),
        );
}

fn apply_hit_stop(
    real: Res<Time<Real>>,
    mut clock: ResMut<Time<Virtual>>,
    mut stop: ResMut<HitStop>,
    mut shake: ResMut<Shake>,
) {
    stop.0 = (stop.0 - real.delta_secs()).max(0.0);
    shake.0 = (shake.0 - SHAKE_FADE * real.delta_secs()).max(0.0);
    clock.set_relative_speed(if stop.0 > 0.0 { FROZEN_SPEED } else { 1.0 });
}

fn scatter_bursts(mut commands: Commands, gallery: Res<Gallery>, mut bursts: MessageReader<Burst>) {
    let items = &gallery.items;
    for burst in bursts.read() {
        match *burst {
            Burst::Sparks(at) => scatter(&mut commands, &items.spark, at, &SPARKS),
            Burst::Steam(at) => scatter(&mut commands, &items.steam, at, &STEAM),
            Burst::Dust(at) => scatter(&mut commands, &items.steam, at, &DUST),
            Burst::Leaves(at) => scatter(&mut commands, &items.leaf, at, &LEAVES),
        }
    }
}

struct Scatter {
    count: usize,
    speed: f32,
    lift: f32,
    gravity: f32,
    size: (f32, f32),
    growth: f32,
    lifetime: f32,
}

const SPARKS: Scatter = Scatter {
    count: 7,
    speed: 420.0,
    lift: 60.0,
    gravity: 700.0,
    size: (0.35, 0.9),
    growth: -1.6,
    lifetime: 0.4,
};
const STEAM: Scatter = Scatter {
    count: 9,
    speed: 130.0,
    lift: 130.0,
    gravity: -60.0,
    size: (0.6, 1.2),
    growth: 0.5,
    lifetime: 0.8,
};
const DUST: Scatter = Scatter {
    count: 4,
    speed: 90.0,
    lift: 40.0,
    gravity: 0.0,
    size: (0.2, 0.42),
    growth: 0.5,
    lifetime: 0.35,
};
const LEAVES: Scatter = Scatter {
    count: 10,
    speed: 260.0,
    lift: 180.0,
    gravity: 500.0,
    size: (0.6, 1.1),
    growth: -0.3,
    lifetime: 0.9,
};

fn scatter(commands: &mut Commands, picture: &Picture, at: Vec2, recipe: &Scatter) {
    let mut rng = rand::rng();
    for _ in 0..recipe.count {
        let direction = Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU));
        let size = rng.random_range(recipe.size.0..recipe.size.1);
        commands.spawn((
            Mote {
                velocity: direction * recipe.speed * rng.random_range(0.4..1.0)
                    + Vec2::Y * recipe.lift,
                gravity: recipe.gravity,
                spin: rng.random_range(-6.0..6.0),
                growth: recipe.growth,
                age: 0.0,
                lifetime: recipe.lifetime * rng.random_range(0.7..1.2),
            },
            picture.sprite(),
            Transform::from_translation(at.extend(40.0)).with_scale(Vec3::splat(size)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn drift_motes(
    mut commands: Commands,
    time: Res<Time>,
    mut motes: Query<(Entity, &mut Mote, &mut Transform, &mut Sprite)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut mote, mut transform, mut sprite) in &mut motes {
        mote.age += seconds;
        if mote.age >= mote.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        mote.velocity.y -= mote.gravity * seconds;
        transform.translation += (mote.velocity * seconds).extend(0.0);
        transform.rotate_z(mote.spin * seconds);
        transform.scale =
            (transform.scale + Vec3::splat(mote.growth * seconds)).max(Vec3::splat(0.02));
        let fade = 1.0 - mote.age / mote.lifetime;
        sprite.color.set_alpha((fade * 2.0).min(1.0));
    }
}
