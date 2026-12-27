use bevy::prelude::*;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::body::{Body, SolidKind, Solids};
use super::cast::Speaker::Auntie;
use super::chapter::Chapter;
use super::course::{Course, Thing};
use super::gallery::Gallery;
use super::hero::{Action, Hero};
use super::pickups::Journey;
use super::stage::{FAINT_SECONDS, furnish, paint_ahead};
use super::{Screen, Step};
use crate::art::Villager::{Grandpa, Granny, Kid};

const SIGHT: f32 = 2600.0;
const MEMORY: f32 = 2600.0;
const LOWEST_FLOOR: f32 = 0.0;
const HIGHEST_FLOOR: f32 = 160.0;
const STEP: f32 = 60.0;
const SECTIONS_PER_LESSON: usize = 2;
const CHECKPOINT_MARGIN: f32 = 70.0;

type Section = fn(Course) -> Course;

const SECTIONS: [Section; 10] = [
    fish_cake_hill,
    hungry_corner,
    log_alley,
    drum_leap,
    stepping_stones,
    courier_post,
    sticky_corner,
    kettle_kitchen,
    steam_walk,
    rush_hour,
];

#[derive(Resource, Debug)]
struct Road {
    rng: SmallRng,
    sections: usize,
    latest: Option<usize>,
}

impl Road {
    fn new(seed: u64) -> Self {
        Self {
            rng: SmallRng::seed_from_u64(seed),
            sections: 0,
            latest: None,
        }
    }

    fn extend(&mut self, course: Course) -> Course {
        let known = (3 + self.sections / SECTIONS_PER_LESSON).min(SECTIONS.len());
        let mut choice = self.rng.random_range(0..known);
        if Some(choice) == self.latest {
            choice = (choice + 1) % known;
        }
        self.latest = Some(choice);
        self.sections += 1;
        let floor = course.floor();
        let wanted = floor + STEP * self.rng.random_range(-1..=1) as f32;
        let climb = wanted.clamp(LOWEST_FLOOR, HIGHEST_FLOOR) - floor;
        let gap = self.rng.random_range(170.0..230.0);
        SECTIONS[choice](course.gap(gap).climb(climb))
    }
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Road::new(0))
        .add_systems(OnEnter(Screen::Playing), start_road.run_if(is_endless))
        .add_systems(
            Update,
            (
                (lay_road, sweep_road).chain().in_set(Step::Move),
                (measure, finish_run).in_set(Step::Fight),
            )
                .run_if(is_endless),
        );
}

pub fn is_endless(chapter: Res<Chapter>) -> bool {
    *chapter == Chapter::EndlessDelivery
}

pub fn first_steps() -> Course {
    Course::default()
        .ground(1700.0)
        .with(
            Thing::Chat(
                Auntie,
                "One hundred orders, one ninja!\nAnd do not look behind you.",
            ),
            200.0,
        )
        .with(Thing::ChopstickBundle, 420.0)
        .with(Thing::Chase, 640.0)
        .fish_cake_row(760.0, 40.0, 6)
        .with(Thing::Sawhorse, 1300.0)
}

fn start_road(mut road: ResMut<Road>) {
    *road = Road::new(rand::rng().random());
}

fn lay_road(
    mut commands: Commands,
    gallery: Res<Gallery>,
    chapter: Res<Chapter>,
    hero: Single<&Transform, With<Hero>>,
    mut road: ResMut<Road>,
    mut course: ResMut<Course>,
    mut solids: ResMut<Solids>,
) {
    if hero.translation.x + SIGHT < course.length() {
        return;
    }
    let forgotten = hero.translation.x - MEMORY;
    let mut longer = road.extend(course.clone());
    let fresh = longer.split_off_after(course.length());
    longer.forget_before(forgotten);
    solids.0.retain(|solid| solid.area.max.x > forgotten);
    solids.0.extend(fresh.solids.iter().copied());
    for solid in &fresh.solids {
        paint_ahead(&mut commands, *solid, chapter.terrain(0.0));
    }
    furnish(&mut commands, &gallery, *chapter, &fresh);
    longer.join(fresh);
    *course = longer;
}

fn sweep_road(
    mut commands: Commands,
    course: Res<Course>,
    hero: Single<&Transform, With<Hero>>,
    scraps: Query<(Entity, &Transform), (With<DespawnOnExit<Screen>>, Without<ChildOf>)>,
) {
    if !course.is_changed() {
        return;
    }
    for (entity, place) in &scraps {
        if place.translation.x < hero.translation.x - MEMORY {
            commands.entity(entity).despawn();
        }
    }
}

fn measure(
    player: Single<(&Body, &Transform), With<Hero>>,
    solids: Res<Solids>,
    mut journey: ResMut<Journey>,
) {
    let (body, transform) = *player;
    let x = transform.translation.x;
    journey.distance = journey.distance.max(x);
    let block = solids.0.iter().find(|solid| {
        solid.kind == SolidKind::Block && (solid.area.min.x..solid.area.max.x).contains(&x)
    });
    if let Some(block) = block.filter(|_| body.is_grounded) {
        journey.checkpoint = vec2(block.area.min.x + CHECKPOINT_MARGIN, block.area.max.y + 4.0);
    }
}

fn finish_run(hero: Single<&Hero>, mut screen: ResMut<NextState<Screen>>) {
    if matches!(hero.action, Action::Fainted { elapsed } if elapsed >= FAINT_SECONDS) {
        screen.set(Screen::Delivered);
    }
}

fn fish_cake_hill(course: Course) -> Course {
    course
        .ground(1100.0)
        .fish_cake_arc(-210.0, 130.0, 5)
        .ledge(360.0, 130.0, 260.0)
        .fish_cake_row(400.0, 170.0, 4)
        .with(Thing::Sawhorse, 480.0)
        .fish_cake_row(720.0, 40.0, 5)
}

fn hungry_corner(course: Course) -> Course {
    course
        .ground(1200.0)
        .with(Thing::Hungry(Kid), 520.0)
        .fish_cake_row(600.0, 40.0, 4)
        .with(Thing::Hungry(Granny), 900.0)
}

fn log_alley(course: Course) -> Course {
    course
        .ground(1300.0)
        .with(Thing::HangingLog, 420.0)
        .fish_cake_row(350.0, 24.0, 4)
        .with(Thing::Onigiri, 700.0)
        .with(Thing::SwingingLog, 960.0)
        .fish_cake_row(890.0, 24.0, 4)
}

fn drum_leap(course: Course) -> Course {
    course
        .ground(1100.0)
        .with(Thing::Drum, 330.0)
        .fish_cake_arc(260.0, 290.0, 5)
        .with(Thing::Hungry(Grandpa), 780.0)
}

fn stepping_stones(course: Course) -> Course {
    course
        .gap(560.0)
        .ground(800.0)
        .ledge(-680.0, 20.0, 180.0)
        .fish_cake_row(-660.0, 60.0, 3)
        .ledge(-350.0, 80.0, 180.0)
        .fish_cake_row(-330.0, 120.0, 3)
        .with(Thing::Sawhorse, 480.0)
}

fn courier_post(course: Course) -> Course {
    course
        .ground(1300.0)
        .fish_cake_row(330.0, 40.0, 4)
        .with(Thing::Courier, 820.0)
        .with(Thing::Onigiri, 1080.0)
}

fn sticky_corner(course: Course) -> Course {
    course
        .ground(1200.0)
        .with(Thing::StickyBush, 420.0)
        .fish_cake_row(520.0, 40.0, 4)
        .with(Thing::Hungry(Kid), 820.0)
        .with(Thing::Sawhorse, 1020.0)
}

fn kettle_kitchen(course: Course) -> Course {
    course
        .ground(1300.0)
        .with(Thing::Kettlebot, 760.0)
        .fish_cake_arc(860.0, 60.0, 5)
        .with(Thing::Hungry(Granny), 1130.0)
}

fn steam_walk(course: Course) -> Course {
    course
        .ground(1300.0)
        .with(Thing::SteamVent, 440.0)
        .fish_cake_row(520.0, 40.0, 4)
        .with(Thing::SteamVent, 820.0)
        .with(Thing::Onigiri, 1000.0)
}

fn rush_hour(course: Course) -> Course {
    course
        .ground(1700.0)
        .with(Thing::Hungry(Kid), 460.0)
        .with(Thing::Courier, 900.0)
        .ledge(620.0, 130.0, 240.0)
        .fish_cake_row(650.0, 170.0, 4)
        .with(Thing::Kettlebot, 1420.0)
        .with(Thing::Onigiri, 1560.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::chapter::tests::{assert_everything_stands, assert_reachable};

    #[test]
    fn every_random_road_can_be_run() {
        for seed in 0..40 {
            let mut road = Road::new(seed);
            let course = (0..60).fold(first_steps(), |course, _| road.extend(course));
            assert_reachable(&course);
            assert_everything_stands(&course);
        }
    }

    #[test]
    fn same_section_never_comes_twice_in_a_row() {
        let mut road = Road::new(7);
        let mut course = first_steps();
        let mut previous = None;
        for _ in 0..200 {
            course = road.extend(course);
            assert_ne!(road.latest, previous);
            previous = road.latest;
        }
    }
}
