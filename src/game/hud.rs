use bevy::prelude::*;

use super::camera::{Gaze, VIEW_HEIGHT, half_view};
use super::controls::Controls;
use super::gallery::Gallery;
use super::mochi::{MAX_ONIGIRI, Mochi};
use super::pickups::Journey;
use super::text::label;
use super::{Screen, Step};

const HUD_DEPTH: f32 = 90.0;

#[derive(Component, Debug)]
struct Hud;

#[derive(Component, Debug)]
struct Onigiri(u8);

#[derive(Component, Debug)]
struct NarutoCount;

#[derive(Component, Debug)]
struct PauseCard;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Playing), spawn_hud)
        .add_systems(OnExit(Screen::Playing), resume)
        .add_systems(
            Update,
            (toggle_pause, pin_hud, show_onigiri, show_naruto)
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
            for index in 0..MAX_ONIGIRI {
                let x = 42.0 + f32::from(index) * 44.0;
                hud.spawn((
                    Onigiri(index),
                    gallery.items.onigiri.sprite(),
                    Transform::from_xyz(x, -40.0, 0.0),
                ));
            }
            hud.spawn((
                gallery.items.naruto.sprite(),
                Transform::from_xyz(42.0, -88.0, 0.0),
            ));
            hud.spawn((NarutoCount, label("0", 27.0, vec3(96.0, -88.0, 0.0))));
        });
}

fn pin_hud(
    gaze: Res<Gaze>,
    projection: Single<&Projection>,
    mut hud: Single<&mut Transform, With<Hud>>,
) {
    let half = half_view(&projection);
    hud.translation = vec3(gaze.0.x - half.x, gaze.0.y + VIEW_HEIGHT / 2.0, HUD_DEPTH);
}

fn show_onigiri(
    gallery: Res<Gallery>,
    mochi: Single<&Mochi, Changed<Mochi>>,
    mut icons: Query<(&Onigiri, &mut Sprite)>,
) {
    for (icon, mut sprite) in &mut icons {
        let picture = if icon.0 < mochi.onigiri {
            &gallery.items.onigiri
        } else {
            &gallery.items.onigiri_eaten
        };
        if sprite.image != *picture.image() {
            sprite.image = picture.image().clone();
        }
    }
}

fn show_naruto(journey: Res<Journey>, mut count: Single<&mut Text2d, With<NarutoCount>>) {
    let words = journey.naruto.to_string();
    if count.0 != words {
        count.0 = words;
    }
}

fn toggle_pause(
    mut commands: Commands,
    controls: Res<Controls>,
    gaze: Res<Gaze>,
    mut clock: ResMut<Time<Virtual>>,
    card: Query<Entity, With<PauseCard>>,
) {
    if !controls.pause {
        return;
    }
    if clock.is_paused() {
        clock.unpause();
        for entity in &card {
            commands.entity(entity).despawn();
        }
    } else {
        clock.pause();
        commands
            .spawn((
                PauseCard,
                Sprite::from_color(
                    Color::srgba(0.16, 0.1, 0.24, 0.6),
                    vec2(4000.0, VIEW_HEIGHT * 1.5),
                ),
                Transform::from_translation(gaze.0.extend(95.0)),
                DespawnOnExit(Screen::Playing),
            ))
            .with_child(label("Tea break\n\nEsc to carry on", 48.0, Vec3::Z));
    }
}

fn resume(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}
