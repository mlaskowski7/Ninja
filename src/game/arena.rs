use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::body::{Body, Solid, SolidKind, Solids};
use super::camera::Gaze;
use super::cast::Speaker;
use super::chat::Chat;
use super::effects::{Burst, HitStop, Shake};
use super::foe::Foe;
use super::hero::Hero;
use super::i18n::{Language, Phrase, phrase};
use super::shogun::Shogun;
use super::sound::{Sound, Tune};
use super::stage::Rewind;
use super::text::label;
use super::{Screen, Step};

pub const ARENA_LEFT: f32 = 760.0;
pub const ARENA_RIGHT: f32 = 260.0;
const WAKE_DISTANCE: f32 = 620.0;
const WALL_THICKNESS: f32 = 60.0;
const WALL_HEIGHT: f32 = 2000.0;
const BAR_SIZE: Vec2 = vec2(520.0, 18.0);
const BAR_RISE: f32 = 292.0;
const INK: Color = Color::srgb(0.165, 0.106, 0.239);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fight {
    Waiting,
    On,
    Won,
}

#[derive(Component, Debug)]
pub struct Boss {
    pub home: Vec2,
    pub title: Phrase,
    pub fight: Fight,
}

#[derive(Component, Debug)]
pub struct Temper {
    speaker: Speaker,
    outbursts: &'static [(f32, Phrase)],
    next: usize,
}

impl Temper {
    pub fn new(speaker: Speaker, outbursts: &'static [(f32, Phrase)]) -> Self {
        Self {
            speaker,
            outbursts,
            next: 0,
        }
    }
}

#[derive(Component, Debug)]
pub struct ArenaProp;

#[derive(Component, Debug)]
struct Bar;

#[derive(Component, Debug)]
struct BarFill;

#[derive(Component)]
struct BossName;

impl Boss {
    pub fn new(home: Vec2, title: Phrase) -> Self {
        Self {
            home,
            title,
            fight: Fight::Waiting,
        }
    }

    fn walls(&self) -> [Solid; 2] {
        [
            self.home.x - ARENA_LEFT - WALL_THICKNESS,
            self.home.x + ARENA_RIGHT,
        ]
        .map(|left| Solid {
            area: Rect::new(
                left,
                self.home.y,
                left + WALL_THICKNESS,
                self.home.y + WALL_HEIGHT,
            ),
            kind: SolidKind::Block,
        })
    }

    fn open_walls(&self, solids: &mut Solids) {
        let walls = self.walls();
        solids.0.retain(|solid| !walls.contains(solid));
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        begin.in_set(Step::Sense).run_if(in_state(Screen::Playing)),
    )
    .add_systems(
        Update,
        (burst_out, win, start_over)
            .chain()
            .after(super::combat::serve_foes)
            .before(super::combat::bump_hero)
            .in_set(Step::Fight),
    )
    .add_systems(Update, pin_bar.in_set(Step::Show));
}

fn begin(
    language: Res<Language>,
    mut commands: Commands,
    hero: Single<&Transform, With<Hero>>,
    mut boss: Single<&mut Boss>,
    mut solids: ResMut<Solids>,
    mut sounds: MessageWriter<Sound>,
    mut tunes: MessageWriter<Tune>,
) {
    if boss.fight != Fight::Waiting || hero.translation.x < boss.home.x - WAKE_DISTANCE {
        return;
    }
    boss.fight = Fight::On;
    solids.0.extend(boss.walls());
    spawn_bar(&mut commands, language.text(boss.title));
    sounds.write(Sound::Alert);
    tunes.write(Tune::Boss);
}

fn burst_out(mut commands: Commands, boss: Single<(&Boss, &Foe, &mut Temper)>) {
    let (boss, foe, mut temper) = boss.into_inner();
    if boss.fight == Fight::Waiting {
        temper.next = 0;
    }
    let Some((hunger, words)) = temper.outbursts.get(temper.next) else {
        return;
    };
    if boss.fight != Fight::On || foe.hunger() > *hunger {
        return;
    }
    temper.next += 1;
    commands.spawn((
        Chat {
            speaker: temper.speaker,
            words: *words,
        },
        Transform::from_xyz(f32::MIN, 0.0, 0.0),
        DespawnOnExit(Screen::Playing),
    ));
}

fn win(
    mut commands: Commands,
    mut hero: Single<&mut Hero>,
    boss: Single<(&mut Boss, &Foe, &Transform)>,
    props: Query<Entity, With<ArenaProp>>,
    mut solids: ResMut<Solids>,
    mut stop: ResMut<HitStop>,
    mut shake: ResMut<Shake>,
    mut bursts: MessageWriter<Burst>,
    mut tunes: MessageWriter<Tune>,
) {
    let (mut boss, foe, transform) = boss.into_inner();
    if boss.fight != Fight::On || !foe.is_fed() {
        return;
    }
    boss.fight = Fight::Won;
    // The last serving wins even if a fist or wave connects in this frame.
    hero.mercy = hero.mercy.max(0.35);
    boss.open_walls(&mut solids);
    clear(&mut commands, &props);
    let feet = transform.translation.truncate();
    for (x, y) in [(-70.0, 60.0), (70.0, 90.0), (0.0, 190.0)] {
        bursts.write(Burst::Steam(feet + vec2(x, y)));
        bursts.write(Burst::Leaves(feet + vec2(x, y)));
    }
    stop.freeze(0.35);
    shake.jolt(1.0);
    tunes.write(Tune::Level);
}

fn start_over(
    mut commands: Commands,
    mut rewinds: MessageReader<Rewind>,
    boss: Single<(&mut Boss, &mut Foe, &mut Body, &mut Transform)>,
    props: Query<Entity, With<ArenaProp>>,
    mut solids: ResMut<Solids>,
    mut tunes: MessageWriter<Tune>,
) {
    let (mut boss, mut foe, mut body, mut transform) = boss.into_inner();
    if rewinds.read().count() == 0 || boss.fight != Fight::On {
        return;
    }
    boss.fight = Fight::Waiting;
    boss.open_walls(&mut solids);
    clear(&mut commands, &props);
    foe.starve();
    body.velocity = Vec2::ZERO;
    transform.translation = boss.home.extend(transform.translation.z);
    tunes.write(Tune::Level);
}

fn clear(commands: &mut Commands, props: &Query<Entity, With<ArenaProp>>) {
    for entity in props {
        commands.entity(entity).despawn();
    }
}

fn spawn_bar(commands: &mut Commands, title: &'static str) {
    commands
        .spawn((
            Bar,
            ArenaProp,
            Sprite::from_color(INK, BAR_SIZE + Vec2::splat(8.0)),
            Transform::from_xyz(0.0, 0.0, 90.0),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|bar| {
            bar.spawn((
                BarFill,
                Sprite::from_color(Color::srgb(1.0, 0.45, 0.24), BAR_SIZE),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-BAR_SIZE.x / 2.0, 0.0, 0.1),
            ));
            bar.spawn((BossName, label(title, 22.0, vec3(0.0, 28.0, 0.2))));
        });
}

fn pin_bar(
    language: Res<Language>,
    gaze: Res<Gaze>,
    boss: Single<(&Foe, Has<Shogun>), With<Boss>>,
    mut name: Single<&mut Text2d, With<BossName>>,
    mut bar: Single<&mut Transform, With<Bar>>,
    mut fill: Single<&mut Sprite, With<BarFill>>,
) {
    let (foe, is_shogun) = *boss;
    if is_shogun {
        let prompt = if foe.is_guarded {
            language.text(phrase(
                "Kurogane   /   Guard up! Bat back the rice",
                "Kurogane   /   Osłona! Odbijaj ryż",
            ))
        } else {
            language.text(phrase(
                "Kurogane   /   Overheated! Slash now",
                "Kurogane   /   Przegrzany! Teraz tnij!",
            ))
        };
        if name.0 != prompt {
            name.0 = prompt.to_owned();
        }
        fill.color = if foe.is_guarded {
            Color::srgb(0.65, 0.73, 0.9)
        } else {
            Color::srgb(1.0, 0.74, 0.15)
        };
    }
    bar.translation = (gaze.0 + Vec2::Y * BAR_RISE).extend(bar.translation.z);
    fill.custom_size = Some(vec2(BAR_SIZE.x * foe.hunger(), BAR_SIZE.y));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::combat::{Bump, bump_hero};
    use crate::game::foe::Grit;
    use crate::game::hero::MAX_ONIGIRI;

    #[test]
    fn shogun_hint_tracks_the_guard_on_the_bar() {
        let mut app = App::new();
        app.insert_resource(Language::Polish)
            .init_resource::<Gaze>()
            .add_systems(Update, pin_bar);
        let world = app.world_mut();
        let boss = world
            .spawn((
                Boss::new(Vec2::ZERO, phrase("Shogun", "Szogun")),
                Shogun::default(),
                Foe::new(1, Grit::Steadfast),
            ))
            .id();
        spawn_bar(&mut world.commands(), "Kurogane");
        world.flush();
        for (guarded, hint) in [(true, "Odbijaj ryż"), (false, "Teraz tnij")] {
            app.world_mut()
                .get_mut::<Foe>(boss)
                .expect("boss")
                .is_guarded = guarded;
            app.update();
            let world = app.world_mut();
            let name = world
                .query_filtered::<&Text2d, With<BossName>>()
                .single(world)
                .expect("one boss bar");
            assert!(name.0.contains(hint));
        }
    }

    #[test]
    fn final_serving_cancels_the_last_hit_and_clears_the_arena() {
        let mut app = App::new();
        app.init_resource::<HitStop>()
            .init_resource::<Shake>()
            .init_resource::<Solids>()
            .add_message::<Bump>()
            .add_message::<Burst>()
            .add_message::<Tune>()
            .add_message::<Sound>()
            .add_systems(Update, (win, bump_hero).chain());
        let world = app.world_mut();
        let player = world
            .spawn((Hero::default(), Hero::body(), Transform::default()))
            .id();
        let shot = world.spawn(ArenaProp).id();
        let mut boss = Boss::new(Vec2::ZERO, phrase("Boss", "Szef"));
        boss.fight = Fight::On;
        world.resource_mut::<Solids>().0.extend(boss.walls());
        let mut foe = Foe::new(1, Grit::Steadfast);
        foe.feed(1);
        world.spawn((boss, foe, Transform::default()));
        world.write_message(Bump { from: Vec2::X });
        app.update();
        let world = app.world();
        assert_eq!(
            world.get::<Hero>(player).expect("hero remains").onigiri,
            MAX_ONIGIRI
        );
        assert!(world.get_entity(shot).is_err());
        assert!(world.resource::<Solids>().0.is_empty());
    }
}
