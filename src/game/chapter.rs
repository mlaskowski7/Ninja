use bevy::prelude::*;

use super::course::Course;
use super::i18n::{Language, phrase};
use super::script::{self, Line};
use super::{chapter_one, chapter_three, chapter_two, endless};
use crate::art::TerrainStyle;

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chapter {
    #[default]
    BambooRoad,
    LanternNight,
    SteamKeep,
    EndlessDelivery,
}

impl Chapter {
    pub const STORY: [Self; 3] = [Self::BambooRoad, Self::LanternNight, Self::SteamKeep];
    pub const ALL: [Self; 4] = [
        Self::BambooRoad,
        Self::LanternNight,
        Self::SteamKeep,
        Self::EndlessDelivery,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::BambooRoad => "bamboo-road",
            Self::LanternNight => "lantern-night",
            Self::SteamKeep => "steam-keep",
            Self::EndlessDelivery => "endless-delivery",
        }
    }

    pub fn title(self, language: Language) -> &'static str {
        match self {
            Self::BambooRoad => language.text(phrase("1. Bamboo Road", "1. Bambusowy Szlak")),
            Self::LanternNight => language.text(phrase("2. Lantern Night", "2. Noc Lampionów")),
            Self::SteamKeep => language.text(phrase("3. Steam Keep", "3. Parowa Twierdza")),
            Self::EndlessDelivery => language.text(phrase("Endless Run", "Bieg bez końca")),
        }
    }

    pub fn course(self) -> Course {
        match self {
            Self::BambooRoad => chapter_one::bamboo_road(),
            Self::LanternNight => chapter_two::lantern_night(),
            Self::SteamKeep => chapter_three::steam_keep(),
            Self::EndlessDelivery => endless::first_steps(),
        }
    }

    pub fn opening(self) -> &'static [Line] {
        match self {
            Self::BambooRoad => script::PROLOGUE,
            Self::LanternNight => script::INTO_TOWN,
            Self::SteamKeep => script::INTO_THE_KEEP,
            Self::EndlessDelivery => &[],
        }
    }

    pub fn ending(self) -> &'static [Line] {
        match self {
            Self::BambooRoad => script::EPILOGUE,
            Self::LanternNight => script::SISTERS_TRUTH,
            Self::SteamKeep => script::SUPPER,
            Self::EndlessDelivery => &[],
        }
    }

    pub fn track(self) -> &'static str {
        match self {
            Self::BambooRoad | Self::EndlessDelivery => "music_forest",
            Self::LanternNight => "music_rooftops",
            Self::SteamKeep => "music_keep",
        }
    }

    pub fn terrain(self, progress: f32) -> TerrainStyle {
        match self {
            Self::BambooRoad if progress < 0.34 => TerrainStyle::BAMBOO_ROAD,
            Self::BambooRoad if progress < 0.74 => TerrainStyle::GOLDEN_AFTERNOON,
            Self::BambooRoad => TerrainStyle::PURPLE_DUSK,
            Self::LanternNight if progress < 0.5 => TerrainStyle::LANTERN_ROOFS,
            Self::LanternNight => TerrainStyle::FESTIVAL_ROOFS,
            Self::SteamKeep if progress < 0.6 => TerrainStyle::KITCHEN_IRON,
            Self::SteamKeep => TerrainStyle::THRONE_IRON,
            Self::EndlessDelivery => TerrainStyle::GOLDEN_AFTERNOON,
        }
    }

    pub fn sequel(self) -> Option<Self> {
        let index = Self::STORY.iter().position(|chapter| *chapter == self)?;
        Self::STORY.get(index + 1).copied()
    }

    pub fn next(self) -> Option<Self> {
        let index = Self::ALL.iter().position(|chapter| *chapter == self)?;
        Self::ALL.get(index + 1).copied()
    }

    pub fn previous(self) -> Option<Self> {
        let index = Self::ALL.iter().position(|chapter| *chapter == self)?;
        index.checked_sub(1).map(|index| Self::ALL[index])
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::game::body::SolidKind;
    use crate::game::course::Thing;
    use crate::game::hero::{DOUBLE_JUMP_HEIGHT, DOUBLE_JUMP_REACH};

    pub fn assert_reachable(course: &Course) {
        for solid in course.solids.iter().filter(|solid| solid.area.min.x > 0.0) {
            let is_reachable = course.solids.iter().any(|from| {
                let gap = solid.area.min.x - from.area.max.x;
                let climb = solid.area.max.y - from.area.max.y;
                from.area.min.x < solid.area.min.x
                    && gap <= DOUBLE_JUMP_REACH
                    && climb <= DOUBLE_JUMP_HEIGHT
            });
            assert!(is_reachable, "nothing leads to {:?}", solid.area);
        }
    }

    pub fn assert_everything_stands(course: &Course) {
        for placement in course.placements.iter().filter(|it| needs_floor(it.thing)) {
            let has_floor = course.solids.iter().any(|solid| {
                let floor = solid.area.min.x + 40.0..solid.area.max.x - 40.0;
                solid.kind == SolidKind::Block
                    && solid.area.max.y == placement.at.y
                    && floor.contains(&placement.at.x)
            });
            assert!(has_floor, "{placement:?} floats");
        }
    }

    fn needs_floor(thing: Thing) -> bool {
        matches!(
            thing,
            Thing::Hungry(_)
                | Thing::BigGramps
                | Thing::Courier
                | Thing::SuzuFight
                | Thing::Firework
                | Thing::SteamVent
                | Thing::Kettlebot
                | Thing::ShogunFight
                | Thing::NoodleStand
                | Thing::Sawhorse
                | Thing::Finish
        )
    }

    #[test]
    fn every_solid_can_be_reached_from_an_earlier_one() {
        for course in Chapter::ALL.map(Chapter::course) {
            assert_reachable(&course);
        }
    }

    #[test]
    fn walkers_and_stands_rest_on_solid_ground() {
        for course in Chapter::ALL.map(Chapter::course) {
            assert_everything_stands(&course);
        }
    }
}
