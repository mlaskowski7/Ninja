use std::env;

use bevy::prelude::*;
use ninja::game::{GamePlugin, Presence};

fn main() -> AppExit {
    let presence = if env::args().any(|argument| argument == "--hidden") {
        Presence::Hidden
    } else {
        Presence::OnScreen
    };
    App::new().add_plugins(GamePlugin { presence }).run()
}
