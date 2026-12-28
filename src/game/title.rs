use bevy::prelude::*;

use super::chapter::Chapter;
use super::controls::{Controls, Prompt};
use super::gallery::Gallery;
use super::keycaps::cursor_spot;
use super::save::Save;
use super::sound::Sound;
use super::story::Tale;
use super::text::label;
use super::{Screen, Step, results};
use crate::art::Villager;

const CARD_DEPTH: f32 = 82.0;
const BOARD_SPACING: f32 = 300.0;
const BOARD_RISE: f32 = -92.0;
const BOARD_SIZE: Vec2 = vec2(290.0, 100.0);
const DIMMED: Color = Color::srgb(0.6, 0.55, 0.65);

#[derive(Component, Debug)]
struct Board(Chapter);

#[derive(Component, Debug)]
struct Floating {
    rest: f32,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Title), show_title)
        .add_systems(OnEnter(Screen::Delivered), results::show)
        .add_systems(
            Update,
            (
                (choose_chapter, light_boards, set_off)
                    .chain()
                    .run_if(in_state(Screen::Title)),
                carry_on.run_if(in_state(Screen::Delivered)),
                float,
            )
                .in_set(Step::Show),
        );
}

fn show_title(mut commands: Commands, gallery: Res<Gallery>, save: Res<Save>) {
    hang_boards(&mut commands, &gallery, &save);
    let scoped = DespawnOnExit(Screen::Title);
    for (index, letter) in ["N", "I", "N", "J", "A"].into_iter().enumerate() {
        let offset = index as f32 - 2.0;
        commands.spawn((
            Floating {
                rest: 345.0,
                phase: index as f32 * 0.6,
            },
            label(letter, 170.0, vec3(offset * 118.0, 345.0, CARD_DEPTH)),
            scoped.clone(),
        ));
    }
    commands.spawn((
        label(
            "The Case of the Stolen Soup",
            34.0,
            vec3(0.0, 212.0, CARD_DEPTH),
        ),
        scoped.clone(),
    ));
    commands.spawn((
        Floating {
            rest: -158.0,
            phase: 0.0,
        },
        Prompt(
            "A / D to choose     Space or click to play",
            "Stick or D-pad to choose     Bottom button to play",
        ),
        label("", 30.0, vec3(0.0, -158.0, CARD_DEPTH)),
        scoped.clone(),
    ));
    let heads = [
        (gallery.hero.head.sprite(), 0.0, 1.9),
        (
            gallery.hungry(Villager::Grandpa).head.sprite(),
            -300.0,
            1.25,
        ),
        (gallery.hungry(Villager::Granny).head.sprite(), 300.0, 1.25),
    ];
    for (index, (mut sprite, x, size)) in heads.into_iter().enumerate() {
        sprite.flip_x = x > 0.0;
        let mut head = commands.spawn((
            Floating {
                rest: 92.0,
                phase: index as f32 * 1.7,
            },
            sprite,
            Transform::from_xyz(x, 92.0, CARD_DEPTH).with_scale(Vec3::splat(size)),
            scoped.clone(),
        ));
        if index == 0 {
            head.with_child((
                gallery.hero.eyes_open.sprite(),
                Transform::from_xyz(16.0, -2.0, 0.1),
            ));
        }
    }
}

fn hang_boards(commands: &mut Commands, gallery: &Gallery, save: &Save) {
    let middle = (Chapter::ALL.len() as f32 - 1.0) / 2.0;
    for (index, chapter) in Chapter::ALL.into_iter().enumerate() {
        let x = (index as f32 - middle) * BOARD_SPACING;
        commands
            .spawn((
                Board(chapter),
                gallery.items.sign.sprite(),
                Transform::from_xyz(x, BOARD_RISE, CARD_DEPTH),
                DespawnOnExit(Screen::Title),
            ))
            .with_children(|board| {
                board.spawn(label(chapter.title(), 25.0, vec3(0.0, 47.0, 0.1)));
                board.spawn(label(boast(chapter, save), 18.0, vec3(0.0, 18.0, 0.1)));
                if let Some(best) = save.best(chapter).and_then(|best| best.fastest) {
                    let time = format!("Best {}", results::clock(best));
                    board.spawn(label(time, 18.0, vec3(0.0, -37.0, 0.1)));
                }
            });
    }
}

fn boast(chapter: Chapter, save: &Save) -> String {
    match (chapter, save.best(chapter)) {
        (Chapter::EndlessDelivery, _) if save.best_run > 0 => {
            format!("Best {} points", save.best_run)
        }
        (Chapter::EndlessDelivery, _) => "How far can you get?".to_owned(),
        (_, Some(best)) => format!("Medals {}/3   Cakes {}", best.medals, best.fish_cake),
        (_, None) => "Not delivered yet".to_owned(),
    }
}

fn choose_chapter(
    controls: Res<Controls>,
    mut previous: Local<f32>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    view: Single<(&Projection, &Transform), With<Camera2d>>,
    boards: Query<(&Board, &Transform)>,
    mut chapter: ResMut<Chapter>,
) {
    let pressed = controls.direction != *previous;
    *previous = controls.direction;
    let wanted = if pressed && controls.direction > 0.0 {
        chapter.next()
    } else if pressed && controls.direction < 0.0 {
        chapter.previous()
    } else if mouse.just_pressed(MouseButton::Left) {
        let (projection, camera) = *view;
        cursor_spot(&window, projection, camera).and_then(|spot| {
            let clicked = boards.iter().find(|(_, place)| {
                let middle = place.translation.truncate() + Vec2::Y * 36.0;
                Rect::from_center_size(middle, BOARD_SIZE).contains(spot)
            });
            clicked.map(|(board, _)| board.0)
        })
    } else {
        None
    };
    if let Some(wanted) = wanted {
        chapter.set_if_neq(wanted);
    }
}

fn light_boards(chapter: Res<Chapter>, mut boards: Query<(&Board, &mut Sprite, &mut Transform)>) {
    for (board, mut sprite, mut transform) in &mut boards {
        let is_chosen = board.0 == *chapter;
        sprite.color = if is_chosen { Color::WHITE } else { DIMMED };
        transform.scale = Vec3::splat(if is_chosen { 1.12 } else { 0.92 });
    }
}

fn set_off(
    controls: Res<Controls>,
    chapter: Res<Chapter>,
    mut tale: ResMut<Tale>,
    mut screen: ResMut<NextState<Screen>>,
    mut sounds: MessageWriter<Sound>,
) {
    if controls.confirm {
        sounds.write(Sound::Confirm);
        depart(*chapter, &mut tale, &mut screen);
    }
}

fn depart(chapter: Chapter, tale: &mut Tale, screen: &mut NextState<Screen>) {
    if chapter.opening().is_empty() {
        screen.set(Screen::Playing);
    } else {
        *tale = Tale::opening(chapter);
        screen.set(Screen::Story);
    }
}

fn carry_on(
    mut road: ResMut<super::endless::Road>,
    controls: Res<Controls>,
    mut chapter: ResMut<Chapter>,
    mut tale: ResMut<Tale>,
    mut screen: ResMut<NextState<Screen>>,
    mut sounds: MessageWriter<Sound>,
) {
    if controls.quit {
        screen.set(Screen::Title);
        return;
    }
    if controls.slash {
        if *chapter == Chapter::EndlessDelivery {
            road.repeat();
        }
        sounds.write(Sound::Confirm);
        screen.set(Screen::Playing);
        return;
    }
    if !controls.confirm {
        return;
    }
    sounds.write(Sound::Confirm);
    if *chapter == Chapter::EndlessDelivery {
        screen.set(Screen::Playing);
    } else if let Some(sequel) = chapter.sequel() {
        *chapter = sequel;
        depart(sequel, &mut tale, &mut screen);
    } else {
        *chapter = Chapter::EndlessDelivery;
        screen.set(Screen::Title);
    }
}

fn float(time: Res<Time>, mut cards: Query<(&Floating, &mut Transform)>) {
    for (floating, mut transform) in &mut cards {
        transform.translation.y =
            floating.rest + (time.elapsed_secs() * 2.2 + floating.phase).sin() * 7.0;
    }
}
