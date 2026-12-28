use bevy::camera::ScalingMode;
use bevy::prelude::*;

use super::controls::Setting;
use super::course::Course;
use super::effects::Shake;
use super::hero::Hero;
use super::settings::Settings;
use super::{Screen, Step};

pub const VIEW_HEIGHT: f32 = 720.0;
const LOOK_AHEAD: f32 = 150.0;
const RESTING_HEIGHT: f32 = 175.0;
const FOLLOW_SHARPNESS: f32 = 5.0;
const SHAKE_REACH: f32 = 16.0;

#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct Gaze(pub Vec2);

pub fn plugin(app: &mut App) {
    app.init_resource::<Gaze>()
        .add_systems(Startup, open_eye)
        .add_systems(OnEnter(Screen::Title), rest_gaze)
        .add_systems(
            Update,
            (follow_hero.run_if(in_state(Screen::Playing)), aim_camera)
                .chain()
                .in_set(Step::Show),
        );
}

fn open_eye(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn rest_gaze(mut gaze: ResMut<Gaze>) {
    gaze.0 = vec2(0.0, RESTING_HEIGHT);
}

pub fn half_view(projection: &Projection) -> Vec2 {
    match projection {
        Projection::Orthographic(view) => view.area.half_size(),
        _ => Vec2::splat(VIEW_HEIGHT / 2.0),
    }
}

fn follow_hero(
    time: Res<Time>,
    course: Res<Course>,
    hero: Single<(&Transform, Ref<Hero>)>,
    projection: Single<&Projection>,
    mut gaze: ResMut<Gaze>,
) {
    let (transform, hero) = *hero;
    let half_width = half_view(&projection).x;
    let ahead = transform.translation.x + hero.facing * LOOK_AHEAD;
    let target = vec2(
        ahead.clamp(half_width, (course.length() - half_width).max(half_width)),
        RESTING_HEIGHT + (transform.translation.y - 40.0).max(0.0) * 0.6,
    );
    if hero.is_added() || (gaze.0.x - target.x).abs() > half_width {
        gaze.0 = target;
    } else {
        gaze.0
            .smooth_nudge(&target, FOLLOW_SHARPNESS, time.delta_secs());
    }
}

pub(super) fn aim_camera(
    gaze: Res<Gaze>,
    shake: Res<Shake>,
    settings: Res<Settings>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let offset = shake.offset() * SHAKE_REACH * settings.multiplier(Setting::Shake);
    camera.translation.x = gaze.0.x + offset.x;
    camera.translation.y = gaze.0.y + offset.y;
}
