use bevy::prelude::*;

use super::camera::Gaze;
use super::chapter::Chapter;
use super::controls::{Controls, Deed};
use super::gallery::Gallery;
use super::keycaps::cursor_spot;
use super::pickups::Journey;
use super::sound::Sound;
use super::story::Tale;
use super::text::label;
use super::{Screen, Step};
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
        .add_systems(OnEnter(Screen::Delivered), show_results)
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

fn show_title(mut commands: Commands, gallery: Res<Gallery>) {
    hang_boards(&mut commands, &gallery);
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
        label(
            "Pick a chapter, then press Space or click",
            30.0,
            vec3(0.0, -158.0, CARD_DEPTH),
        ),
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

fn show_results(
    mut commands: Commands,
    chapter: Res<Chapter>,
    journey: Res<Journey>,
    gaze: Res<Gaze>,
) {
    let minutes = (journey.seconds / 60.0) as u32;
    let seconds = journey.seconds as u32 % 60;
    let summary = format!(
        "Delivered!\n\nFish cakes  {} / {}\nTime  {minutes}:{seconds:02}\nFaints  {}\n\n{}",
        journey.fish_cake,
        journey.fish_cake_total,
        journey.faints,
        if chapter.next().is_some() {
            "Space or click for the next chapter"
        } else {
            "The End. Thank you for playing!"
        }
    );
    commands.spawn((
        label(summary, 44.0, gaze.0.extend(CARD_DEPTH)),
        DespawnOnExit(Screen::Delivered),
    ));
}

fn hang_boards(commands: &mut Commands, gallery: &Gallery) {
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
            .with_child(label(chapter.title(), 25.0, vec3(0.0, 36.0, 0.1)));
    }
}

fn choose_chapter(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    view: Single<(&Projection, &Transform), With<Camera2d>>,
    boards: Query<(&Board, &Transform)>,
    mut chapter: ResMut<Chapter>,
) {
    let wanted = if keys.any_just_pressed(Deed::Right.keys()) {
        chapter.next()
    } else if keys.any_just_pressed(Deed::Left.keys()) {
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
        *tale = Tale::opening(*chapter);
        screen.set(Screen::Story);
    }
}

fn carry_on(
    controls: Res<Controls>,
    mut chapter: ResMut<Chapter>,
    mut tale: ResMut<Tale>,
    mut screen: ResMut<NextState<Screen>>,
    mut sounds: MessageWriter<Sound>,
) {
    if !controls.confirm {
        return;
    }
    sounds.write(Sound::Confirm);
    if let Some(next) = chapter.next() {
        *chapter = next;
        *tale = Tale::opening(next);
        screen.set(Screen::Story);
    } else {
        screen.set(Screen::Title);
    }
}

fn float(time: Res<Time>, mut cards: Query<(&Floating, &mut Transform)>) {
    for (floating, mut transform) in &mut cards {
        transform.translation.y =
            floating.rest + (time.elapsed_secs() * 2.2 + floating.phase).sin() * 7.0;
    }
}
