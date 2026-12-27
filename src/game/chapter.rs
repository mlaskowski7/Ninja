use bevy::prelude::*;

use super::course::Course;
use super::script::{self, Line};
use super::{chapter_one, chapter_two};
use crate::art::TerrainStyle;

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chapter {
    #[default]
    BambooRoad,
    LanternNight,
}

impl Chapter {
    pub const ALL: [Self; 2] = [Self::BambooRoad, Self::LanternNight];

    pub fn title(self) -> &'static str {
        match self {
            Self::BambooRoad => "1. Bamboo Road",
            Self::LanternNight => "2. Lantern Night",
        }
    }

    pub fn course(self) -> Course {
        match self {
            Self::BambooRoad => chapter_one::bamboo_road(),
            Self::LanternNight => chapter_two::lantern_night(),
        }
    }

    pub fn opening(self) -> &'static [Line] {
        match self {
            Self::BambooRoad => script::PROLOGUE,
            Self::LanternNight => script::INTO_TOWN,
        }
    }

    pub fn ending(self) -> &'static [Line] {
        match self {
            Self::BambooRoad => script::EPILOGUE,
            Self::LanternNight => script::SISTERS_TRUTH,
        }
    }

    pub fn track(self) -> &'static str {
        match self {
            Self::BambooRoad => "music_forest",
            Self::LanternNight => "music_rooftops",
        }
    }

    pub fn terrain(self, progress: f32) -> TerrainStyle {
        match self {
            Self::BambooRoad if progress < 0.34 => TerrainStyle::BAMBOO_ROAD,
            Self::BambooRoad if progress < 0.74 => TerrainStyle::GOLDEN_AFTERNOON,
            Self::BambooRoad => TerrainStyle::PURPLE_DUSK,
            Self::LanternNight if progress < 0.5 => TerrainStyle::LANTERN_ROOFS,
            Self::LanternNight => TerrainStyle::FESTIVAL_ROOFS,
        }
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
mod tests {
    use super::*;
    use crate::game::body::SolidKind;
    use crate::game::course::Thing;
    use crate::game::hero::{DOUBLE_JUMP_HEIGHT, DOUBLE_JUMP_REACH};

    #[test]
    fn every_solid_can_be_reached_from_an_earlier_one() {
        for course in Chapter::ALL.map(Chapter::course) {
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
    }

    #[test]
    fn walkers_and_stands_rest_on_solid_ground() {
        for course in Chapter::ALL.map(Chapter::course) {
            let grounded = course.placements.iter().filter(|placement| {
                matches!(
                    placement.thing,
                    Thing::Hungry(_)
                        | Thing::BigGramps
                        | Thing::Courier
                        | Thing::SuzuFight
                        | Thing::Firework
                        | Thing::NoodleStand
                        | Thing::Sawhorse
                        | Thing::Finish
                )
            });
            for placement in grounded {
                let has_floor = course.solids.iter().any(|solid| {
                    let floor = solid.area.min.x + 40.0..solid.area.max.x - 40.0;
                    solid.kind == SolidKind::Block
                        && solid.area.max.y == placement.at.y
                        && floor.contains(&placement.at.x)
                });
                assert!(has_floor, "{placement:?} floats");
            }
        }
    }
}
