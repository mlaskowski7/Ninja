use bevy::prelude::*;

use super::camera::{Gaze, VIEW_HEIGHT, half_view};
use super::controls::{Controls, Deed, Device, read_controls};
use super::gallery::Gallery;
use super::hero::Hero;
use super::i18n::{Language, Phrase, fixed, phrase};
use super::text::{ink_label, label};
use super::{Screen, Step};

const CAPS_DEPTH: f32 = 88.0;
const CAPS_RISE: f32 = 36.0;
const HINT_SPACING: f32 = 8.0;
const PRESSED_TINT: Color = Color::srgb(1.0, 0.8, 0.42);

#[derive(Component, Debug)]
pub struct Keycap {
    pub(super) deed: Deed,
    size: Vec2,
}

#[derive(Component, Debug)]
struct CapRow(Abilities, Device);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Abilities {
    Resting,
    NoThrowing,
    Everything,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapSize {
    Small,
    Wide,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            click_caps,
            click_onwards.run_if(not(in_state(Screen::Playing))),
        )
            .chain()
            .after(read_controls)
            .in_set(Step::Sense),
    )
    .add_systems(
        Update,
        (lay_out_caps, pin_caps, light_up)
            .chain()
            .in_set(Step::Show),
    );
}

pub fn cap(gallery: &Gallery, deed: Deed, size: CapSize, words: &str) -> impl Bundle {
    let picture = match size {
        CapSize::Small => &gallery.scenic.small_key,
        CapSize::Wide => &gallery.scenic.wide_key,
    };
    (
        Keycap {
            deed,
            size: picture.size(),
        },
        picture.sprite(),
        children![ink_label(words, 21.0, vec3(0.0, 3.0, 0.1))],
    )
}

const HINTS: [Hint; 7] = {
    use CapSize::{Small, Wide};
    use Deed::{Jump, Left, Pause, Right, Slash, Slide, Throw};
    [
        Hint::new(Left, Small, fixed("A"), fixed(""), 4.0),
        Hint::new(Right, Small, fixed("D"), phrase("Run", "Bieg"), 60.0),
        Hint::new(
            Jump,
            Wide,
            phrase("Space", "Spacja"),
            phrase("Jump", "Skok"),
            60.0,
        ),
        Hint::new(Slash, Small, fixed("J"), phrase("Slash", "Cięcie"), 65.0),
        Hint::new(Slide, Small, fixed("S"), phrase("Slide", "Wślizg"), 72.0),
        Hint::new(Throw, Small, fixed("K"), phrase("Throw", "Rzut"), 60.0),
        Hint::new(Pause, Small, fixed("Esc"), phrase("Tea", "Pauza"), 64.0),
    ]
};

#[derive(Debug, Clone, Copy)]
struct Hint {
    deed: Deed,
    size: CapSize,
    key: Phrase,
    action: Phrase,
    words_width: f32,
}

impl Hint {
    const fn new(deed: Deed, size: CapSize, key: Phrase, action: Phrase, words_width: f32) -> Self {
        Self {
            deed,
            size,
            key,
            action,
            words_width,
        }
    }

    fn width(&self) -> f32 {
        self.size.width() + self.words_width + HINT_SPACING
    }
}

impl CapSize {
    fn width(self) -> f32 {
        match self {
            Self::Small => 50.0,
            Self::Wide => 124.0,
        }
    }
}

impl Abilities {
    fn of(hero: &Hero, clock: &Time<Virtual>) -> Self {
        if clock.is_paused() {
            Self::Resting
        } else if hero.has_chopsticks {
            Self::Everything
        } else {
            Self::NoThrowing
        }
    }

    fn include(self, deed: Deed) -> bool {
        match self {
            Self::Resting => false,
            Self::NoThrowing => deed != Deed::Throw,
            Self::Everything => true,
        }
    }
}

fn pad_hint(hint: &Hint) -> Hint {
    let (size, key) = match hint.deed {
        Deed::Left => (CapSize::Small, "<"),
        Deed::Right => (CapSize::Small, ">"),
        Deed::Pause => (CapSize::Wide, "Start"),
        _ => (CapSize::Small, ""),
    };
    Hint {
        size,
        key: fixed(key),
        ..*hint
    }
}

fn lay_out_caps(
    language: Res<Language>,
    device: Res<Device>,
    mut commands: Commands,
    gallery: Res<Gallery>,
    clock: Res<Time<Virtual>>,
    hero: Single<&Hero>,
    rows: Query<(Entity, &CapRow)>,
) {
    let abilities = Abilities::of(&hero, &clock);
    if rows
        .iter()
        .any(|(_, row)| row.0 == abilities && row.1 == *device)
    {
        return;
    }
    for (entity, _) in &rows {
        commands.entity(entity).despawn();
    }
    commands
        .spawn((
            CapRow(abilities, *device),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|row| draw_hints(row, &gallery, abilities, *device, *language));
}

fn draw_hints(
    row: &mut ChildSpawnerCommands,
    gallery: &Gallery,
    abilities: Abilities,
    device: Device,
    language: Language,
) {
    let hints = HINTS
        .iter()
        .filter(|hint| abilities.include(hint.deed))
        .map(|hint| match device {
            Device::Gamepad => pad_hint(hint),
            Device::Keyboard => *hint,
        });
    let mut x = -hints.clone().map(|hint| hint.width()).sum::<f32>() / 2.0;
    for hint in hints {
        let cap_width = hint.size.width();
        let place = Transform::from_xyz(x + cap_width / 2.0, 0.0, 0.0);
        if let Some(glyph) = face_button(gallery, device, hint.deed) {
            let key = Keycap {
                deed: hint.deed,
                size: glyph.size(),
            };
            row.spawn((key, glyph.sprite(), place));
        } else {
            let key = language.text(hint.key);
            row.spawn((cap(gallery, hint.deed, hint.size, key), place));
        }
        let middle = x + cap_width + hint.words_width / 2.0;
        row.spawn(label(
            language.text(hint.action),
            18.0,
            vec3(middle, 0.0, 0.0),
        ));
        x += hint.width();
    }
}

fn face_button(gallery: &Gallery, device: Device, deed: Deed) -> Option<&super::gallery::Picture> {
    if device == Device::Keyboard {
        return None;
    }
    let pad = &gallery.scenic;
    match deed.button() {
        GamepadButton::South => Some(&pad.south),
        GamepadButton::North => Some(&pad.north),
        GamepadButton::East => Some(&pad.east),
        GamepadButton::West => Some(&pad.west),
        _ => None,
    }
}

fn pin_caps(gaze: Res<Gaze>, mut row: Single<&mut Transform, With<CapRow>>) {
    let bottom = gaze.0.y - VIEW_HEIGHT / 2.0;
    row.translation = vec3(gaze.0.x, bottom + CAPS_RISE, CAPS_DEPTH);
}

pub fn cursor_spot(window: &Window, projection: &Projection, camera: &Transform) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    let from_center = (cursor / window.size() - 0.5) * vec2(2.0, -2.0);
    Some(camera.translation.truncate() + from_center * half_view(projection))
}

pub fn click_caps(
    mouse: Res<ButtonInput<MouseButton>>,
    clock: Res<Time<Virtual>>,
    window: Single<&Window>,
    view: Single<(&Projection, &Transform), With<Camera2d>>,
    caps: Query<(&Keycap, &GlobalTransform)>,
    mut controls: ResMut<Controls>,
) {
    if !mouse.pressed(MouseButton::Left) {
        return;
    }
    let (projection, camera) = *view;
    let Some(spot) = cursor_spot(&window, projection, camera) else {
        return;
    };
    let clicked = caps.iter().find(|(cap, place)| {
        let is_usable =
            !clock.is_paused() || matches!(cap.deed, Deed::Pause | Deed::Quit | Deed::Adjust(_));
        let local = place.affine().inverse().transform_point3(spot.extend(0.0));
        is_usable && Rect::from_center_size(Vec2::ZERO, cap.size).contains(local.truncate())
    });
    if let Some((cap, _)) = clicked {
        controls.hold(cap.deed);
        if mouse.just_pressed(MouseButton::Left) {
            controls.press(cap.deed);
        }
    }
}

pub fn click_onwards(mouse: Res<ButtonInput<MouseButton>>, mut controls: ResMut<Controls>) {
    controls.confirm |= !controls.language && mouse.just_pressed(MouseButton::Left);
}

fn light_up(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    controls: Res<Controls>,
    mut caps: Query<(&Keycap, &mut Sprite)>,
) {
    for (cap, mut sprite) in &mut caps {
        let is_down = controls.is_doing(cap.deed)
            || keys.any_pressed(cap.deed.keys())
            || pads.iter().any(|pad| pad.pressed(cap.deed.button()));
        sprite.color = if is_down { PRESSED_TINT } else { Color::WHITE };
    }
}

#[cfg(test)]
mod tests {
    use bevy::camera::ScalingMode;
    use bevy::window::WindowResolution;

    use super::*;

    fn controls_after_click(cursor: Vec2, scale: f32) -> Controls {
        click(Deed::Jump, cursor, scale)
    }

    fn click(deed: Deed, cursor: Vec2, scale: f32) -> Controls {
        let mut app = App::new();
        app.init_resource::<Controls>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, click_caps);
        if deed == Deed::Language {
            app.add_systems(Update, click_onwards.after(click_caps));
        }
        let mut window = Window {
            resolution: WindowResolution::new(1280, 720),
            ..default()
        };
        window.set_cursor_position(Some(cursor));
        app.world_mut().spawn(window);
        let mut view = OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        };
        view.area = Rect::from_center_size(Vec2::ZERO, vec2(1280.0, 720.0));
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(view),
            Transform::from_xyz(1000.0, 50.0, 0.0),
        ));
        app.world_mut().spawn((
            Keycap {
                deed,
                size: vec2(120.0, 50.0),
            },
            GlobalTransform::from(
                Transform::from_xyz(1200.0, -250.0, 0.0).with_scale(Vec3::splat(scale)),
            ),
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        *app.world().resource::<Controls>()
    }

    #[test]
    fn language_click_does_not_start_the_chapter() {
        let button = click(Deed::Language, vec2(840.0, 660.0), 1.0);
        assert!(button.language && !button.confirm);
        let elsewhere = click(Deed::Language, vec2(640.0, 360.0), 1.0);
        assert!(elsewhere.confirm && !elsewhere.language);
    }

    #[test]
    fn clicking_a_keycap_does_what_the_key_does() {
        let controls = controls_after_click(vec2(840.0, 660.0), 1.0);
        assert!(controls.jump && controls.is_jump_held);
    }

    #[test]
    fn hit_area_follows_a_scaled_button_to_its_visible_edge() {
        let near_edge = vec2(910.0, 660.0);
        assert!(controls_after_click(near_edge, 1.3).jump);
        assert!(!controls_after_click(near_edge, 1.0).jump);
    }

    #[test]
    fn clicking_beside_a_keycap_does_nothing() {
        let controls = controls_after_click(vec2(640.0, 360.0), 1.0);
        assert_eq!(controls, Controls::default());
    }

    #[test]
    fn throwing_is_hinted_only_once_it_is_learned() {
        let clock = Time::<Virtual>::default();
        let mut hero = Hero::default();
        assert!(!Abilities::of(&hero, &clock).include(Deed::Throw));
        hero.has_chopsticks = true;
        assert!(Abilities::of(&hero, &clock).include(Deed::Throw));
    }
}
