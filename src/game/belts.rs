use bevy::prelude::*;

use super::body::{Body, Solids};
use super::gallery::Gallery;
use super::hero::Hero;
use super::{Screen, Step};

const TILE: f32 = 100.0;
const PATTERN: f32 = 50.0;
const TOP_TO_MIDDLE: f32 = 9.0;

#[derive(Component, Debug)]
struct Belt {
    left: f32,
    right: f32,
    floor: f32,
    speed: f32,
}

#[derive(Component, Debug)]
struct Tread {
    rest: f32,
    speed: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, carry.in_set(Step::Move))
        .add_systems(Update, roll.in_set(Step::Show));
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2, tiles: u8, speed: f32) {
    let width = f32::from(tiles) * TILE;
    commands.spawn((
        Belt {
            left: at.x,
            right: at.x + width,
            floor: at.y,
            speed,
        },
        Transform::from_translation(at.extend(0.0)),
        DespawnOnExit(Screen::Playing),
    ));
    for tile in 0..tiles {
        let rest = at.x + (f32::from(tile) + 0.5) * TILE;
        let mut sprite = gallery.keep.belt.sprite();
        sprite.flip_x = speed > 0.0;
        commands.spawn((
            Tread { rest, speed },
            sprite,
            Transform::from_xyz(rest, at.y - TOP_TO_MIDDLE, 0.5),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn carry(
    time: Res<Time>,
    solids: Res<Solids>,
    belts: Query<&Belt>,
    player: Single<(&Body, &mut Transform), With<Hero>>,
) {
    let (body, mut transform) = player.into_inner();
    let feet = transform.translation.truncate();
    let belt = belts.iter().find(|belt| {
        (belt.left..belt.right).contains(&feet.x) && (belt.floor - feet.y).abs() < 2.0
    });
    if let Some(belt) = belt.filter(|_| body.is_grounded) {
        let mut passenger = Body {
            velocity: Vec2::X * belt.speed,
            ..*body
        };
        let seconds = time.delta_secs();
        transform.translation.x = passenger.advance(feet, &solids.0, seconds).x;
    }
}

fn roll(time: Res<Time>, mut treads: Query<(&Tread, &mut Transform)>) {
    for (tread, mut transform) in &mut treads {
        let shift = (time.elapsed_secs() * tread.speed).rem_euclid(PATTERN) - PATTERN / 2.0;
        transform.translation.x = tread.rest + shift;
    }
}
