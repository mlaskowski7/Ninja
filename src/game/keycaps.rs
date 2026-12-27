use bevy::prelude::*;

use super::camera::{Gaze, VIEW_HEIGHT, half_view};
use super::controls::{Controls, Deed, read_controls};
use super::gallery::Gallery;
use super::text::{ink_label, label};
use super::{Screen, Step};

const CAPS_DEPTH: f32 = 88.0;
const CAPS_RISE: f32 = 36.0;
const PRESSED_TINT: Color = Color::srgb(1.0, 0.8, 0.42);

#[derive(Component, Debug)]
pub struct Keycap {
    deed: Deed,
    size: Vec2,
}

#[derive(Component, Debug)]
struct CapRow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapSize {
    Small,
    Wide,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Playing), lay_out_caps)
        .add_systems(
            Update,
            (
                click_caps,
                click_onwards.run_if(not(in_state(Screen::Playing))),
            )
                .chain()
                .after(read_controls)
                .in_set(Step::Sense),
        )
        .add_systems(Update, (pin_caps, light_up).in_set(Step::Show));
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

fn lay_out_caps(mut commands: Commands, gallery: Res<Gallery>) {
    let caps = [
        (Deed::Left, CapSize::Small, "A", "", -330.0),
        (Deed::Right, CapSize::Small, "D", "Run", -276.0),
        (Deed::Jump, CapSize::Wide, "Space", "Jump", -130.0),
        (Deed::Slash, CapSize::Small, "J", "Slash", 20.0),
        (Deed::Slide, CapSize::Small, "S", "Slide", 142.0),
        (Deed::Throw, CapSize::Small, "K", "Throw", 264.0),
        (Deed::Pause, CapSize::Small, "Esc", "Tea", 390.0),
    ];
    commands
        .spawn((
            CapRow,
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|row| {
            for (deed, size, key, action, x) in caps {
                row.spawn((
                    cap(&gallery, deed, size, key),
                    Transform::from_xyz(x, 0.0, 0.0),
                ));
                let half_cap = if size == CapSize::Wide { 62.0 } else { 25.0 };
                row.spawn(label(action, 18.0, vec3(x + half_cap + 30.0, 0.0, 0.0)));
            }
        });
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
        let is_usable = !clock.is_paused() || matches!(cap.deed, Deed::Pause | Deed::Quit);
        is_usable && Rect::from_center_size(place.translation().truncate(), cap.size).contains(spot)
    });
    if let Some((cap, _)) = clicked {
        controls.hold(cap.deed);
        if mouse.just_pressed(MouseButton::Left) {
            controls.press(cap.deed);
        }
    }
}

pub fn click_onwards(mouse: Res<ButtonInput<MouseButton>>, mut controls: ResMut<Controls>) {
    controls.confirm |= mouse.just_pressed(MouseButton::Left);
}

fn light_up(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<Controls>,
    mut caps: Query<(&Keycap, &mut Sprite)>,
) {
    for (cap, mut sprite) in &mut caps {
        let is_down = controls.is_doing(cap.deed) || keys.any_pressed(cap.deed.keys());
        sprite.color = if is_down { PRESSED_TINT } else { Color::WHITE };
    }
}

#[cfg(test)]
mod tests {
    use bevy::camera::ScalingMode;
    use bevy::window::WindowResolution;

    use super::*;

    fn controls_after_click(cursor: Vec2) -> Controls {
        let mut app = App::new();
        app.init_resource::<Controls>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, click_caps);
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
                deed: Deed::Jump,
                size: vec2(120.0, 50.0),
            },
            GlobalTransform::from_xyz(1200.0, -250.0, 0.0),
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        *app.world().resource::<Controls>()
    }

    #[test]
    fn clicking_a_keycap_does_what_the_key_does() {
        let controls = controls_after_click(vec2(840.0, 660.0));
        assert!(controls.jump && controls.is_jump_held);
    }

    #[test]
    fn clicking_beside_a_keycap_does_nothing() {
        let controls = controls_after_click(vec2(640.0, 360.0));
        assert_eq!(controls, Controls::default());
    }
}
