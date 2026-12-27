use bevy::prelude::*;
use ninja::game::GamePlugin;

fn main() -> AppExit {
    App::new().add_plugins(GamePlugin::default()).run()
}
