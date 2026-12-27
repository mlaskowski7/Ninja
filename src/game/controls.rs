use bevy::prelude::*;

use super::Step;

const STICK_DEADZONE: f32 = 0.3;

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Controls {
    pub direction: f32,
    pub is_jump_held: bool,
    pub jump: bool,
    pub slide: bool,
    pub slash: bool,
    pub throw: bool,
    pub confirm: bool,
    pub pause: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Controls>()
        .add_systems(Update, read_controls.in_set(Step::Sense));
}

pub fn read_controls(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut controls: ResMut<Controls>,
) {
    *controls = from_keyboard(&keys);
    for gamepad in &gamepads {
        controls.add_gamepad(gamepad);
    }
}

fn from_keyboard(keys: &ButtonInput<KeyCode>) -> Controls {
    let axis = |held: bool| if held { 1.0 } else { 0.0 };
    Controls {
        direction: axis(keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]))
            - axis(keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA])),
        is_jump_held: keys.any_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]),
        jump: keys.any_just_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]),
        slide: keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]),
        slash: keys.any_just_pressed([KeyCode::KeyJ, KeyCode::KeyX, KeyCode::KeyQ]),
        throw: keys.any_just_pressed([KeyCode::KeyK, KeyCode::KeyC, KeyCode::KeyE]),
        confirm: keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]),
        pause: keys.just_pressed(KeyCode::Escape),
    }
}

impl Controls {
    fn add_gamepad(&mut self, gamepad: &Gamepad) {
        let stick = gamepad.left_stick().x + gamepad.dpad().x;
        if stick.abs() > STICK_DEADZONE {
            self.direction = stick.signum();
        }
        self.is_jump_held |= gamepad.pressed(GamepadButton::South);
        self.jump |= gamepad.just_pressed(GamepadButton::South);
        self.slide |= gamepad.just_pressed(GamepadButton::East);
        self.slash |= gamepad.just_pressed(GamepadButton::West);
        self.throw |= gamepad.just_pressed(GamepadButton::North);
        self.confirm |= gamepad.just_pressed(GamepadButton::South);
        self.pause |= gamepad.just_pressed(GamepadButton::Start);
    }
}
