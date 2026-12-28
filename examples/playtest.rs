use std::{env, fs};

use bevy::camera::RenderTarget;
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use ninja::game::body::{Body, Solid, SolidKind, Solids};
use ninja::game::chapter::Chapter;
use ninja::game::controls::{Controls, read_controls};
use ninja::game::course::{Course, Thing};
use ninja::game::foe::Foe;
use ninja::game::hero::Hero;
use ninja::game::hungry::{Hungry, Mood};
use ninja::game::pickups::{Hazard, Journey};
use ninja::game::toys::Firework;
use ninja::game::{GamePlugin, Presence, Screen, Step};

const PHOTO_EVERY_SECONDS: f32 = 1.7;
const TITLE_SECONDS: f32 = 2.0;
const PAGE_SECONDS: f32 = 0.85;
const TEA_AFTER_SECONDS: f32 = 2.0;
const TEA_SECONDS: f32 = 8.0;
const AFTER_TEA_SECONDS: f32 = 2.5;
const RESULTS_SECONDS: f32 = 1.5;
const ENDLESS_ENOUGH: f32 = 14_000.0;
const PATIENCE_SECONDS: f32 = 90.0;
const BOSS_SIGHT: f32 = 800.0;
const GUARD_DISTANCE: f32 = 420.0;
const BOSS_REACH: f32 = 330.0;

#[derive(Resource)]
struct PhotoTimer(Timer);

#[derive(Resource, Clone, Copy, PartialEq, Eq)]
enum Scene {
    Level,
    Stampede,
    Boss,
    Lanterns,
    Fireworks,
    Suzu,
    Keep,
    Vents,
    Shogun,
    Endless,
    Caught,
    TeaBreak,
}

impl Scene {
    fn requested() -> Self {
        match env::args().nth(1).as_deref() {
            Some("stampede") => Self::Stampede,
            Some("boss") => Self::Boss,
            Some("lanterns") => Self::Lanterns,
            Some("fireworks") => Self::Fireworks,
            Some("suzu") => Self::Suzu,
            Some("keep") => Self::Keep,
            Some("vents") => Self::Vents,
            Some("shogun") => Self::Shogun,
            Some("endless") => Self::Endless,
            Some("caught") => Self::Caught,
            Some("tea") => Self::TeaBreak,
            _ => Self::Level,
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Level => "target/playtest/level",
            Self::Stampede => "target/playtest/stampede",
            Self::Boss => "target/playtest/boss",
            Self::Lanterns => "target/playtest/lanterns",
            Self::Fireworks => "target/playtest/fireworks",
            Self::Suzu => "target/playtest/suzu",
            Self::Keep => "target/playtest/keep",
            Self::Vents => "target/playtest/vents",
            Self::Shogun => "target/playtest/shogun",
            Self::Endless => "target/playtest/endless",
            Self::Caught => "target/playtest/caught",
            Self::TeaBreak => "target/playtest/tea",
        }
    }

    fn chapter(self) -> Chapter {
        match self {
            Self::Lanterns | Self::Fireworks | Self::Suzu => Chapter::LanternNight,
            Self::Keep | Self::Vents | Self::Shogun => Chapter::SteamKeep,
            Self::Endless | Self::Caught => Chapter::EndlessDelivery,
            Self::Level | Self::Stampede | Self::Boss | Self::TeaBreak => Chapter::BambooRoad,
        }
    }

    fn landmark(self) -> Option<Thing> {
        match self {
            Self::Level
            | Self::Lanterns
            | Self::Keep
            | Self::Endless
            | Self::Caught
            | Self::TeaBreak => None,
            Self::Vents => Some(Thing::SteamVent),
            Self::Shogun => Some(Thing::ShogunFight),
            Self::Fireworks => Some(Thing::Firework),
            Self::Suzu => Some(Thing::SuzuFight),
            Self::Stampede => Some(Thing::Stampede),
            Self::Boss => Some(Thing::BigGramps),
        }
    }
}

#[derive(Resource)]
struct Film(Handle<Image>);

fn prepare(app: &mut App, scene: Scene) {
    if env::args().any(|arg| arg == "--fast") {
        app.add_plugins(GamePlugin::simulation).insert_resource(
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
                1.0 / 60.0,
            )),
        );
    } else {
        fs::create_dir_all(scene.folder()).expect("the target folder is writable");
        app.add_plugins(GamePlugin {
            presence: Presence::Hidden,
        })
        .insert_resource(PhotoTimer(Timer::from_seconds(
            PHOTO_EVERY_SECONDS,
            TimerMode::Repeating,
        )))
        .add_systems(PostStartup, load_film)
        .add_systems(Update, take_photo);
    }
    if let Some(seed) = env::args().find_map(|arg| arg.strip_prefix("--seed=").map(str::to_owned)) {
        app.insert_resource(ninja::game::RoadSeed(
            seed.parse().expect("--seed needs a positive integer"),
        ));
    }
}

fn main() -> AppExit {
    let scene = Scene::requested();
    let mut app = App::new();
    prepare(&mut app, scene);
    if let Some(code) = env::args().find_map(|arg| arg.strip_prefix("--lang=").map(str::to_owned)) {
        app.insert_resource(
            ninja::game::i18n::Language::from_code(&code).expect("use --lang=en or --lang=pl"),
        );
    }
    app.insert_resource(scene)
        .insert_resource(scene.chapter())
        .add_systems(
            Update,
            (
                press_on.run_if(in_state(Screen::Title).xor(in_state(Screen::Story))),
                skip_ahead.run_if(resource_changed::<Course>),
                play.run_if(in_state(Screen::Playing))
                    .run_if(not(resource_equals(Scene::Caught))),
                stroll
                    .run_if(in_state(Screen::Playing))
                    .run_if(resource_equals(Scene::Caught)),
            )
                .after(read_controls)
                .in_set(Step::Sense),
        )
        .add_systems(Update, give_up)
        .add_systems(Update, stop_at_scene_end.run_if(in_state(Screen::Playing)))
        .add_systems(
            PreUpdate,
            enjoy_tea
                .after(InputSystems)
                .run_if(in_state(Screen::Playing))
                .run_if(resource_equals(Scene::TeaBreak)),
        )
        .add_systems(Update, celebrate.run_if(in_state(Screen::Delivered)))
        .run()
}

fn load_film(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let film = images.add(Image::new_target_texture(
        1280,
        720,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands
        .entity(*camera)
        .insert(RenderTarget::Image(film.clone().into()));
    commands.insert_resource(Film(film));
}

fn press_on(time: Res<Time<Real>>, mut pressed_at: Local<f32>, mut controls: ResMut<Controls>) {
    let now = time.elapsed_secs();
    controls.confirm = now > TITLE_SECONDS && now - *pressed_at > PAGE_SECONDS;
    if controls.confirm {
        *pressed_at = now;
    }
}

fn skip_ahead(
    scene: Res<Scene>,
    course: Res<Course>,
    mut journey: ResMut<Journey>,
    mut player: Query<&mut Transform, With<Hero>>,
) {
    let Some(spot) = scene
        .landmark()
        .and_then(|landmark| stand_before(&course, landmark))
    else {
        return;
    };
    journey.checkpoint = spot;
    for mut transform in &mut player {
        transform.translation = spot.extend(transform.translation.z);
    }
}

fn stand_before(course: &Course, landmark: Thing) -> Option<Vec2> {
    let goal = position_of(course, landmark)?;
    course
        .placements
        .iter()
        .filter(|placement| placement.thing == Thing::NoodleStand && placement.at.x < goal.x)
        .map(|placement| placement.at + Vec2::Y * 4.0)
        .next_back()
}

fn enjoy_tea(
    time: Res<Time<Real>>,
    clock: Res<Time<Virtual>>,
    mut elapsed: Local<f32>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    let before = *elapsed;
    *elapsed += time.delta_secs().min(0.1);
    if (TEA_AFTER_SECONDS + 0.1..TEA_AFTER_SECONDS + TEA_SECONDS).contains(&before)
        && !clock.is_paused()
    {
        error!("the tea break did not pause the game");
        exit.write(AppExit::error());
        return;
    }
    let is_due = |moment: f32| before < moment && *elapsed >= moment;
    let standing_up = TEA_AFTER_SECONDS + TEA_SECONDS;
    keys.release(KeyCode::Escape);
    if is_due(TEA_AFTER_SECONDS) || is_due(standing_up) {
        keys.press(KeyCode::Escape);
    }
    if *elapsed < standing_up + AFTER_TEA_SECONDS {
        return;
    }
    if clock.is_paused() {
        error!("the bot never got up from the tea");
        exit.write(AppExit::error());
    } else {
        info!("the bot enjoyed the tea and ran on");
        exit.write(AppExit::Success);
    }
}

fn position_of(course: &Course, thing: Thing) -> Option<Vec2> {
    let placement = course
        .placements
        .iter()
        .find(|placement| placement.thing == thing)?;
    Some(placement.at)
}

fn stop_at_scene_end(
    scene: Res<Scene>,
    course: Res<Course>,
    journey: Res<Journey>,
    player: Single<&Transform, With<Hero>>,
    mut exit: MessageWriter<AppExit>,
) {
    let end = match *scene {
        Scene::Level => Thing::Stampede,
        Scene::Stampede => Thing::BigGramps,
        Scene::Lanterns => Thing::Firework,
        Scene::Fireworks => Thing::SuzuFight,
        Scene::Keep => Thing::SteamVent,
        Scene::Vents => Thing::ShogunFight,
        Scene::Endless if journey.distance > ENDLESS_ENOUGH => {
            info!("the bot ran {} metres", journey.metres());
            exit.write(AppExit::Success);
            return;
        }
        Scene::Boss
        | Scene::Suzu
        | Scene::Shogun
        | Scene::Endless
        | Scene::Caught
        | Scene::TeaBreak => return,
    };
    let is_done =
        position_of(&course, end).is_some_and(|spot| player.translation.x > spot.x - 900.0);
    if is_done {
        info!("the bot finished the scene with {} faints", journey.faints);
        exit.write(AppExit::Success);
    }
}

fn stroll(player: Single<&Transform, With<Hero>>, mut controls: ResMut<Controls>) {
    *controls = Controls {
        direction: if player.translation.x < 800.0 {
            1.0
        } else {
            0.0
        },
        ..default()
    };
}

fn play(
    solids: Res<Solids>,
    course: Res<Course>,
    player: Single<(&Hero, &Body, &Transform)>,
    crowd: Query<(&Foe, Option<&Hungry>, &Transform), With<Body>>,
    hazards: Query<(&Hazard, &Transform)>,
    fireworks: Query<(&Firework, &Transform)>,
    journey: Res<Journey>,
    mut controls: ResMut<Controls>,
) {
    let (hero, body, transform) = *player;
    let feet = transform.translation.truncate();
    let is_ahead = |x: f32, reach: f32| (0.0..reach).contains(&(x - feet.x));
    let next_thing = |wanted: Thing, reach: f32| {
        course.placements.iter().any(|placement| {
            placement.thing == wanted
                && is_ahead(placement.at.x, reach)
                && (placement.at.y - feet.y).abs() < 60.0
        })
    };
    let foe = crowd.iter().find(|(foe, _, place)| {
        let offset = place.translation.truncate() - feet;
        !foe.is_fed() && !foe.is_steadfast() && offset.x.abs() < 125.0 && offset.y.abs() < 90.0
    });
    let is_pit_ahead = !has_floor(&solids.0, feet + Vec2::X * 45.0);
    let wants_air_jump = !body.is_grounded
        && body.velocity.y < -120.0
        && !has_floor(&solids.0, feet + Vec2::X * 60.0);

    *controls = Controls {
        pause: controls.pause,
        direction: 1.0,
        is_jump_held: true,
        ..default()
    };
    controls.jump = (body.is_grounded
        && (is_pit_ahead || body.is_against_wall || next_thing(Thing::Sawhorse, 120.0)))
        || wants_air_jump
        || (body.is_against_wall && body.velocity.y < 0.0);
    controls.slide = body.is_grounded
        && (next_thing(Thing::HangingLog, 130.0) || next_thing(Thing::SwingingLog, 150.0));
    if let Some((_, _, place)) = foe
        && body.is_grounded
    {
        controls.direction = (place.translation.x - feet.x).signum();
        controls.slash = true;
    }
    let is_parcel_near = hazards.iter().any(|(hazard, place)| {
        let gap = place.translation.truncate() - feet - Vec2::Y * 40.0;
        hazard.size.x < 40.0 && hazard.size.x > 0.0 && gap.length() < 120.0
    });
    controls.slash |= is_parcel_near;
    let is_firework_due = fireworks.iter().any(|(firework, place)| {
        is_ahead(place.translation.x, 150.0)
            && !is_ahead(place.translation.x, 60.0)
            && firework.seconds_until_roar(journey.seconds) < 0.8
    });
    if is_firework_due && body.is_grounded {
        controls.direction = 0.0;
        controls.jump = false;
    }
    let boss = crowd.iter().find(|(foe, hungry, place)| {
        foe.is_steadfast()
            && (place.translation.x - feet.x).abs() < BOSS_SIGHT
            && !foe.is_fed()
            && hungry.is_none_or(|hungry| hungry.mood != Mood::Asleep)
    });
    if let Some((boss, hungry, place)) = boss {
        let offset = place.translation.truncate() - feet;
        let is_wave_near = hazards.iter().any(|(_, wave)| {
            let gap = wave.translation.truncate() - feet;
            gap.x.abs() < 120.0 && gap.y.abs() < 60.0
        });
        if boss.is_guarded {
            let fist = hazards
                .iter()
                .map(|(hazard, place)| (hazard.size.x, place.translation.truncate() - feet))
                .find(|(width, gap)| *width > 100.0 && gap.x.abs() < 230.0);
            let is_fist_above = fist.is_some_and(|(_, gap)| gap.y > 160.0);
            let is_fist_overhead = hazards.iter().any(|(_, place)| {
                let gap = place.translation.truncate() - feet;
                gap.x.abs() < 150.0 && (180.0..380.0).contains(&gap.y)
            });
            controls.direction = if is_fist_overhead && offset.x < 480.0 {
                -1.0
            } else {
                (offset.x - GUARD_DISTANCE).signum()
            };
            controls.jump = body.is_grounded && (fist.is_some() && !is_fist_above || is_wave_near)
                || !body.is_grounded && fist.is_some() && body.velocity.y < 100.0;
            controls.slash = is_parcel_near;
            return;
        }
        let is_open = !boss.is_harmful
            && hungry.is_none_or(|hungry| {
                matches!(
                    hungry.mood,
                    Mood::Chase | Mood::Dizzy { .. } | Mood::Recover { .. }
                )
            });
        face_boss(&mut controls, is_open, offset);
        controls.jump = !body.is_grounded && body.velocity.y < 0.0 && boss.is_harmful
            || body.is_grounded && is_wave_near
            || body.is_grounded && boss.is_harmful && offset.x.abs() < BOSS_REACH;
    }
    controls.throw = hero.has_chopsticks
        && crowd
            .iter()
            .any(|(_, _, place)| is_ahead(place.translation.x, 420.0));
}

fn face_boss(controls: &mut Controls, is_open: bool, offset: Vec2) {
    let toward = offset.x.signum();
    controls.direction = if is_open && offset.x.abs() < 85.0 {
        0.0
    } else if is_open {
        toward
    } else {
        -toward
    };
    controls.slash = is_open && offset.x.abs() < 110.0;
}

fn has_floor(solids: &[Solid], feet: Vec2) -> bool {
    solids.iter().any(|solid| {
        let is_below = solid.area.max.y <= feet.y + 4.0 || solid.kind == SolidKind::Block;
        (solid.area.min.x..solid.area.max.x).contains(&feet.x) && is_below
    })
}

fn take_photo(
    mut commands: Commands,
    film: Res<Film>,
    scene: Res<Scene>,
    time: Res<Time<Real>>,
    mut timer: ResMut<PhotoTimer>,
    mut index: Local<u32>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        let path = format!("{}/{:02}.png", scene.folder(), *index);
        *index += 1;
        commands
            .spawn(Screenshot::image(film.0.clone()))
            .observe(save_to_disk(path));
    }
}

fn celebrate(
    mut commands: Commands,
    film: Option<Res<Film>>,
    scene: Res<Scene>,
    journey: Res<Journey>,
    time: Res<Time<Real>>,
    mut waited: Local<f32>,
    mut exit: MessageWriter<AppExit>,
) {
    if *scene == Scene::Endless {
        error!(
            "caught after {} m, before the Endless Run target",
            journey.metres()
        );
        exit.write(AppExit::error());
        return;
    }
    let before = *waited;
    *waited += time.delta_secs().min(0.1);
    if before < 0.5
        && *waited >= 0.5
        && let Some(film) = film
    {
        let path = format!("{}/results.png", scene.folder());
        commands
            .spawn(Screenshot::image(film.0.clone()))
            .observe(save_to_disk(path));
    }
    if *waited > RESULTS_SECONDS {
        if *scene == Scene::Caught {
            info!("the crowd caught the bot at {} m", journey.metres());
        } else {
            info!(
                "the bot delivered the soup after {:.0} seconds with {} faints",
                journey.seconds, journey.faints
            );
        }
        exit.write(AppExit::Success);
    }
}

fn give_up(
    time: Res<Time<Virtual>>,
    player: Query<&Transform, With<Hero>>,
    mut exit: MessageWriter<AppExit>,
) {
    if time.elapsed_secs() > PATIENCE_SECONDS {
        error!(
            "the bot got stuck at {:?}",
            player.iter().next().map(|place| place.translation)
        );
        exit.write(AppExit::error());
    }
}
