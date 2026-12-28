use bevy::prelude::*;

use super::camera::{VIEW_HEIGHT, half_view};
use super::chapter::Chapter;
use super::course::{Course, Thing};
use super::gallery::Gallery;
use super::hero::{Hero, MAX_ONIGIRI};
use super::i18n::{Language, phrase};
use super::pickups::Journey;
use super::save::Save;
use super::text::label;
use super::{Screen, Step};

const HUD_DEPTH: f32 = 90.0;

#[derive(Component, Debug)]
struct Hud;

#[derive(Component)]
struct Route;

#[derive(Component)]
struct Tracker(f32);

#[derive(Component)]
struct RunStats;

const TRACK: f32 = 200.0;
const GOLD: Color = Color::srgb(1.0, 0.77, 0.24);

#[derive(Component, Debug)]
struct Onigiri(u8);

#[derive(Component, Debug)]
struct FishCakeCount;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(Screen::Playing),
        (spawn_hud, spawn_route.after(super::stage::build_stage)),
    )
    .add_systems(
        Update,
        (
            pin_hud.after(super::camera::aim_camera),
            show_onigiri,
            show_fish_cake,
            track_hero,
            show_run,
        )
            .in_set(Step::Show)
            .run_if(in_state(Screen::Playing)),
    );
}

fn spawn_hud(mut commands: Commands, gallery: Res<Gallery>) {
    commands
        .spawn((
            Hud,
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|hud| {
            hud.spawn((
                gallery.items.hud.sprite(),
                Transform::from_xyz(140.0, -66.0, -0.5),
            ));
            for index in 0..MAX_ONIGIRI {
                let x = 54.0 + f32::from(index) * 43.0;
                hud.spawn((
                    Onigiri(index),
                    gallery.items.onigiri.sprite(),
                    Transform::from_xyz(x, -45.0, 0.0),
                ));
            }
            hud.spawn((
                gallery.items.fish_cake.sprite(),
                Transform::from_xyz(53.0, -88.0, 0.0),
            ));
            hud.spawn((FishCakeCount, label("", 20.0, vec3(158.0, -88.0, 0.0))));
        });
}

fn pin_hud(
    camera: Single<&Transform, (With<Camera2d>, Without<Hud>, Without<Route>)>,
    projection: Single<&Projection>,
    mut hud: Single<&mut Transform, With<Hud>>,
    mut route: Single<&mut Transform, (With<Route>, Without<Hud>)>,
) {
    let half = half_view(&projection);
    route.translation = vec3(
        camera.translation.x + half.x - 140.0,
        camera.translation.y + VIEW_HEIGHT / 2.0 - 66.0,
        HUD_DEPTH,
    );
    hud.translation = vec3(
        camera.translation.x - half.x,
        camera.translation.y + VIEW_HEIGHT / 2.0,
        HUD_DEPTH,
    );
}

fn show_onigiri(
    gallery: Res<Gallery>,
    hero: Single<&Hero, Changed<Hero>>,
    mut icons: Query<(&Onigiri, &mut Sprite)>,
) {
    for (icon, mut sprite) in &mut icons {
        let picture = if icon.0 < hero.onigiri {
            &gallery.items.onigiri
        } else {
            &gallery.items.onigiri_eaten
        };
        if sprite.image != *picture.image() {
            sprite.image = picture.image().clone();
        }
    }
}

fn show_fish_cake(
    language: Res<Language>,
    chapter: Res<Chapter>,
    journey: Res<Journey>,
    mut count: Single<&mut Text2d, With<FishCakeCount>>,
) {
    let words = if *chapter == Chapter::EndlessDelivery {
        language.points(journey.score())
    } else {
        format!(
            "{} {}/{}",
            language.text(phrase("Fish cakes", "Spiralki")),
            journey.fish_cake,
            journey.fish_cake_total
        )
    };
    if count.0 != words {
        count.0 = words;
    }
}

fn spawn_route(
    mut commands: Commands,
    gallery: Res<Gallery>,
    chapter: Res<Chapter>,
    course: Res<Course>,
    save: Res<Save>,
    language: Res<Language>,
) {
    commands
        .spawn((
            Route,
            gallery.items.hud.sprite(),
            Transform::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|panel| {
            if *chapter == Chapter::EndlessDelivery {
                panel.spawn((RunStats, label("", 21.0, vec3(0.0, 18.0, 0.2))));
                let record = if save.best_run == 0 {
                    language
                        .text(phrase("First run", "Pierwszy bieg"))
                        .to_owned()
                } else {
                    language.best_score(save.best_run)
                };
                panel.spawn(label(record, 20.0, vec3(0.0, -18.0, 0.2)));
            } else {
                panel.spawn(label(chapter.title(*language), 20.0, vec3(0.0, 19.0, 0.2)));
                draw_track(panel, &gallery, &course);
            }
        });
}

fn track_x(x: f32, finish: f32) -> f32 {
    ((x / finish).clamp(0.0, 1.0) - 0.5) * TRACK
}

fn draw_track(panel: &mut ChildSpawnerCommands, gallery: &Gallery, course: &Course) {
    let finish = course
        .placements
        .iter()
        .find(|it| it.thing == Thing::Finish)
        .map_or(course.length(), |it| it.at.x);
    panel.spawn((
        Sprite::from_color(GOLD, vec2(TRACK, 3.0)),
        Transform::from_xyz(0.0, -19.0, 0.1),
    ));
    for stop in &course.placements {
        if matches!(stop.thing, Thing::NoodleStand | Thing::Finish) {
            let size = if stop.thing == Thing::Finish {
                13.0
            } else {
                8.0
            };
            panel.spawn((
                Sprite::from_color(GOLD, Vec2::splat(size)),
                Transform::from_xyz(track_x(stop.at.x, finish), -19.0, 0.2)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
            ));
        }
    }
    panel
        .spawn((
            Tracker(finish),
            gallery.hero.head.sprite_shrunk(3.0),
            Transform::from_xyz(0.0, -19.0, 0.3),
        ))
        .with_child((
            gallery.hero.eyes_open.sprite_shrunk(3.0),
            Transform::from_xyz(5.3, -0.7, 0.1),
        ));
}

fn track_hero(
    player: Single<&Transform, With<Hero>>,
    tracker: Single<(&Tracker, &mut Transform), Without<Hero>>,
) {
    let (end, mut place) = tracker.into_inner();
    place.translation.x = track_x(player.translation.x, end.0);
}

fn show_run(
    language: Res<Language>,
    journey: Res<Journey>,
    mut stats: Single<&mut Text2d, With<RunStats>>,
) {
    let words = match *language {
        Language::English => format!("{} m    {} fed", journey.metres(), journey.fed),
        Language::Polish => format!("{} m    Goście: {}", journey.metres(), journey.fed),
    };
    if stats.0 != words {
        stats.0 = words;
    }
}
