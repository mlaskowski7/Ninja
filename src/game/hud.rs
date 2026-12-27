use bevy::prelude::*;

use super::camera::{Gaze, VIEW_HEIGHT, half_view};
use super::chapter::Chapter;
use super::gallery::Gallery;
use super::hero::{Hero, MAX_ONIGIRI};
use super::pickups::Journey;
use super::text::label;
use super::{Screen, Step};

const HUD_DEPTH: f32 = 90.0;

#[derive(Component, Debug)]
struct Hud;

#[derive(Component, Debug)]
struct Onigiri(u8);

#[derive(Component, Debug)]
struct FishCakeCount;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Playing), spawn_hud)
        .add_systems(
            Update,
            (pin_hud, show_onigiri, show_fish_cake)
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
                gallery.items.fish_cake.sprite(),
                Transform::from_xyz(42.0, -88.0, 0.0),
            ));
            hud.spawn((FishCakeCount, label("", 25.0, vec3(172.0, -88.0, 0.0))));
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
    chapter: Res<Chapter>,
    journey: Res<Journey>,
    mut count: Single<&mut Text2d, With<FishCakeCount>>,
) {
    let words = if *chapter == Chapter::EndlessDelivery {
        format!("{} points", journey.score())
    } else {
        format!(
            "Fish cakes {}/{}",
            journey.fish_cake, journey.fish_cake_total
        )
    };
    if count.0 != words {
        count.0 = words;
    }
}
