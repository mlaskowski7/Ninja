use bevy::prelude::*;

use super::Step;

const STICK_DEADZONE: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Left,
    Right,
    Jump,
    Slide,
    Slash,
    Throw,
    Confirm,
    Pause,
    Quit,
}

impl Deed {
    const ALL: [Self; 9] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Slide,
        Self::Slash,
        Self::Throw,
        Self::Confirm,
        Self::Pause,
        Self::Quit,
    ];

    pub fn keys(self) -> impl Iterator<Item = KeyCode> {
        let keys: &[KeyCode] = match self {
            Self::Left => &[KeyCode::ArrowLeft, KeyCode::KeyA],
            Self::Right => &[KeyCode::ArrowRight, KeyCode::KeyD],
            Self::Jump => &[KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW],
            Self::Slide => &[KeyCode::ArrowDown, KeyCode::KeyS],
            Self::Slash => &[KeyCode::KeyJ, KeyCode::KeyX, KeyCode::KeyQ],
            Self::Throw => &[KeyCode::KeyK, KeyCode::KeyC, KeyCode::KeyE],
            Self::Confirm => &[KeyCode::Space, KeyCode::Enter],
            Self::Pause => &[KeyCode::Escape],
            Self::Quit => &[KeyCode::Backspace],
        };
        keys.iter().copied()
    }

    fn button(self) -> Option<GamepadButton> {
        match self {
            Self::Left => Some(GamepadButton::DPadLeft),
            Self::Right => Some(GamepadButton::DPadRight),
            Self::Jump | Self::Confirm => Some(GamepadButton::South),
            Self::Slide => Some(GamepadButton::East),
            Self::Slash => Some(GamepadButton::West),
            Self::Throw => Some(GamepadButton::North),
            Self::Pause => Some(GamepadButton::Start),
            Self::Quit => None,
        }
    }
}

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
    pub quit: bool,
}

impl Controls {
    pub fn hold(&mut self, deed: Deed) {
        match deed {
            Deed::Left => self.direction = -1.0,
            Deed::Right => self.direction = 1.0,
            Deed::Jump => self.is_jump_held = true,
            _ => {}
        }
    }

    pub fn press(&mut self, deed: Deed) {
        match deed {
            Deed::Left | Deed::Right => {}
            Deed::Jump => self.jump = true,
            Deed::Slide => self.slide = true,
            Deed::Slash => self.slash = true,
            Deed::Throw => self.throw = true,
            Deed::Confirm => self.confirm = true,
            Deed::Pause => self.pause = true,
            Deed::Quit => self.quit = true,
        }
    }

    pub fn is_doing(&self, deed: Deed) -> bool {
        match deed {
            Deed::Left => self.direction < 0.0,
            Deed::Right => self.direction > 0.0,
            Deed::Jump => self.is_jump_held,
            Deed::Slide => self.slide,
            Deed::Slash => self.slash,
            Deed::Throw => self.throw,
            Deed::Confirm => self.confirm,
            Deed::Pause => self.pause,
            Deed::Quit => self.quit,
        }
    }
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
    *controls = Controls::default();
    for deed in Deed::ALL {
        let is_held = keys.any_pressed(deed.keys())
            || gamepads
                .iter()
                .any(|pad| deed.button().is_some_and(|button| pad.pressed(button)));
        let is_fresh = keys.any_just_pressed(deed.keys())
            || gamepads
                .iter()
                .any(|pad| deed.button().is_some_and(|button| pad.just_pressed(button)));
        if is_held {
            controls.hold(deed);
        }
        if is_fresh {
            controls.press(deed);
        }
    }
    if keys.any_pressed(Deed::Left.keys()) && keys.any_pressed(Deed::Right.keys()) {
        controls.direction = 0.0;
    }
    for pad in &gamepads {
        if pad.left_stick().x.abs() > STICK_DEADZONE {
            controls.direction = pad.left_stick().x.signum();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pressed_deed_is_reported_back() {
        for deed in Deed::ALL {
            let mut controls = Controls::default();
            controls.hold(deed);
            controls.press(deed);
            assert!(controls.is_doing(deed), "{deed:?} was lost");
        }
    }
}
