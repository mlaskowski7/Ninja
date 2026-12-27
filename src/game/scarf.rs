use bevy::prelude::*;

use super::gallery::Gallery;
use super::mochi::Mochi;
use super::{Screen, Step};

const LINKS: usize = 12;
const LINK_LENGTH: f32 = 5.6;
const WIND: Vec2 = vec2(-260.0, -190.0);
const DRAG: f32 = 0.9;

#[derive(Component, Debug)]
struct Scarf {
    points: [Vec2; LINKS],
    previous: [Vec2; LINKS],
}

#[derive(Component, Debug, Clone, Copy)]
struct Link {
    index: usize,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Playing), tie_scarf)
        .add_systems(
            Update,
            (flutter, lay_links)
                .chain()
                .in_set(Step::Show)
                .run_if(in_state(Screen::Playing)),
        );
}

fn tie_scarf(mut commands: Commands, gallery: Res<Gallery>) {
    commands.spawn((
        Scarf {
            points: [Vec2::ZERO; LINKS],
            previous: [Vec2::ZERO; LINKS],
        },
        DespawnOnExit(Screen::Playing),
    ));
    for index in 0..LINKS {
        let width = 1.0 - index as f32 / LINKS as f32 * 0.3;
        for (picture, depth, size) in [
            (&gallery.mochi.scarf_shadow, 9.0, 1.0),
            (&gallery.mochi.scarf_link, 9.1, 0.64),
        ] {
            commands.spawn((
                Link { index },
                picture.sprite(),
                Transform::from_xyz(0.0, 0.0, depth).with_scale(Vec3::splat(width * size)),
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
}

fn flutter(time: Res<Time>, mochi: Single<(&Transform, &Mochi)>, mut scarf: Single<&mut Scarf>) {
    let (transform, mochi) = *mochi;
    let knot = transform.translation.truncate() + vec2(-9.0 * mochi.facing, 41.0);
    let seconds = time.delta_secs().min(1.0 / 30.0);
    let ripple = (time.elapsed_secs() * 9.0).sin() * 420.0;
    let push = vec2(WIND.x * mochi.facing, WIND.y + ripple) * seconds * seconds;
    let Scarf { points, previous } = &mut **scarf;
    if points[0].distance(knot) > 300.0 {
        points.fill(knot);
        previous.fill(knot);
    }
    for (index, (point, last)) in points
        .iter_mut()
        .zip(previous.iter_mut())
        .enumerate()
        .skip(1)
    {
        let drift = (*point - *last) * DRAG;
        *last = *point;
        *point += drift + push * (1.0 + index as f32 * 0.12);
    }
    points[0] = knot;
    for index in 1..LINKS {
        let reach = (points[index] - points[index - 1]).clamp_length_max(LINK_LENGTH);
        points[index] = points[index - 1] + reach;
    }
}

fn lay_links(scarf: Single<&Scarf>, mut links: Query<(&Link, &mut Transform)>) {
    for (link, mut transform) in &mut links {
        transform.translation = scarf.points[link.index].extend(transform.translation.z);
    }
}
