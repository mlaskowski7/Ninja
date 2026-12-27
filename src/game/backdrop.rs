use bevy::prelude::*;

use super::Step;
use super::camera::{Gaze, VIEW_HEIGHT};
use super::gallery::Gallery;
use crate::art::{SCENERY_HEIGHT, SCENERY_WIDTH};

const LAPS: std::ops::RangeInclusive<i32> = -1..=1;

#[derive(Component, Debug)]
struct Scenery {
    lap: i32,
    scroll: f32,
    lift: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, hang_scenery)
        .add_systems(Update, scroll_scenery.in_set(Step::Show));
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
