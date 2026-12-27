use bevy::prelude::*;

use super::body::{Body, SolidKind, Solids};
use super::combat::Serve;
use super::effects::Burst;
use super::gallery::Gallery;
use super::hungry::Hungry;
use super::mochi::ThrowChopsticks;
use super::sound::Sound;
use super::{Screen, Step};

const FLIGHT_SPEED: f32 = 920.0;
const FLIGHT_SECONDS: f32 = 0.8;
const TIP_SIZE: Vec2 = vec2(40.0, 14.0);

#[derive(Component, Debug)]
struct Chopsticks {
    facing: f32,
    left: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (launch, fly).chain().in_set(Step::Move));
}

fn launch(
    mut commands: Commands,
    gallery: Res<Gallery>,
    mut throws: MessageReader<ThrowChopsticks>,
) {
    for throw in throws.read() {
        commands.spawn((
            Chopsticks {
                facing: throw.facing,
                left: FLIGHT_SECONDS,
            },
            gallery.items.chopsticks.sprite(),
            Transform::from_translation(throw.from.extend(12.0)).with_scale(vec3(
                throw.facing,
                1.0,
                1.0,
            )),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    solids: Res<Solids>,
    mut chopsticks: Query<(Entity, &mut Chopsticks, &mut Transform)>,
    crowd: Query<(Entity, &Hungry, &Body, &Transform), Without<Chopsticks>>,
    mut servings: MessageWriter<Serve>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    for (entity, mut flight, mut transform) in &mut chopsticks {
        flight.left -= time.delta_secs();
        transform.translation.x += flight.facing * FLIGHT_SPEED * time.delta_secs();
        let spot = transform.translation.truncate();
        let tip = Rect::from_center_size(spot, TIP_SIZE);
        let target = crowd.iter().find(|(_, hungry, body, place)| {
            !hungry.is_fed()
                && !tip
                    .intersect(body.area(place.translation.truncate()))
                    .is_empty()
        });
        if let Some((villager, ..)) = target {
            servings.write(Serve {
                villager,
                portion: 1,
                push: vec2(flight.facing * 170.0, 90.0),
            });
            commands.entity(entity).despawn();
        } else if hits_wall(tip, &solids) {
            bursts.write(Burst::Sparks(spot));
            sounds.write(Sound::Stick);
            commands.entity(entity).despawn();
        } else if flight.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn hits_wall(tip: Rect, solids: &Solids) -> bool {
    solids
        .0
        .iter()
        .any(|solid| solid.kind == SolidKind::Block && !solid.area.intersect(tip).is_empty())
}
