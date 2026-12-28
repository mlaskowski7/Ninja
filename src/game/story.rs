use bevy::prelude::*;

use super::camera::Gaze;
use super::cast::{
    Speaker, script, spawn_fed_villager, spawn_ninja_figure, spawn_ninja_shadow, spawn_portrait,
    spawn_shogun,
};
use super::chapter::Chapter;
use super::controls::{Controls, Prompt};
use super::gallery::Gallery;
use super::i18n::{Language, phrase};
use super::script::{Actor, Light, Line, Prop, Scene};
use super::sound::Sound;
use super::text::{handwriting, ink_label};
use super::{Screen, Step};
use crate::art::Villager;

const PANEL_DROP: f32 = -235.0;
const PANEL_DEPTH: f32 = 85.0;
const STAGE_DEPTH: f32 = 40.0;
const STAGE_FLOOR: f32 = -112.0;
const NIGHT_SHADE: Color = Color::srgba(0.1, 0.07, 0.28, 0.72);
const LETTERS_PER_SECOND: f32 = 48.0;

#[derive(Resource, Debug)]
pub struct Tale {
    lines: &'static [Line],
    page: usize,
    letters: f32,
    next: Screen,
}

impl Default for Tale {
    fn default() -> Self {
        Self::opening(Chapter::default())
    }
}

impl Tale {
    pub fn opening(chapter: Chapter) -> Self {
        Self::told(chapter.opening(), Screen::Playing)
    }

    pub fn ending(chapter: Chapter) -> Self {
        Self::told(chapter.ending(), Screen::Delivered)
    }

    fn told(lines: &'static [Line], next: Screen) -> Self {
        Self {
            lines,
            page: 0,
            letters: 0.0,
            next,
        }
    }

    fn line(&self) -> Line {
        self.lines[self.page.min(self.lines.len() - 1)]
    }

    fn words(&self, language: Language) -> String {
        script(language.text(self.line().words))
    }

    fn is_written_out(&self, language: Language) -> bool {
        self.letters as usize >= self.words(language).chars().count()
    }

    fn turn_page(&mut self, language: Language) -> Page {
        if !self.is_written_out(language) {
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

#[derive(Component, Debug)]
struct Swaying {
    rest: f32,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Tale>()
        .add_systems(OnEnter(Screen::Story), show_card)
        .add_systems(
            Update,
            (leaf_through, write_letters, sway)
                .chain()
                .in_set(Step::Show)
                .run_if(in_state(Screen::Story)),
        );
}

fn show_card(
    mut commands: Commands,
    gallery: Res<Gallery>,
    gaze: Res<Gaze>,
    tale: Res<Tale>,
    language: Res<Language>,
) {
    let Line { speaker, scene, .. } = tale.line();
    set_stage(&mut commands, &gallery, gaze.0, scene);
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
            card.spawn((
                Prompt(
                    phrase(
                        "Space or click to read     Esc to skip",
                        "Spacja lub kliknięcie — dalej     Esc — pomiń",
                    ),
                    phrase(
                        "Bottom button to read     Start to skip",
                        "Dolny przycisk — dalej     Start — pomiń",
                    ),
                ),
                ink_label("", 18.0, vec3(0.0, -73.0, 1.0)),
            ));
            if !is_narrated {
                card.spawn(handwriting(
                    speaker.name(*language),
                    30.0,
                    vec3(text_left, 74.0, 1.0),
                ));
                let place = Transform::from_xyz(-405.0, 8.0, 1.0).with_scale(Vec3::splat(1.75));
                spawn_portrait(card, &gallery, speaker, place);
            }
        });
}

fn set_stage(commands: &mut Commands, gallery: &Gallery, center: Vec2, scene: Scene) {
    if scene.light == Light::Night {
        commands.spawn((
            Card,
            Sprite::from_color(NIGHT_SHADE, vec2(4000.0, 1600.0)),
            Transform::from_translation(center.extend(STAGE_DEPTH - 1.0)),
            DespawnOnExit(Screen::Story),
        ));
    }
    if scene.light == Light::Home {
        hang_village(commands, gallery, center);
    }
    for prop in scene.props {
        let at = center + vec2(prop.x, STAGE_FLOOR);
        spawn_actor(commands, gallery, *prop, at);
    }
}

fn hang_village(commands: &mut Commands, gallery: &Gallery, center: Vec2) {
    let village = gallery.scenery(Chapter::BambooRoad);
    let layers = [
        &village.sky,
        &village.mountains,
        &village.hills,
        &village.grove,
    ];
    for (index, picture) in layers.into_iter().enumerate() {
        commands.spawn((
            Card,
            picture.sprite(),
            Transform::from_translation(center.extend(STAGE_DEPTH - 5.0 + index as f32)),
            DespawnOnExit(Screen::Story),
        ));
    }
}

fn spawn_actor(commands: &mut Commands, gallery: &Gallery, prop: Prop, at: Vec2) {
    let scenic = &gallery.scenic;
    let scale = vec3(prop.size, prop.size.abs(), 1.0);
    commands
        .spawn((
            Card,
            Swaying {
                rest: at.y,
                phase: prop.x,
            },
            Transform::from_translation(at.extend(STAGE_DEPTH)).with_scale(scale),
            Visibility::default(),
            DespawnOnExit(Screen::Story),
        ))
        .with_children(|figure| match prop.actor {
            Actor::Pot => {
                figure.spawn((scenic.pot.sprite(), Transform::from_xyz(0.0, 70.0, 0.0)));
            }
            Actor::Stand => {
                let stand = gallery.items.noodle_stand.sprite();
                figure.spawn((stand, Transform::from_xyz(0.0, 82.0, 0.0)));
            }
            Actor::Auntie => {
                figure.spawn((scenic.auntie.sprite(), Transform::from_xyz(0.0, 62.0, 0.0)));
            }
            Actor::Hero => spawn_ninja_figure(figure, &gallery.hero),
            Actor::Suzu => spawn_ninja_figure(figure, &gallery.suzu),
            Actor::Thief => spawn_ninja_shadow(figure, &gallery.suzu),
            Actor::Fed(villager) => spawn_fed_villager(figure, gallery, villager),
            Actor::Shogun(face) => spawn_shogun(figure, gallery, face, 0.0, 1.0),
            Actor::BigGramps => spawn_fed_villager(figure, gallery, Villager::BigGramps),
        });
}

fn sway(time: Res<Time>, mut actors: Query<(&Swaying, &mut Transform)>) {
    for (swaying, mut transform) in &mut actors {
        let beat = (time.elapsed_secs() * 3.0 + swaying.phase).sin();
        transform.translation.y = swaying.rest + beat.abs() * 5.0;
        transform.rotation = Quat::from_rotation_z(beat * 0.03);
    }
}

fn leaf_through(
    language: Res<Language>,
    mut commands: Commands,
    controls: Res<Controls>,
    gallery: Res<Gallery>,
    gaze: Res<Gaze>,
    mut tale: ResMut<Tale>,
    cards: Query<Entity, With<Card>>,
    mut screen: ResMut<NextState<Screen>>,
    mut sounds: MessageWriter<Sound>,
) {
    if controls.pause {
        screen.set(tale.next);
        return;
    }
    if !controls.confirm {
        return;
    }
    match tale.turn_page(*language) {
        Page::Same => {}
        Page::Next => {
            sounds.write(Sound::Confirm);
            for entity in &cards {
                commands.entity(entity).despawn();
            }
            show_card(commands, gallery, gaze, tale.into(), language);
        }
        Page::Closed => screen.set(tale.next),
    }
}

fn write_letters(
    language: Res<Language>,
    time: Res<Time>,
    mut tale: ResMut<Tale>,
    mut words: Query<&mut Text2d, With<Words>>,
) {
    tale.letters += LETTERS_PER_SECOND * time.delta_secs();
    let written: String = tale
        .words(*language)
        .chars()
        .take(tale.letters as usize)
        .collect();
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
    fn every_story_page_has_two_complete_versions() {
        for chapter in Chapter::STORY {
            for line in chapter.opening().iter().chain(chapter.ending()) {
                let english = Language::English.text(line.words);
                let polish = Language::Polish.text(line.words);
                assert_ne!(english, polish);
                assert_eq!(
                    english.matches("{hero}").count(),
                    polish.matches("{hero}").count()
                );
                for words in [english, polish] {
                    let rendered = script(words);
                    assert!(!rendered.trim().is_empty());
                    assert!(!rendered.contains(['{', '}']));
                    assert!(rendered.lines().count() <= 2);
                }
            }
        }
    }

    #[test]
    fn polish_page_turns_after_the_last_character_not_the_last_byte() {
        let mut tale = Tale::default();
        let words = tale.words(Language::Polish);
        assert!(words.len() > words.chars().count());
        tale.letters = words.chars().count() as f32;
        assert_eq!(tale.turn_page(Language::Polish), Page::Next);
    }

    #[test]
    fn first_press_finishes_the_line_and_the_second_turns_the_page() {
        let mut tale = Tale::default();
        assert_eq!(tale.turn_page(Language::English), Page::Same);
        assert_eq!(tale.turn_page(Language::English), Page::Next);
        assert_eq!(tale.page, 1);
    }

    #[test]
    fn last_page_closes_the_tale() {
        let mut tale = Tale::ending(Chapter::BambooRoad);
        tale.page = tale.lines.len() - 1;
        tale.letters = f32::MAX;
        assert_eq!(tale.turn_page(Language::English), Page::Closed);
    }
}
