use bevy::prelude::*;

use super::body::{Body, Solid, Solids};
use super::chapter_one;
use super::course::{Course, Placement, Thing};
use super::effects::Burst;
use super::gallery::{Gallery, Picture};
use super::mochi::{Action, MAX_ONIGIRI, Mochi};
use super::pickups::{
    Bobbing, Breakable, Finish, Hazard, Journey, NoodleStand, Pickup, StickyBush,
};
use super::text::label;
use super::{Screen, Step, gramps, hungry, mochi_rig, stampede};
use crate::art::{TERRAIN_MARGIN, TerrainStyle, paint_terrain};

const START: Vec2 = vec2(110.0, 4.0);
const PIT_DEPTH: f32 = -330.0;
const FAINT_SECONDS: f32 = 1.3;
const LOG_CLEARANCE: f32 = 70.0;

#[derive(Message, Debug, Clone, Copy)]
pub struct Rewind;

pub fn plugin(app: &mut App) {
    app.add_message::<Rewind>()
        .init_resource::<Course>()
        .init_resource::<Solids>()
        .add_systems(OnEnter(Screen::Playing), build_stage)
        .add_systems(
            Update,
            (tumble_into_pit, wake_at_checkpoint).in_set(Step::Fight),
        );
}

fn build_stage(mut commands: Commands, gallery: Res<Gallery>, mut images: ResMut<Assets<Image>>) {
    let course = chapter_one::bamboo_road();
    for solid in &course.solids {
        spawn_terrain(&mut commands, &mut images, solid);
    }
    for placement in &course.placements {
        spawn_thing(&mut commands, &gallery, *placement);
    }
    spawn_mochi(&mut commands, &gallery);
    commands.insert_resource(Journey {
        checkpoint: START,
        naruto_total: count_naruto(&course),
        ..default()
    });
    commands.insert_resource(Solids(course.solids.clone()));
    commands.insert_resource(course);
}

fn count_naruto(course: &Course) -> u32 {
    let naruto = course
        .placements
        .iter()
        .filter(|placement| placement.thing == Thing::Naruto);
    naruto.count() as u32
}

fn spawn_terrain(commands: &mut Commands, images: &mut Assets<Image>, solid: &Solid) {
    let size = solid.area.size();
    let seed = solid.area.min.x.to_bits();
    let canvas = paint_terrain((size.x, size.y), TerrainStyle::BAMBOO_ROAD, u64::from(seed));
    let picture = Picture::develop(&canvas, images);
    let corner = vec2(
        solid.area.min.x - TERRAIN_MARGIN,
        solid.area.max.y + TERRAIN_MARGIN,
    );
    let center = corner + picture.size() * vec2(0.5, -0.5);
    commands.spawn((
        picture.sprite(),
        Transform::from_translation(center.extend(-5.0)),
        DespawnOnExit(Screen::Playing),
    ));
}

fn spawn_mochi(commands: &mut Commands, gallery: &Gallery) {
    commands
        .spawn((
            Mochi::default(),
            Mochi::body(),
            Transform::from_translation(START.extend(10.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| mochi_rig::spawn_rig(parent, gallery));
}

fn spawn_thing(commands: &mut Commands, gallery: &Gallery, Placement { thing, at }: Placement) {
    let items = &gallery.items;
    let mut place = |picture: &Picture, lift: f32, depth: f32| {
        let spot = (at + Vec2::Y * lift).extend(depth);
        commands
            .spawn((
                picture.sprite(),
                Transform::from_translation(spot),
                DespawnOnExit(Screen::Playing),
            ))
            .id()
    };
    match thing {
        Thing::Naruto => {
            let entity = place(&items.naruto, 0.0, 3.0);
            commands
                .entity(entity)
                .insert((Pickup::Naruto, Bobbing { rest: at.y }));
        }
        Thing::Onigiri => {
            let entity = place(&items.onigiri, 34.0, 3.0);
            commands
                .entity(entity)
                .insert((Pickup::Onigiri, Bobbing { rest: at.y + 34.0 }));
        }
        Thing::ChopstickBundle => {
            let entity = place(&items.chopsticks, 46.0, 3.0);
            commands
                .entity(entity)
                .insert((Pickup::Chopsticks, Bobbing { rest: at.y + 46.0 }));
        }
        Thing::NoodleStand => {
            let entity = place(&items.noodle_stand, 82.0, -2.0);
            commands.entity(entity).insert(NoodleStand::Cold);
        }
        Thing::StickyBush => {
            let entity = place(&items.sticky_bush, 32.0, 4.0);
            commands.entity(entity).insert((
                StickyBush,
                Breakable {
                    size: vec2(70.0, 60.0),
                },
            ));
        }
        Thing::Sawhorse => {
            let entity = place(&items.sawhorse, 30.0, 4.0);
            commands.entity(entity).insert((
                Hazard {
                    size: vec2(58.0, 44.0),
                },
                Breakable {
                    size: vec2(76.0, 56.0),
                },
            ));
        }
        Thing::HangingLog => {
            let entity = place(&items.log, LOG_CLEARANCE, 4.0);
            commands.entity(entity).insert(Hazard {
                size: vec2(104.0, 28.0),
            });
            for side in [-40.0, 40.0] {
                spawn_rope(commands, at + vec2(side, LOG_CLEARANCE));
            }
        }
        Thing::Hungry(villager) => {
            hungry::spawn(commands, gallery, villager, at);
        }
        Thing::BigGramps => gramps::spawn(commands, gallery, at),
        Thing::Stampede => stampede::spawn(commands, gallery, at),
        Thing::Sign(words) => {
            let entity = place(&items.sign, 98.0, -3.0);
            commands
                .entity(entity)
                .with_child(label(words, 23.0, vec3(0.0, 36.0, 0.1)));
        }
        Thing::Finish => {
            let entity = place(&items.gate, 129.0, -1.0);
            commands.entity(entity).insert(Finish);
        }
    }
}

fn spawn_rope(commands: &mut Commands, knot: Vec2) {
    const ROPE_LENGTH: f32 = 700.0;
    commands.spawn((
        Sprite::from_color(Color::srgb(0.42, 0.29, 0.25), vec2(5.0, ROPE_LENGTH)),
        Transform::from_translation((knot + Vec2::Y * ROPE_LENGTH / 2.0).extend(3.5)),
        DespawnOnExit(Screen::Playing),
    ));
}

fn tumble_into_pit(
    player: Single<(&mut Mochi, &mut Body, &mut Transform)>,
    journey: Res<Journey>,
    mut rewinds: MessageWriter<Rewind>,
) {
    let (mut mochi, mut body, mut transform) = player.into_inner();
    if transform.translation.y > PIT_DEPTH || mochi.is_fainted() {
        return;
    }
    mochi.take_hit();
    if !mochi.is_fainted() {
        rewinds.write(Rewind);
        body.velocity = Vec2::ZERO;
        transform.translation = journey.checkpoint.extend(transform.translation.z);
    }
}

fn wake_at_checkpoint(
    player: Single<(&mut Mochi, &mut Body, &mut Transform)>,
    mut journey: ResMut<Journey>,
    mut rewinds: MessageWriter<Rewind>,
    mut bursts: MessageWriter<Burst>,
) {
    let (mut mochi, mut body, mut transform) = player.into_inner();
    let Action::Fainted { elapsed } = mochi.action else {
        return;
    };
    if elapsed < FAINT_SECONDS {
        return;
    }
    journey.faints += 1;
    rewinds.write(Rewind);
    mochi.action = Action::Free;
    mochi.onigiri = MAX_ONIGIRI;
    mochi.facing = 1.0;
    body.velocity = Vec2::ZERO;
    transform.translation = journey.checkpoint.extend(transform.translation.z);
    bursts.write(Burst::Steam(journey.checkpoint + Vec2::Y * 40.0));
}
