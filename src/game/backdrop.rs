use bevy::prelude::*;
use rand::Rng;

use super::camera::{Gaze, VIEW_HEIGHT};
use super::course::Course;
use super::effects::Mote;
use super::gallery::Gallery;
use super::{Screen, Step};
use crate::art::{SCENERY_HEIGHT, SCENERY_WIDTH};

const MORNING: Vec3 = Vec3::ONE;
const AFTERNOON: Vec3 = vec3(1.0, 0.86, 0.62);
const DUSK: Vec3 = vec3(0.74, 0.6, 0.92);
const LEAF_EVERY_SECONDS: f32 = 0.45;

const LAPS: std::ops::RangeInclusive<i32> = -1..=1;

#[derive(Component, Debug)]
struct Scenery {
    lap: i32,
    scroll: f32,
    lift: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, hang_scenery)
        .add_systems(Update, (scroll_scenery, tint_scenery).in_set(Step::Show))
        .add_systems(Update, drop_leaves.in_set(Step::Think));
}

fn hang_scenery(mut commands: Commands, gallery: Res<Gallery>) {
    let scenery = &gallery.scenery;
    let layers = [
        (&scenery.sky, -90.0, 0.02, 0.0),
        (&scenery.mountains, -80.0, 0.08, 0.05),
        (&scenery.hills, -70.0, 0.2, 0.12),
        (&scenery.grove, -60.0, 0.42, 0.2),
        (&scenery.foreground, 80.0, 1.35, 1.0),
    ];
    for (picture, depth, scroll, lift) in layers {
        for lap in LAPS {
            commands.spawn((
                Scenery { lap, scroll, lift },
                picture.sprite(),
                Transform::from_xyz(0.0, 0.0, depth),
            ));
        }
    }
}

fn scroll_scenery(gaze: Res<Gaze>, mut layers: Query<(&Scenery, &mut Transform)>) {
    let spare_height = (SCENERY_HEIGHT - VIEW_HEIGHT) / 2.0;
    for (scenery, mut transform) in &mut layers {
        let travelled = (gaze.0.x * scenery.scroll).rem_euclid(SCENERY_WIDTH);
        transform.translation.x =
            gaze.0.x - travelled + scenery.lap as f32 * SCENERY_WIDTH + SCENERY_WIDTH / 2.0;
        let sink = (gaze.0.y - 175.0).max(0.0) * scenery.lift;
        transform.translation.y = gaze.0.y + spare_height - sink;
    }
}

fn tint_scenery(
    gaze: Res<Gaze>,
    course: Res<Course>,
    mut layers: Query<&mut Sprite, With<Scenery>>,
) {
    let progress = (gaze.0.x / course.length().max(1.0)).clamp(0.0, 1.0);
    let light = daylight(progress);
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

fn drop_leaves(
    mut commands: Commands,
    time: Res<Time>,
    gaze: Res<Gaze>,
    gallery: Res<Gallery>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = LEAF_EVERY_SECONDS;
    let mut rng = rand::rng();
    let at = gaze.0 + vec2(rng.random_range(-500.0..900.0), VIEW_HEIGHT * 0.55);
    commands.spawn((
        Mote {
            velocity: vec2(
                rng.random_range(-90.0..-40.0),
                rng.random_range(-110.0..-60.0),
            ),
            gravity: 0.0,
            spin: rng.random_range(-2.5..2.5),
            growth: 0.0,
            age: 0.0,
            lifetime: 8.0,
        },
        gallery.items.leaf.sprite(),
        Transform::from_translation(at.extend(-3.5)).with_scale(Vec3::splat(0.8)),
        DespawnOnExit(Screen::Playing),
    ));
}
