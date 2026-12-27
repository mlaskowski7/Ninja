use std::fs;

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use ninja::game::body::{Body, Solid, SolidKind, Solids};
use ninja::game::controls::{Controls, read_controls};
use ninja::game::course::{Course, Thing};
use ninja::game::hungry::Hungry;
use ninja::game::mochi::Mochi;
use ninja::game::{GamePlugin, Presence, Screen, Step};

const PHOTO_FOLDER: &str = "target/playtest";
const PHOTO_EVERY_SECONDS: f32 = 1.7;
const TITLE_SECONDS: f32 = 2.0;
const RESULTS_SECONDS: f32 = 1.5;
const PATIENCE_SECONDS: f32 = 90.0;

#[derive(Resource)]
struct PhotoTimer(Timer);

#[derive(Resource)]
struct Film(Handle<Image>);

fn main() -> AppExit {
    fs::create_dir_all(PHOTO_FOLDER).expect("the target folder is writable");
    App::new()
        .add_plugins(GamePlugin {
            presence: Presence::Hidden,
        })
        .insert_resource(PhotoTimer(Timer::from_seconds(
            PHOTO_EVERY_SECONDS,
            TimerMode::Repeating,
        )))
        .add_systems(
            Update,
            (
                start_game.run_if(in_state(Screen::Title)),
                play.run_if(in_state(Screen::Playing)),
            )
                .after(read_controls)
                .in_set(Step::Sense),
        )
        .add_systems(PostStartup, load_film)
        .add_systems(Update, (take_photo, give_up))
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

fn start_game(time: Res<Time<Real>>, mut controls: ResMut<Controls>) {
    controls.confirm = time.elapsed_secs() > TITLE_SECONDS;
}

fn play(
    solids: Res<Solids>,
    course: Res<Course>,
    player: Single<(&Mochi, &Body, &Transform)>,
    crowd: Query<(&Hungry, &Transform)>,
    mut controls: ResMut<Controls>,
) {
    let (mochi, body, transform) = *player;
    let feet = transform.translation.truncate();
    let is_ahead = |x: f32, reach: f32| (0.0..reach).contains(&(x - feet.x));
    let next_thing = |wanted: Thing, reach: f32| {
        course.placements.iter().any(|placement| {
            placement.thing == wanted
                && is_ahead(placement.at.x, reach)
                && (placement.at.y - feet.y).abs() < 60.0
        })
    };
    let foe = crowd.iter().find(|(hungry, place)| {
        let offset = place.translation.truncate() - feet;
        !hungry.is_fed() && offset.x.abs() < 125.0 && offset.y.abs() < 90.0
    });
    let is_pit_ahead = !has_floor(&solids.0, feet + Vec2::X * 45.0);
    let wants_air_jump = !body.is_grounded
        && body.velocity.y < -120.0
        && !has_floor(&solids.0, feet + Vec2::X * 60.0);

    *controls = Controls {
        direction: 1.0,
        is_jump_held: true,
        ..default()
    };
    controls.jump = (body.is_grounded
        && (is_pit_ahead || body.is_against_wall || next_thing(Thing::Sawhorse, 120.0)))
        || wants_air_jump
        || (body.is_against_wall && body.velocity.y < 0.0);
    controls.slide = body.is_grounded && next_thing(Thing::HangingLog, 130.0);
    if let Some((_, place)) = foe
        && body.is_grounded
    {
        controls.direction = (place.translation.x - feet.x).signum();
        controls.slash = true;
    }
    controls.throw = mochi.has_chopsticks
        && crowd
            .iter()
            .any(|(_, place)| is_ahead(place.translation.x, 420.0));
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
    time: Res<Time<Real>>,
    mut timer: ResMut<PhotoTimer>,
    mut index: Local<u32>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        let path = format!("{PHOTO_FOLDER}/{:02}.png", *index);
        *index += 1;
        commands
            .spawn(Screenshot::image(film.0.clone()))
            .observe(save_to_disk(path));
    }
}

fn celebrate(
    mut commands: Commands,
    film: Res<Film>,
    time: Res<Time<Real>>,
    mut waited: Local<f32>,
    mut exit: MessageWriter<AppExit>,
) {
    let before = *waited;
    *waited += time.delta_secs();
    if before < 0.5 && *waited >= 0.5 {
        let path = format!("{PHOTO_FOLDER}/results.png");
        commands
            .spawn(Screenshot::image(film.0.clone()))
            .observe(save_to_disk(path));
    }
    if *waited > RESULTS_SECONDS {
        info!(
            "the bot delivered the soup after {:.0} seconds",
            time.elapsed_secs()
        );
        exit.write(AppExit::Success);
    }
}

fn give_up(
    time: Res<Time<Real>>,
    player: Query<&Transform, With<Mochi>>,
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
