use bevy::prelude::*;
use rand::Rng;

use super::camera::{Gaze, VIEW_HEIGHT};
use super::chapter::Chapter;
use super::course::Course;
use super::effects::Mote;
use super::gallery::Gallery;
use super::{Screen, Step};
use crate::art::{SCENERY_HEIGHT, SCENERY_WIDTH};

const MORNING: Vec3 = Vec3::ONE;
const AFTERNOON: Vec3 = vec3(1.0, 0.86, 0.62);
const DUSK: Vec3 = vec3(0.74, 0.6, 0.92);
const DAY_LENGTH: f32 = 4500.0;
const DRIFT_EVERY_SECONDS: f32 = 0.45;

const LAPS: std::ops::RangeInclusive<i32> = -1..=1;

const LAYERS: [Layer; 5] = [
    Layer::new(-90.0, 0.02, 0.0),
    Layer::new(-80.0, 0.08, 0.05),
    Layer::new(-70.0, 0.2, 0.12),
    Layer::new(-60.0, 0.42, 0.2),
    Layer::new(80.0, 1.35, 1.0),
];

#[derive(Debug, Clone, Copy)]
struct Layer {
    depth: f32,
    scroll: f32,
    lift: f32,
}

impl Layer {
    const fn new(depth: f32, scroll: f32, lift: f32) -> Self {
        Self {
            depth,
            scroll,
            lift,
        }
    }
}

#[derive(Component, Debug)]
struct Scenery {
    layer: Layer,
    lap: i32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            hang_scenery.run_if(resource_changed::<Chapter>),
            (scroll_scenery, tint_scenery),
        )
            .chain()
            .in_set(Step::Show),
    )
    .add_systems(Update, drift.in_set(Step::Think));
}

fn hang_scenery(
    mut commands: Commands,
    chapter: Res<Chapter>,
    gallery: Res<Gallery>,
    old: Query<Entity, With<Scenery>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let scenery = gallery.scenery(*chapter);
    let pictures = [
        &scenery.sky,
        &scenery.mountains,
        &scenery.hills,
        &scenery.grove,
        &scenery.foreground,
    ];
    for (picture, layer) in pictures.into_iter().zip(LAYERS) {
        for lap in LAPS {
            commands.spawn((
                Scenery { layer, lap },
                picture.sprite(),
                Transform::from_xyz(0.0, 0.0, layer.depth),
            ));
        }
    }
}

fn scroll_scenery(gaze: Res<Gaze>, mut layers: Query<(&Scenery, &mut Transform)>) {
    let spare_height = (SCENERY_HEIGHT - VIEW_HEIGHT) / 2.0;
    for (scenery, mut transform) in &mut layers {
        let travelled = (gaze.0.x * scenery.layer.scroll).rem_euclid(SCENERY_WIDTH);
        transform.translation.x =
            gaze.0.x - travelled + scenery.lap as f32 * SCENERY_WIDTH + SCENERY_WIDTH / 2.0;
        let sink = (gaze.0.y - 175.0).max(0.0) * scenery.layer.lift;
        transform.translation.y = gaze.0.y + spare_height - sink;
    }
}

fn tint_scenery(
    gaze: Res<Gaze>,
    course: Res<Course>,
    chapter: Res<Chapter>,
    mut layers: Query<&mut Sprite, With<Scenery>>,
) {
    let light = match *chapter {
        Chapter::BambooRoad => daylight((gaze.0.x / course.length().max(1.0)).clamp(0.0, 1.0)),
        Chapter::EndlessDelivery => daylight(0.5 - 0.5 * (gaze.0.x / DAY_LENGTH).cos()),
        Chapter::LanternNight | Chapter::SteamKeep => Vec3::ONE,
    };
    let tint = Color::srgb(light.x, light.y, light.z);
    for mut sprite in &mut layers {
        sprite.color = tint;
    }
}

fn daylight(progress: f32) -> Vec3 {
    if progress < 0.5 {
        MORNING.lerp(AFTERNOON, progress * 2.0)
    } else {
        AFTERNOON.lerp(DUSK, progress * 2.0 - 1.0)
    }
}

fn drift(
    mut commands: Commands,
    time: Res<Time>,
    gaze: Res<Gaze>,
    chapter: Res<Chapter>,
    gallery: Res<Gallery>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = DRIFT_EVERY_SECONDS;
    let mut rng = rand::rng();
    let across = rng.random_range(-500.0..900.0);
    let (picture, rise, velocity, size) = match *chapter {
        Chapter::BambooRoad | Chapter::EndlessDelivery => (
            &gallery.items.leaf,
            0.55,
            vec2(
                rng.random_range(-90.0..-40.0),
                rng.random_range(-110.0..-60.0),
            ),
            0.8,
        ),
        Chapter::LanternNight | Chapter::SteamKeep => (
            &gallery.items.spark,
            -0.5,
            vec2(rng.random_range(-30.0..30.0), rng.random_range(40.0..80.0)),
            0.4,
        ),
    };
    let at = gaze.0 + vec2(across, VIEW_HEIGHT * rise);
    commands.spawn((
        Mote {
            velocity,
            gravity: 0.0,
            spin: rng.random_range(-2.5..2.5),
            growth: 0.0,
            age: 0.0,
            lifetime: 8.0,
        },
        picture.sprite(),
        Transform::from_translation(at.extend(-3.5)).with_scale(Vec3::splat(size)),
        DespawnOnExit(Screen::Playing),
    ));
}
