use bevy::prelude::*;

use super::controls::{Controls, Deed, Prompt, Setting};
use super::gallery::Gallery;
use super::i18n::{Language, phrase};
use super::keycaps::{CapSize, Keycap, cap};
use super::sound::Sound;
use super::text::label;
use super::{Screen, Step, is_awake};

const FULL: u8 = 4;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    music: u8,
    effects: u8,
    shake: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: FULL,
            effects: FULL,
            shake: FULL,
        }
    }
}

impl Settings {
    fn level(&self, setting: Setting) -> u8 {
        match setting {
            Setting::Music => self.music,
            Setting::Effects => self.effects,
            Setting::Shake => self.shake,
        }
    }

    pub fn multiplier(&self, setting: Setting) -> f32 {
        f32::from(self.level(setting)) / f32::from(FULL)
    }

    fn cycle(&mut self, setting: Setting) {
        let value = match setting {
            Setting::Music => &mut self.music,
            Setting::Effects => &mut self.effects,
            Setting::Shake => &mut self.shake,
        };
        *value = value.checked_sub(1).unwrap_or(FULL);
    }

    pub fn to_text(self, language: Language) -> String {
        format!(
            "{} {} {} {}\n",
            self.music,
            self.effects,
            self.shake,
            language.code()
        )
    }

    pub fn from_text(text: &str) -> Option<(Self, Language)> {
        let mut words = text.split_whitespace();
        let mut level = || words.next()?.parse().ok().filter(|value| *value <= FULL);
        let settings = Self {
            music: level()?,
            effects: level()?,
            shake: level()?,
        };
        let language = match words.next() {
            None => Language::default(),
            Some(code) => Language::from_code(code)?,
        };
        words.next().is_none().then_some((settings, language))
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (adjust, refresh)
            .chain()
            .in_set(Step::Show)
            .run_if(in_state(Screen::Playing))
            .run_if(not(is_awake)),
    );
}

fn adjust(
    controls: Res<Controls>,
    mut settings: ResMut<Settings>,
    mut sounds: MessageWriter<Sound>,
) {
    if let Some(setting) = controls.adjust {
        settings.cycle(setting);
        if setting == Setting::Effects {
            sounds.write(Sound::Confirm);
        }
    }
}

pub fn place(card: &mut ChildSpawnerCommands, gallery: &Gallery, language: Language) {
    for (x, setting, title, prompt) in [
        (
            -200.0,
            Setting::Music,
            language.text(phrase("Music", "Muzyka")),
            Prompt(phrase("M", "M"), phrase("D-pad up", "Krzyżak w górę")),
        ),
        (
            0.0,
            Setting::Effects,
            language.text(phrase("Effects", "Efekty")),
            Prompt(phrase("V", "V"), phrase("D-pad down", "Krzyżak w dół")),
        ),
        (
            200.0,
            Setting::Shake,
            language.text(phrase("Shake", "Wstrząsy")),
            Prompt(phrase("R", "R"), phrase("Left bumper", "LB / L1")),
        ),
    ] {
        card.spawn(label(title, 22.0, vec3(x, 115.0, 1.0)));
        card.spawn((
            cap(gallery, Deed::Adjust(setting), CapSize::Wide, ""),
            Transform::from_xyz(x, 74.0, 1.0),
        ));
        card.spawn((prompt, label("", 17.0, vec3(x, 34.0, 1.0))));
    }
}

fn refresh(
    language: Res<Language>,
    settings: Res<Settings>,
    keys: Query<(&Keycap, &Children)>,
    mut labels: Query<&mut Text2d>,
) {
    for (key, children) in &keys {
        let Deed::Adjust(setting) = key.deed else {
            continue;
        };
        let level = settings.level(setting);
        let words = [
            language.text(phrase("Off", "Wył.")),
            "25%",
            "50%",
            "75%",
            "100%",
        ][usize::from(level)];
        for child in children {
            let Ok(mut label) = labels.get_mut(*child) else {
                continue;
            };
            if label.0 != words {
                label.0 = words.to_owned();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muting_one_channel_preserves_the_others_and_wraps_back_to_full() {
        let mut settings = Settings::default();
        for _ in 0..FULL {
            settings.cycle(Setting::Music);
        }
        assert_eq!(settings.multiplier(Setting::Music), 0.0);
        assert_eq!(settings.multiplier(Setting::Effects), 1.0);
        assert_eq!(
            Settings::from_text(&settings.to_text(Language::Polish)),
            Some((settings, Language::Polish))
        );
        settings.cycle(Setting::Music);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn old_settings_keep_their_levels_and_start_in_english() {
        let (settings, language) = Settings::from_text("3 0 1\n").expect("three legacy levels");
        assert_eq!(language, Language::English);
        assert_eq!(settings.to_text(language), "3 0 1 en\n");
    }

    #[test]
    fn invalid_levels_are_rejected() {
        for text in ["1 1", "4 5 0", "0 -1 4", "1 2 3 pl extra", "1 2 3 4"] {
            assert_eq!(Settings::from_text(text), None);
        }
    }
}
