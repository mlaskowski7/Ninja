use bevy::prelude::*;

use super::camera::Gaze;
use super::controls::Controls;
use super::gallery::Gallery;
use super::sound::Sound;
use super::text::{handwriting, label};
use super::{Screen, Step};
use crate::art::Villager;

const PANEL_DROP: f32 = -235.0;
const PANEL_DEPTH: f32 = 85.0;
const LETTERS_PER_SECOND: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Speaker {
    Narrator,
    Mochi,
    Auntie,
    BigGramps,
}

impl Speaker {
    fn name(self) -> &'static str {
        match self {
            Self::Narrator => "",
            Self::Mochi => "Mochi",
            Self::Auntie => "Auntie Miso",
            Self::BigGramps => "Big Gramps",
        }
    }
}

type Line = (Speaker, &'static str);

const PROLOGUE: &[Line] = &[
    (
        Speaker::Narrator,
        "For 400 years the village of Nabe has kept one pot of soup\nsimmering: the Eternal Broth.",
    ),
    (
        Speaker::Narrator,
        "It is so good that even the dead get up once a year for a bowl.\nThen they go politely back to bed.",
    ),
    (
        Speaker::Auntie,
        "MOCHI! Somebody stole the pot! The dead are up,\nthe soup is gone, and there is a QUEUE!",
    ),
    (Speaker::Mochi, "Could we offer them a salad?"),
    (
        Speaker::Auntie,
        "They tried the salad. They are angrier now.",
    ),
    (
        Speaker::Auntie,
        "You are the only ninja I have left. Follow the drips,\nbring back my soup, and for once in your life be on time!",
    ),
    (
        Speaker::Mochi,
        "I will be there in five minutes.\n(It is never five minutes.)",
    ),
];

const EPILOGUE: &[Line] = &[
    (
        Speaker::BigGramps,
        "Ahh. First in the queue since 1626, and finally a snack.",
    ),
    (Speaker::Mochi, "Did you see who took the soup?"),
    (
        Speaker::BigGramps,
        "A courier. Very quick, very shiny shoes. Shouted \"Express\ndelivery!\" and ran off towards the lanterns.",
    ),
    (
        Speaker::Mochi,
        "Express delivery? Oh no. That is my sister.",
    ),
    (Speaker::Narrator, "To be continued in Lantern Night..."),
];

#[derive(Resource, Debug)]
pub struct Tale {
    lines: &'static [Line],
    page: usize,
    letters: f32,
    next: Screen,
}

impl Default for Tale {
    fn default() -> Self {
        Self {
            lines: PROLOGUE,
            page: 0,
            letters: 0.0,
            next: Screen::Playing,
        }
    }
}

impl Tale {
    pub fn epilogue() -> Self {
        Self {
            lines: EPILOGUE,
            next: Screen::Delivered,
            ..Self::default()
        }
    }

    fn line(&self) -> Line {
        self.lines[self.page.min(self.lines.len() - 1)]
    }

    fn is_written_out(&self) -> bool {
        self.letters as usize >= self.line().1.chars().count()
    }

    fn turn_page(&mut self) -> Page {
        if !self.is_written_out() {
            self.letters = f32::MAX;
            return Page::Same;
        }
        self.page += 1;
        self.letters = 0.0;
        if self.page < self.lines.len() {
            Page::Next
        } else {
            Page::Closed
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Same,
    Next,
    Closed,
}

#[derive(Component, Debug)]
struct Card;

#[derive(Component, Debug)]
struct Words;

pub fn plugin(app: &mut App) {
    app.init_resource::<Tale>()
        .add_systems(OnEnter(Screen::Title), open_prologue)
        .add_systems(OnEnter(Screen::Story), show_card)
        .add_systems(
            Update,
            (leaf_through, write_letters)
                .chain()
                .in_set(Step::Show)
                .run_if(in_state(Screen::Story)),
        );
}

fn open_prologue(mut tale: ResMut<Tale>) {
    *tale = Tale::default();
}

fn show_card(mut commands: Commands, gallery: Res<Gallery>, gaze: Res<Gaze>, tale: Res<Tale>) {
    let (speaker, _) = tale.line();
    let is_narrated = speaker == Speaker::Narrator;
    let text_left = if is_narrated { -460.0 } else { -300.0 };
    let text_top = if is_narrated { 45.0 } else { 22.0 };
    commands
        .spawn((
            Card,
            gallery.items.panel.sprite(),
            Transform::from_translation((gaze.0 + Vec2::Y * PANEL_DROP).extend(PANEL_DEPTH)),
            DespawnOnExit(Screen::Story),
        ))
        .with_children(|card| {
            card.spawn((Words, handwriting("", 27.0, vec3(text_left, text_top, 1.0))));
            card.spawn(label("Space or click", 20.0, vec3(430.0, -100.0, 1.0)));
            if !is_narrated {
                card.spawn(handwriting(
                    speaker.name(),
                    30.0,
                    vec3(text_left, 74.0, 1.0),
                ));
                spawn_portrait(card, &gallery, speaker);
            }
        });
}

fn spawn_portrait(card: &mut ChildSpawnerCommands, gallery: &Gallery, speaker: Speaker) {
    let gramps = Villager::BigGramps;
    let face = match speaker {
        Speaker::Narrator => return,
        Speaker::Mochi => gallery.mochi.head.sprite(),
        Speaker::Auntie => gallery.items.auntie.sprite(),
        Speaker::BigGramps => gallery
            .hungry(gramps)
            .fed_head
            .sprite_shrunk(gramps.magnification()),
    };
    let mut portrait = card.spawn((
        face,
        Transform::from_xyz(-405.0, 8.0, 1.0).with_scale(Vec3::splat(1.75)),
    ));
    if speaker == Speaker::Mochi {
        portrait.with_child((
            gallery.mochi.eyes_open.sprite(),
            Transform::from_xyz(16.0, -2.0, 0.1),
        ));
    }
}

fn leaf_through(
    mut commands: Commands,
    controls: Res<Controls>,
    gallery: Res<Gallery>,
    gaze: Res<Gaze>,
    mut tale: ResMut<Tale>,
    card: Single<Entity, With<Card>>,
    mut screen: ResMut<NextState<Screen>>,
    mut sounds: MessageWriter<Sound>,
) {
    if !controls.confirm {
        return;
    }
    match tale.turn_page() {
        Page::Same => {}
        Page::Next => {
            sounds.write(Sound::Confirm);
            commands.entity(*card).despawn();
            show_card(commands, gallery, gaze, tale.into());
        }
        Page::Closed => screen.set(tale.next),
    }
}

fn write_letters(
    time: Res<Time>,
    mut tale: ResMut<Tale>,
    mut words: Query<&mut Text2d, With<Words>>,
) {
    tale.letters += LETTERS_PER_SECOND * time.delta_secs();
    let written: String = tale.line().1.chars().take(tale.letters as usize).collect();
    for mut text in &mut words {
        if text.0 != written {
            text.0.clone_from(&written);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_press_finishes_the_line_and_the_second_turns_the_page() {
        let mut tale = Tale::default();
        assert_eq!(tale.turn_page(), Page::Same);
        assert_eq!(tale.turn_page(), Page::Next);
        assert_eq!(tale.page, 1);
    }

    #[test]
    fn last_page_closes_the_tale() {
        let mut tale = Tale::epilogue();
        tale.page = EPILOGUE.len() - 1;
        tale.letters = f32::MAX;
        assert_eq!(tale.turn_page(), Page::Closed);
    }
}
