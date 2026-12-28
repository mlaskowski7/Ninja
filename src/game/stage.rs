use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::body::{Body, Solid, SolidKind, Solids};
use super::chapter::Chapter;
use super::chat::{Chat, Load};
use super::course::{Course, Placement, Thing};
use super::effects::Burst;
use super::endless::is_endless;
use super::gallery::{Gallery, Picture};
use super::hero::{Action, Hero, MAX_ONIGIRI};
use super::pickups::{
    Bobbing, Breakable, Finish, Hazard, Journey, NoodleStand, Pickup, StickyBush,
};
use super::puppet::{HeroPuppet, spawn_puppet};
use super::text::label;
use super::thrower::Trade;
use super::toys::{Drum, Pendulum, spawn_firework, spawn_steam_vent};
use super::{Screen, Step, belts, chat, gramps, hungry, shogun, stampede, suzu, thrower};
use crate::art::{Canvas, TERRAIN_MARGIN, TerrainStyle, paint_terrain};

const START: Vec2 = vec2(110.0, 4.0);
const PIT_DEPTH: f32 = -330.0;
pub const FAINT_SECONDS: f32 = 1.3;
const LOG_CLEARANCE: f32 = 70.0;
const SWING_LENGTH: f32 = 520.0;
const ROPE_COLOR: Color = Color::srgb(0.42, 0.29, 0.25);
const DECOR_CLEARANCE: f32 = 130.0;
const DECOR_SPACING: std::ops::Range<f32> = 230.0..420.0;

#[derive(Message, Debug, Clone, Copy)]
pub struct Rewind;

#[derive(Component)]
struct Painting {
    painting: Task<Canvas>,
    solid: Solid,
}

pub fn plugin(app: &mut App) {
    app.add_message::<Rewind>()
        .init_resource::<Course>()
        .init_resource::<Solids>()
        .add_systems(OnEnter(Screen::Playing), build_stage)
        .add_systems(Update, hang_paintings.in_set(Step::Show))
        .add_systems(
            Update,
            (tumble_into_pit, wake_at_checkpoint.run_if(not(is_endless))).in_set(Step::Fight),
        );
}

pub(super) fn build_stage(
    mut commands: Commands,
    chapter: Res<Chapter>,
    gallery: Res<Gallery>,
    mut images: ResMut<Assets<Image>>,
) {
    let course = chapter.course();
    for solid in &course.solids {
        let style = chapter.terrain(solid.area.min.x / course.length());
        spawn_terrain(&mut commands, &mut images, solid, style);
    }
    furnish(&mut commands, &gallery, *chapter, &course);
    spawn_hero(&mut commands, &gallery);
    commands.insert_resource(Journey {
        checkpoint: START,
        fish_cake_total: count_fish_cake(&course),
        ..default()
    });
    commands.insert_resource(Solids(course.solids.clone()));
    commands.insert_resource(course);
}

pub fn furnish(commands: &mut Commands, gallery: &Gallery, chapter: Chapter, course: &Course) {
    let blocks = course.solids.iter();
    for solid in blocks.filter(|solid| solid.kind == SolidKind::Block) {
        scatter_decor(commands, &decor(gallery, chapter), course, solid);
    }
    for placement in &course.placements {
        spawn_thing(commands, gallery, *placement);
    }
}

fn count_fish_cake(course: &Course) -> u32 {
    let fish_cake = course
        .placements
        .iter()
        .filter(|placement| placement.thing == Thing::FishCake);
    fish_cake.count() as u32
}

fn is_crowded(course: &Course, x: f32) -> bool {
    course.placements.iter().any(|placement| {
        !matches!(
            placement.thing,
            Thing::FishCake | Thing::Hungry(_) | Thing::Chat(..)
        ) && (placement.at.x - x).abs() < DECOR_CLEARANCE
    })
}

fn decor(gallery: &Gallery, chapter: Chapter) -> [(&Picture, f32); 5] {
    let (scenic, town, keep) = (&gallery.scenic, &gallery.town, &gallery.keep);
    match chapter {
        Chapter::BambooRoad | Chapter::EndlessDelivery => [
            (&scenic.stone_lantern, 54.0),
            (&scenic.boulder, 28.0),
            (&scenic.flowers, 26.0),
            (&scenic.bunting, 88.0),
            (&scenic.flowers, 26.0),
        ],
        Chapter::LanternNight => [
            (&town.lamp, 104.0),
            (&town.cat, 42.0),
            (&town.chimney, 45.0),
            (&town.laundry, 90.0),
            (&town.lamp, 104.0),
        ],
        Chapter::SteamKeep => [
            (&keep.gauge, 59.0),
            (&keep.gear, 58.0),
            (&keep.barrel, 41.0),
            (&keep.gauge, 59.0),
            (&keep.barrel, 41.0),
        ],
    }
}

fn scatter_decor(
    commands: &mut Commands,
    choices: &[(&Picture, f32)],
    course: &Course,
    solid: &Solid,
) {
    let mut rng = SmallRng::seed_from_u64(u64::from(solid.area.max.x.to_bits()));
    let mut x = solid.area.min.x + rng.random_range(60.0..200.0);
    while x < solid.area.max.x - 170.0 {
        let (picture, lift) = choices[rng.random_range(0..choices.len())];
        if is_crowded(course, x) {
            x += DECOR_SPACING.start;
            continue;
        }
        commands.spawn((
            picture.sprite(),
            Transform::from_xyz(x, solid.area.max.y + lift, -4.0),
            DespawnOnExit(Screen::Playing),
        ));
        x += rng.random_range(DECOR_SPACING);
    }
}

fn spawn_terrain(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    solid: &Solid,
    style: TerrainStyle,
) {
    let picture = Picture::develop(&paint_solid(solid, style), images);
    commands.spawn(terrain(&picture, solid));
}

fn paint_solid(solid: &Solid, style: TerrainStyle) -> Canvas {
    let size = solid.area.size();
    let seed = solid.area.min.x.to_bits();
    paint_terrain((size.x, size.y), style, u64::from(seed))
}

fn terrain(picture: &Picture, solid: &Solid) -> impl Bundle {
    let corner = vec2(
        solid.area.min.x - TERRAIN_MARGIN,
        solid.area.max.y + TERRAIN_MARGIN,
    );
    let center = corner + picture.size() * vec2(0.5, -0.5);
    (
        picture.sprite(),
        Transform::from_translation(center.extend(-5.0)),
        DespawnOnExit(Screen::Playing),
    )
}

pub fn paint_ahead(commands: &mut Commands, solid: Solid, style: TerrainStyle) {
    let painting = AsyncComputeTaskPool::get().spawn(async move { paint_solid(&solid, style) });
    commands.spawn((Painting { painting, solid }, DespawnOnExit(Screen::Playing)));
}

fn hang_paintings(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut paintings: Query<(Entity, &mut Painting)>,
) {
    for (entity, mut wet) in &mut paintings {
        if let Some(canvas) = check_ready(&mut wet.painting) {
            let picture = Picture::develop(&canvas, &mut images);
            commands
                .entity(entity)
                .remove::<Painting>()
                .insert(terrain(&picture, &wet.solid));
        }
    }
}

fn spawn_hero(commands: &mut Commands, gallery: &Gallery) {
    commands.spawn((
        super::puppet::Shadow,
        gallery.items.shadow.sprite(),
        Transform::default(),
        DespawnOnExit(Screen::Playing),
    ));
    commands
        .spawn((
            Hero::default(),
            Hero::body(),
            Transform::from_translation(START.extend(10.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|parent| {
            let puppet = spawn_puppet(parent, &gallery.hero, &gallery.hero.sword);
            parent.commands().entity(puppet).insert(HeroPuppet);
        });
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
        Thing::FishCake => {
            let entity = place(&items.fish_cake, 0.0, 3.0);
            commands
                .entity(entity)
                .insert((Pickup::FishCake, Bobbing { rest: at.y }));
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
        Thing::SwingingLog => {
            let entity = place(&items.log, LOG_CLEARANCE, 4.0);
            commands
                .entity(entity)
                .insert((
                    Hazard {
                        size: vec2(96.0, 28.0),
                    },
                    Pendulum {
                        pivot: at + Vec2::Y * (LOG_CLEARANCE + SWING_LENGTH),
                        length: SWING_LENGTH,
                    },
                ))
                .with_children(|log| {
                    for side in [-40.0, 40.0] {
                        log.spawn((
                            Sprite::from_color(ROPE_COLOR, vec2(5.0, SWING_LENGTH)),
                            Transform::from_xyz(side, SWING_LENGTH / 2.0, -0.1),
                        ));
                    }
                });
        }
        Thing::Drum => {
            let entity = place(&gallery.scenic.drum, 29.0, 4.0);
            commands.entity(entity).insert(Drum);
        }
        Thing::Hungry(villager) => {
            hungry::spawn(commands, gallery, villager, at);
        }
        Thing::BigGramps => gramps::spawn(commands, gallery, at),
        Thing::Stampede => stampede::spawn(commands, gallery, at, stampede::LENGTH),
        Thing::Chase => stampede::spawn(commands, gallery, at, f32::INFINITY),
        Thing::Sign(words) | Thing::Lesson(words, _) => {
            let entity = place(&items.sign, 98.0, -3.0);
            commands.entity(entity).with_children(|sign| {
                let pad = match thing {
                    Thing::Lesson(_, pad) => pad,
                    _ => words,
                };
                sign.spawn((
                    super::controls::Prompt(words, pad),
                    label("", 23.0, vec3(0.0, 36.0, 0.1)),
                ));
            });
        }
        Thing::Chat(speaker, words) => {
            commands.spawn((
                Chat { speaker, words },
                Transform::from_translation(at.extend(0.0)),
                DespawnOnExit(Screen::Playing),
            ));
        }
        Thing::Suzu(words) => chat::spawn_cameo(commands, gallery, at, Load::Pot, words),
        Thing::Friend(words) => chat::spawn_cameo(commands, gallery, at, Load::Nothing, words),
        Thing::Kettlebot => thrower::spawn(commands, gallery, Trade::Kettlebot, at),
        Thing::SteamVent => spawn_steam_vent(commands, gallery, at),
        Thing::Belt { tiles, speed } => belts::spawn(commands, gallery, at, tiles, speed),
        Thing::ShogunFight => shogun::spawn(commands, gallery, at),
        Thing::Courier => thrower::spawn(commands, gallery, Trade::Courier, at),
        Thing::Firework => spawn_firework(commands, gallery, at),
        Thing::SuzuFight => suzu::spawn(commands, gallery, at),
        Thing::Finish => {
            let entity = place(&items.gate, 129.0, -1.0);
            commands.entity(entity).insert(Finish);
        }
    }
}

fn spawn_rope(commands: &mut Commands, knot: Vec2) {
    const ROPE_LENGTH: f32 = 700.0;
    commands.spawn((
        Sprite::from_color(ROPE_COLOR, vec2(5.0, ROPE_LENGTH)),
        Transform::from_translation((knot + Vec2::Y * ROPE_LENGTH / 2.0).extend(3.5)),
        DespawnOnExit(Screen::Playing),
    ));
}

fn tumble_into_pit(
    player: Single<(&mut Hero, &mut Body, &mut Transform)>,
    journey: Res<Journey>,
    mut rewinds: MessageWriter<Rewind>,
) {
    let (mut hero, mut body, mut transform) = player.into_inner();
    if transform.translation.y > PIT_DEPTH || hero.is_fainted() {
        return;
    }
    hero.take_hit();
    if !hero.is_fainted() {
        rewinds.write(Rewind);
        body.velocity = Vec2::ZERO;
        transform.translation = journey.checkpoint.extend(transform.translation.z);
    }
}

fn wake_at_checkpoint(
    player: Single<(&mut Hero, &mut Body, &mut Transform)>,
    mut journey: ResMut<Journey>,
    mut rewinds: MessageWriter<Rewind>,
    mut bursts: MessageWriter<Burst>,
) {
    let (mut hero, mut body, mut transform) = player.into_inner();
    let Action::Fainted { elapsed } = hero.action else {
        return;
    };
    if elapsed < FAINT_SECONDS {
        return;
    }
    journey.faints += 1;
    rewinds.write(Rewind);
    hero.action = Action::Free;
    hero.onigiri = MAX_ONIGIRI;
    hero.facing = 1.0;
    body.velocity = Vec2::ZERO;
    transform.translation = journey.checkpoint.extend(transform.translation.z);
    bursts.write(Burst::Steam(journey.checkpoint + Vec2::Y * 40.0));
}
