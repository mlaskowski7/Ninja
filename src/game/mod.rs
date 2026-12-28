pub mod body;
pub mod chapter;
pub mod controls;
pub mod course;
pub mod foe;
pub mod gallery;
pub mod hero;
pub mod hungry;
pub mod pickups;
pub mod toys;

mod arena;
mod backdrop;
mod belts;
mod camera;
mod cast;
mod chapter_one;
mod chapter_three;
mod chapter_two;
mod chat;
mod combat;
mod effects;
mod endless;
mod gramps;
mod hud;
pub mod i18n;
mod kettle;
mod keycaps;
mod parcel;
mod projectiles;
mod puppet;
mod results;
mod rig;
mod save;
mod scarf;
mod script;
mod settings;
mod shogun;
mod sound;
mod stage;
mod stampede;
mod story;
mod suzu;
mod tea_break;
mod text;
mod thrower;
mod title;
mod whispers;

pub use endless::RoadSeed;

use bevy::prelude::*;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;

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
        let plugins = DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                ..default()
            })
            // Its shutdown sometimes deadlocks on macOS and leaves the app hanging after quit.
            .disable::<PipelinedRenderingPlugin>();
        match self.presence {
            Presence::Hidden => app.add_plugins(plugins.disable::<bevy::audio::AudioPlugin>()),
            Presence::OnScreen => app
                .add_plugins(plugins)
                .add_plugins(tea_break::pause_on_focus_loss),
        };
        self.install(app);
    }
}

impl GamePlugin {
    pub fn simulation(app: &mut App) {
        app.add_plugins((
            MinimalPlugins,
            bevy::log::LogPlugin::default(),
            bevy::state::app::StatesPlugin,
            bevy::input::InputPlugin,
            TransformPlugin,
        ))
        .init_resource::<Assets<Image>>();
        Self {
            presence: Presence::Hidden,
        }
        .install(app);
    }

    fn install(&self, app: &mut App) {
        // Keep projectiles, chases and attack timers on the same step as body movement.
        app.insert_resource(Time::<Virtual>::from_max_delta(
            std::time::Duration::from_secs_f64(1.0 / 30.0),
        ))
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
        ))
        .add_plugins((
            thrower::plugin,
            kettle::plugin,
            belts::plugin,
            shogun::plugin,
            endless::plugin,
            save::SavePlugin {
                presence: self.presence,
            },
        ))
        .add_plugins((
            story::plugin,
            chat::plugin,
            foe::plugin,
            arena::plugin,
            gramps::plugin,
            stampede::plugin,
            parcel::plugin,
            suzu::plugin,
            keycaps::plugin,
            tea_break::plugin,
            settings::plugin,
            toys::plugin,
            whispers::plugin,
        ))
        .add_plugins((
            stage::plugin,
            hero::plugin,
            puppet::plugin,
            scarf::plugin,
            hungry::plugin,
            projectiles::plugin,
            pickups::plugin,
            combat::plugin,
            hud::plugin,
        ));
    }
}
