use std::path::{Path, PathBuf};
use std::{env, fs, io};

use bevy::prelude::*;

use super::chapter::Chapter;
use super::i18n::Language;
use super::pickups::Journey;
use super::settings::Settings;
use super::{Presence, Screen};

const HEADING: &str = "ninja-save-1";
const RUN_KEY: &str = "endless";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivery {
    pub chapter: Chapter,
    pub fish_cake: u32,
    pub medals: u8,
    pub fastest: Option<u32>,
}

#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct Save {
    deliveries: Vec<Delivery>,
    pub best_run: u32,
}

#[derive(Resource, Debug)]
struct SaveFile(Option<PathBuf>);

#[derive(Debug)]
pub struct SavePlugin {
    pub presence: Presence,
}

impl Save {
    pub fn best(&self, chapter: Chapter) -> Option<Delivery> {
        let found = self
            .deliveries
            .iter()
            .find(|delivery| delivery.chapter == chapter);
        found.copied()
    }

    pub fn next_chapter(&self) -> Chapter {
        let undelivered = Chapter::STORY
            .into_iter()
            .find(|chapter| self.best(*chapter).is_none());
        undelivered.unwrap_or(Chapter::EndlessDelivery)
    }

    fn record(&mut self, chapter: Chapter, journey: &Journey) {
        if chapter == Chapter::EndlessDelivery {
            self.best_run = self.best_run.max(journey.score());
            return;
        }
        let fresh = Delivery {
            chapter,
            fish_cake: journey.fish_cake,
            medals: journey.medals().len_earned(),
            fastest: Some(journey.hundredths()),
        };
        match self
            .deliveries
            .iter_mut()
            .find(|delivery| delivery.chapter == chapter)
        {
            Some(best) => {
                best.fish_cake = best.fish_cake.max(fresh.fish_cake);
                best.medals = best.medals.max(fresh.medals);
                best.fastest = best.fastest.into_iter().chain(fresh.fastest).min();
            }
            None => self.deliveries.push(fresh),
        }
    }

    fn to_text(&self) -> String {
        let mut lines = vec![HEADING.to_owned(), format!("{RUN_KEY} {}", self.best_run)];
        lines.extend(self.deliveries.iter().map(|delivery| {
            let mut line = format!(
                "{} {} {}",
                delivery.chapter.key(),
                delivery.fish_cake,
                delivery.medals
            );
            if let Some(time) = delivery.fastest {
                line.push_str(&format!(" {time}"));
            }
            line
        }));
        lines.join("\n") + "\n"
    }

    fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != HEADING {
            return None;
        }
        let mut save = Self::default();
        for line in lines {
            let mut words = line.split_whitespace();
            let key = words.next()?;
            let first = words.next()?.parse().ok()?;
            if key == RUN_KEY {
                save.best_run = first;
                continue;
            }
            save.deliveries.push(Delivery {
                chapter: Chapter::STORY
                    .into_iter()
                    .find(|chapter| chapter.key() == key)?,
                fish_cake: first,
                medals: words.next()?.parse().ok()?,
                fastest: words.next().and_then(|time| time.parse().ok()),
            });
        }
        Some(save)
    }
}

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        let file = match self.presence {
            Presence::OnScreen => default_path(),
            Presence::Hidden => None,
        };
        let save = file.as_deref().and_then(load).unwrap_or_default();
        let (settings, language) = file
            .as_deref()
            .and_then(|path| fs::read_to_string(path.with_file_name("settings.txt")).ok())
            .and_then(|text| Settings::from_text(&text))
            .unwrap_or_default();
        app.insert_resource(language)
            .insert_resource(settings)
            .add_systems(Last, keep_settings)
            .insert_resource(save.next_chapter())
            .insert_resource(save)
            .insert_resource(SaveFile(file))
            .add_systems(
                OnEnter(Screen::Delivered),
                keep_score.after(super::results::show),
            );
    }
}

fn default_path() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    Some(Path::new(&home).join("Library/Application Support/Ninja/save.txt"))
}

fn load(path: &Path) -> Option<Save> {
    let text = fs::read_to_string(path).ok()?;
    let save = Save::from_text(&text);
    if save.is_none() {
        warn!("ignoring the unreadable save file at {}", path.display());
    }
    save
}

fn keep_settings(file: Res<SaveFile>, settings: Res<Settings>, language: Res<Language>) {
    let levels_changed = settings.is_changed() && !settings.is_added();
    let language_changed = language.is_changed() && !language.is_added();
    if !levels_changed && !language_changed {
        return;
    }
    if let Some(path) = &file.0
        && let Err(error) = write_text(
            &path.with_file_name("settings.txt"),
            &settings.to_text(*language),
        )
    {
        warn!("could not save settings: {error}");
    }
}

fn store(path: &Path, save: &Save) -> io::Result<()> {
    write_text(path, &save.to_text())
}

fn write_text(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("tmp");
    fs::write(&draft, text)?;
    fs::rename(draft, path)
}

fn keep_score(
    chapter: Res<Chapter>,
    journey: Res<Journey>,
    file: Res<SaveFile>,
    mut save: ResMut<Save>,
) {
    save.record(*chapter, &journey);
    let Some(path) = &file.0 else {
        return;
    };
    if let Err(error) = store(path, &save) {
        warn!("could not save to {}: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn journey(fish_cake: u32, faints: u32) -> Journey {
        Journey {
            fish_cake,
            fish_cake_total: 10,
            faints,
            ..default()
        }
    }

    #[test]
    fn save_survives_a_round_trip() {
        let mut save = Save::default();
        save.record(Chapter::BambooRoad, &journey(9, 0));
        save.record(Chapter::EndlessDelivery, &journey(12, 1));
        assert_eq!(Save::from_text(&save.to_text()), Some(save));
    }

    #[test]
    fn worse_delivery_keeps_the_best_one() {
        let mut save = Save::default();
        save.record(Chapter::BambooRoad, &journey(9, 0));
        save.record(Chapter::BambooRoad, &journey(2, 4));
        let best = save.best(Chapter::BambooRoad);
        assert_eq!(best.map(|best| (best.fish_cake, best.medals)), Some((9, 3)));
    }

    #[test]
    fn first_undelivered_chapter_comes_next() {
        let mut save = Save::default();
        assert_eq!(save.next_chapter(), Chapter::BambooRoad);
        save.record(Chapter::BambooRoad, &journey(1, 1));
        assert_eq!(save.next_chapter(), Chapter::LanternNight);
    }

    #[test]
    fn broken_save_is_ignored() {
        assert_eq!(Save::from_text("hello"), None);
        assert_eq!(Save::from_text("ninja-save-1\nmoon-base 1 2"), None);
    }

    #[test]
    fn switching_language_alone_persists_without_touching_progress() -> io::Result<()> {
        let folder = env::temp_dir().join(format!("ninja-language-test-{}", std::process::id()));
        let path = folder.join("save.txt");
        let (settings, language) = Settings::from_text("3 0 1").expect("old settings");
        let mut app = App::new();
        app.insert_resource(SaveFile(Some(path.clone())))
            .insert_resource(settings)
            .insert_resource(language)
            .add_systems(Last, keep_settings);
        app.update();
        *app.world_mut().resource_mut::<Language>() = Language::Polish;
        app.update();
        let text = fs::read_to_string(folder.join("settings.txt"))?;
        assert_eq!(
            Settings::from_text(&text),
            Some((settings, Language::Polish))
        );
        assert!(!path.exists());
        fs::remove_dir_all(folder)
    }

    #[test]
    fn stored_save_can_be_loaded_again() -> io::Result<()> {
        let folder = env::temp_dir().join(format!("ninja-save-test-{}", std::process::id()));
        let path = folder.join("save.txt");
        let mut save = Save::default();
        save.record(Chapter::LanternNight, &journey(4, 2));
        store(&path, &save)?;
        assert_eq!(load(&path), Some(save));
        fs::remove_dir_all(folder)
    }

    #[test]
    fn old_records_gain_a_time_without_losing_medals_or_cakes() {
        let mut save = Save::from_text("ninja-save-1\nendless 52\nbamboo-road 64 3\n")
            .expect("original saves are supported");
        let chapter = Chapter::BambooRoad;
        assert_eq!(save.best(chapter).and_then(|best| best.fastest), None);
        for seconds in [85.76, 80.125, 99.0] {
            save.record(
                chapter,
                &Journey {
                    seconds,
                    ..journey(2, 1)
                },
            );
        }
        let best = save.best(chapter).expect("the chapter was delivered");
        assert_eq!(
            (best.medals, best.fish_cake, best.fastest),
            (3, 64, Some(8013))
        );
        assert_eq!(save.best_run, 52);
        assert_eq!(Save::from_text(&save.to_text()), Some(save));
    }
}
