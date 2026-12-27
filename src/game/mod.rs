pub mod body;
pub mod controls;
pub mod course;
pub mod gallery;
pub mod hungry;
pub mod mochi;
pub mod pickups;

mod backdrop;
mod camera;
mod chapter_one;
mod combat;
mod effects;
mod gramps;
mod hud;
mod keycaps;
mod mochi_rig;
mod projectiles;
mod rig;
mod scarf;
mod sound;
mod stage;
mod stampede;
mod story;
mod tea_break;
mod text;
mod title;
mod toys;
mod whispers;

use bevy::prelude::*;

pub use chapter_one::bamboo_road;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, States)]
pub enum Screen {
    #[default]
    Title,
    Story,
    Playing,
    Delivered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
pub enum Step {
    Sense,
    Think,
    Move,
    Fight,
    Show,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Presence {
    #[default]
    OnScreen,
    Hidden,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GamePlugin {
    pub presence: Presence,
}

fn is_awake(clock: Res<Time<Virtual>>) -> bool {
    !clock.is_paused()
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let window = Window {
            title: "Ninja".into(),
            resolution: (1280, 720).into(),
            focused: self.presence == Presence::OnScreen,
            visible: self.presence == Presence::OnScreen,
            ..default()
        };
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .init_state::<Screen>()
        .configure_sets(
            Update,
            (
                Step::Sense,
                (Step::Think, Step::Move, Step::Fight)
                    .chain()
                    .run_if(in_state(Screen::Playing))
                    .run_if(is_awake),
                Step::Show,
            )
                .chain(),
        )
        .add_plugins((
            gallery::plugin,
            sound::SoundPlugin {
                presence: self.presence,
            },
            controls::plugin,
            camera::plugin,
            backdrop::plugin,
            effects::plugin,
            rig::plugin,
            title::plugin,
            story::plugin,
            gramps::plugin,
            stampede::plugin,
            keycaps::plugin,
            tea_break::plugin,
            toys::plugin,
            whispers::plugin,
        ))
        .add_plugins((
            stage::plugin,
            mochi::plugin,
            mochi_rig::plugin,
            scarf::plugin,
            hungry::plugin,
            projectiles::plugin,
            pickups::plugin,
            combat::plugin,
            hud::plugin,
        ));
    }
}
