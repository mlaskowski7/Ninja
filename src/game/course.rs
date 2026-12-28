use bevy::prelude::*;

use super::body::{Solid, SolidKind};
use super::cast::Speaker;
use crate::art::Villager;

pub const GROUND_DEPTH: f32 = 420.0;
const LEDGE_THICKNESS: f32 = 40.0;
const FISH_CAKE_SPACING: f32 = 46.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Thing {
    FishCake,
    Onigiri,
    ChopstickBundle,
    NoodleStand,
    StickyBush,
    Sawhorse,
    HangingLog,
    SwingingLog,
    Drum,
    Hungry(Villager),
    BigGramps,
    Stampede,
    Chase,
    Sign(&'static str),
    Lesson(&'static str, &'static str),
    Chat(Speaker, &'static str),
    Suzu(&'static str),
    Courier,
    Firework,
    SuzuFight,
    Friend(&'static str),
    Kettlebot,
    SteamVent,
    Belt { tiles: u8, speed: f32 },
    ShogunFight,
    Finish,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub thing: Thing,
    pub at: Vec2,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct Course {
    pub solids: Vec<Solid>,
    pub placements: Vec<Placement>,
    length: f32,
    floor: f32,
    section_start: f32,
}

impl Course {
    pub fn length(&self) -> f32 {
        self.length
    }

    pub fn floor(&self) -> f32 {
        self.floor
    }

    pub fn split_off_after(&mut self, x: f32) -> Self {
        let mut later = self.clone();
        later.solids.retain(|solid| solid.area.min.x >= x);
        later.placements.retain(|placement| placement.at.x >= x);
        self.solids.retain(|solid| solid.area.min.x < x);
        self.placements.retain(|placement| placement.at.x < x);
        later
    }

    pub fn forget_before(&mut self, x: f32) {
        self.solids.retain(|solid| solid.area.max.x > x);
        self.placements.retain(|placement| placement.at.x > x);
    }

    pub fn join(&mut self, later: Self) {
        self.solids.extend(later.solids);
        self.placements.extend(later.placements);
    }

    pub fn ground(mut self, width: f32) -> Self {
        let left = self.length;
        self.section_start = left;
        self.length += width;
        self.solids.push(Solid {
            area: Rect::new(left, -GROUND_DEPTH, self.length, self.floor),
            kind: SolidKind::Block,
        });
        self
    }

    pub fn gap(mut self, width: f32) -> Self {
        self.length += width;
        self
    }

    pub fn climb(mut self, height: f32) -> Self {
        self.floor += height;
        self
    }

    pub fn ledge(mut self, offset: f32, height: f32, width: f32) -> Self {
        let left = self.section_start + offset;
        let top = self.floor + height;
        self.solids.push(Solid {
            area: Rect::new(left, top - LEDGE_THICKNESS, left + width, top),
            kind: SolidKind::Ledge,
        });
        self
    }

    pub fn with(self, thing: Thing, offset: f32) -> Self {
        self.with_raised(thing, offset, 0.0)
    }

    pub fn with_raised(mut self, thing: Thing, offset: f32, height: f32) -> Self {
        let at = vec2(self.section_start + offset, self.floor + height);
        self.placements.push(Placement { thing, at });
        self
    }

    pub fn fish_cake_row(self, offset: f32, height: f32, count: usize) -> Self {
        (0..count).fold(self, |course, index| {
            course.with_raised(
                Thing::FishCake,
                offset + index as f32 * FISH_CAKE_SPACING,
                height,
            )
        })
    }

    pub fn fish_cake_arc(self, offset: f32, height: f32, count: usize) -> Self {
        let last = (count.max(2) - 1) as f32;
        (0..count).fold(self, |course, index| {
            let progress = index as f32 / last;
            let lift = 4.0 * progress * (1.0 - progress) * 70.0;
            course.with_raised(
                Thing::FishCake,
                offset + index as f32 * FISH_CAKE_SPACING,
                height + lift,
            )
        })
    }
}
