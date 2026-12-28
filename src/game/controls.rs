use bevy::prelude::*;

use super::Step;
use super::i18n::{Language, Phrase, phrase};

const STICK_DEADZONE: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Music,
    Effects,
    Shake,
}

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
    Language,
    Adjust(Setting),
}

impl Deed {
    const ALL: [Self; 13] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Slide,
        Self::Slash,
        Self::Throw,
        Self::Confirm,
        Self::Pause,
        Self::Quit,
        Self::Language,
        Self::Adjust(Setting::Music),
        Self::Adjust(Setting::Effects),
        Self::Adjust(Setting::Shake),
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
            Self::Language => &[KeyCode::KeyL],
            Self::Adjust(Setting::Music) => &[KeyCode::KeyM],
            Self::Adjust(Setting::Effects) => &[KeyCode::KeyV],
            Self::Adjust(Setting::Shake) => &[KeyCode::KeyR],
        };
        keys.iter().copied()
    }

    pub(super) fn button(self) -> GamepadButton {
        match self {
            Self::Left => GamepadButton::DPadLeft,
            Self::Right => GamepadButton::DPadRight,
            Self::Jump | Self::Confirm => GamepadButton::South,
            Self::Slide => GamepadButton::East,
            Self::Slash => GamepadButton::West,
            Self::Throw => GamepadButton::North,
            Self::Pause => GamepadButton::Start,
            Self::Quit => GamepadButton::Select,
            Self::Language => GamepadButton::RightTrigger,
            Self::Adjust(Setting::Music) => GamepadButton::DPadUp,
            Self::Adjust(Setting::Effects) => GamepadButton::DPadDown,
            Self::Adjust(Setting::Shake) => GamepadButton::LeftTrigger,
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
    pub language: bool,
    pub adjust: Option<Setting>,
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
            Deed::Language => self.language = true,
            Deed::Adjust(setting) => self.adjust = Some(setting),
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
            Deed::Language => self.language,
            Deed::Adjust(setting) => self.adjust == Some(setting),
        }
    }
}

#[derive(Resource, Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Device {
    #[default]
    Keyboard,
    Gamepad,
}

#[derive(Component)]
pub struct Prompt(pub Phrase, pub Phrase);

impl Prompt {
    pub fn keys(key: &'static str, button: &'static str) -> Self {
        Self(phrase(key, key), phrase(button, button))
    }
}

fn show_prompts(
    language: Res<Language>,
    device: Res<Device>,
    mut prompts: Query<(&Prompt, &mut Text2d)>,
) {
    for (prompt, mut text) in &mut prompts {
        let words = language.text(match *device {
            Device::Keyboard => prompt.0,
            Device::Gamepad => prompt.1,
        });
        if text.0 != words {
            text.0 = words.to_owned();
        }
    }
}

fn detect_device(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    mut device: ResMut<Device>,
    mut stick: Local<f32>,
) {
    let direction = stick_direction(&pads);
    let moved = direction != 0.0 && *stick != direction;
    *stick = direction;
    if pads.is_empty()
        || mouse.just_pressed(MouseButton::Left)
        || keys.get_just_pressed().next().is_some()
    {
        device.set_if_neq(Device::Keyboard);
    } else if moved
        || pads
            .iter()
            .any(|pad| pad.get_just_pressed().next().is_some())
    {
        device.set_if_neq(Device::Gamepad);
    }
}

fn stick_direction(pads: &Query<&Gamepad>) -> f32 {
    pads.iter()
        .map(|pad| pad.left_stick().x)
        .find(|x| x.abs() > STICK_DEADZONE)
        .map_or(0.0, f32::signum)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Language>()
        .init_resource::<Controls>()
        .init_resource::<Device>()
        .add_systems(Update, (read_controls, detect_device).in_set(Step::Sense))
        .add_systems(
            PostUpdate,
            show_prompts.before(bevy::transform::TransformSystems::Propagate),
        );
}

pub fn read_controls(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut controls: ResMut<Controls>,
) {
    *controls = Controls::default();
    for deed in Deed::ALL {
        let is_held =
            keys.any_pressed(deed.keys()) || gamepads.iter().any(|pad| pad.pressed(deed.button()));
        let is_fresh = keys.any_just_pressed(deed.keys())
            || gamepads.iter().any(|pad| pad.just_pressed(deed.button()));
        if is_held {
            controls.hold(deed);
        }
        if is_fresh {
            controls.press(deed);
        }
    }
    let left = keys.any_pressed(Deed::Left.keys());
    let right = keys.any_pressed(Deed::Right.keys());
    controls.direction = match (left, right) {
        (true, true) => 0.0,
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ if controls.direction == 0.0 => stick_direction(&gamepads),
        _ => controls.direction,
    };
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

    #[test]
    fn controller_and_keyboard_can_trade_places_without_restarting() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_plugins(plugin);
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::Select);
        app.world_mut().spawn(pad);
        app.update();
        assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);
        assert!(app.world().resource::<Controls>().quit);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        assert_eq!(*app.world().resource::<Device>(), Device::Keyboard);
        assert!(app.world().resource::<Controls>().confirm);
    }

    #[test]
    fn held_stick_cannot_steer_against_keyboard_input() {
        let mut app = App::new();
        app.init_resource::<Language>()
            .init_resource::<Controls>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, read_controls);
        let mut pad = Gamepad::default();
        pad.analog_mut().set(GamepadAxis::LeftStickX, 0.8);
        app.world_mut().spawn(pad);
        app.update();
        assert_eq!(app.world().resource::<Controls>().direction, 1.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        app.update();
        assert_eq!(app.world().resource::<Controls>().direction, -1.0);
    }
}
