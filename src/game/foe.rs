use bevy::prelude::*;

use super::Step;

const FLASH_SECONDS: f32 = 0.12;
const GUARD_BREAKING_PORTION: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grit {
    Flinches,
    Steadfast,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Foe {
    health: u8,
    most: u8,
    grit: Grit,
    flash: f32,
    pub is_harmful: bool,
    pub is_reeling: bool,
    pub is_guarded: bool,
}

impl Foe {
    pub fn new(health: u8, grit: Grit) -> Self {
        Self {
            health,
            most: health,
            grit,
            flash: 0.0,
            is_harmful: false,
            is_reeling: false,
            is_guarded: false,
        }
    }

    pub fn feed(&mut self, portion: u8) {
        self.health = self.health.saturating_sub(portion);
        self.flash = FLASH_SECONDS;
        self.is_reeling = self.grit == Grit::Flinches;
    }

    pub fn blocks(&self, portion: u8) -> bool {
        self.is_guarded && portion < GUARD_BREAKING_PORTION
    }

    pub fn is_fed(&self) -> bool {
        self.health == 0
    }

    pub fn is_steadfast(&self) -> bool {
        self.grit == Grit::Steadfast
    }

    pub fn is_flashing(&self) -> bool {
        self.flash > 0.0
    }

    pub fn hunger(&self) -> f32 {
        f32::from(self.health) / f32::from(self.most)
    }

    pub fn starve(&mut self) {
        *self = Self::new(self.most, self.grit);
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, calm_flashes.in_set(Step::Show));
}

fn calm_flashes(time: Res<Time>, mut foes: Query<&mut Foe>) {
    for mut foe in &mut foes {
        foe.flash -= time.delta_secs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foe_is_fed_after_its_last_portion() {
        let mut foe = Foe::new(3, Grit::Flinches);
        foe.feed(2);
        assert!(!foe.is_fed());
        foe.feed(2);
        assert!(foe.is_fed());
    }

    #[test]
    fn guard_stops_slashes_but_not_returned_parcels() {
        let mut foe = Foe::new(9, Grit::Steadfast);
        foe.is_guarded = true;
        assert!(foe.blocks(1));
        assert!(!foe.blocks(2));
        foe.is_guarded = false;
        assert!(!foe.blocks(1));
    }

    #[test]
    fn only_steadfast_foes_ignore_a_slash() {
        let mut villager = Foe::new(3, Grit::Flinches);
        let mut boss = Foe::new(3, Grit::Steadfast);
        villager.feed(1);
        boss.feed(1);
        assert!(villager.is_reeling);
        assert!(!boss.is_reeling);
    }
}
