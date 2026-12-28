use bevy::prelude::*;

use super::Step;
use super::body::{Body, Solids};
use super::controls::Controls;
use super::effects::Burst;
use super::rig::Rig;
use super::sound::Sound;

pub const STANDING_HEIGHT: f32 = 82.0;
const SLIDING_HEIGHT: f32 = 40.0;
const WIDTH: f32 = 32.0;

const RUN_SPEED: f32 = 345.0;
const STICKY_SPEED: f32 = 130.0;
const GROUND_GRIP: f32 = 14.0;
const AIR_GRIP: f32 = 7.0;

const JUMP_SPEED: f32 = 815.0;
const AIR_JUMP_SPEED: f32 = 725.0;
const RISING_GRAVITY: f32 = 2000.0;
const FALLING_GRAVITY: f32 = 2700.0;
const RELEASED_GRAVITY: f32 = 4600.0;
const TERMINAL_SPEED: f32 = 980.0;
const COYOTE_SECONDS: f32 = 0.1;
const JUMP_BUFFER_SECONDS: f32 = 0.13;
const ACTION_BUFFER_SECONDS: f32 = 0.11;

pub const DOUBLE_JUMP_HEIGHT: f32 = 220.0;
pub const DOUBLE_JUMP_REACH: f32 = 330.0;

const SLIDE_SPEED: f32 = 590.0;
pub const SLIDE_SECONDS: f32 = 0.42;
pub const SLASH_SECONDS: f32 = 0.24;
const SLASH_LUNGE: f32 = 210.0;
const THROW_SECONDS: f32 = 0.2;
const HURT_SECONDS: f32 = 0.32;
const COMBO_WINDOW: f32 = 0.45;
const COMBO_LENGTH: u8 = 3;
pub const MAX_ONIGIRI: u8 = 5;
const MERCY_SECONDS: f32 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Free,
    Sliding { elapsed: f32 },
    Slashing { elapsed: f32, swing: u8 },
    Throwing { elapsed: f32 },
    Hurt { elapsed: f32 },
    Fainted { elapsed: f32 },
}

#[derive(Component, Debug)]
pub struct Hero {
    pub facing: f32,
    pub action: Action,
    pub onigiri: u8,
    pub has_chopsticks: bool,
    pub mercy: f32,
    pub sticky: f32,
    coyote: f32,
    jump_buffer: f32,
    has_air_jump: bool,
    is_bouncing: bool,
    combo_timeout: f32,
    next_swing: u8,
    queued: Option<(Request, f32)>,
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            facing: 1.0,
            action: Action::Free,
            onigiri: MAX_ONIGIRI,
            has_chopsticks: false,
            mercy: 0.0,
            sticky: 0.0,
            coyote: 0.0,
            jump_buffer: 0.0,
            has_air_jump: true,
            is_bouncing: false,
            combo_timeout: 0.0,
            next_swing: 0,
            queued: None,
        }
    }
}

#[derive(Message, Debug, Clone, Copy)]
pub struct ThrowChopsticks {
    pub from: Vec2,
    pub facing: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    Slash,
    Slide,
    Throw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leap {
    Ground,
    Air,
}

impl Hero {
    pub fn body() -> Body {
        Body::new(WIDTH, STANDING_HEIGHT)
    }

    pub fn is_fainted(&self) -> bool {
        matches!(self.action, Action::Fainted { .. })
    }

    pub fn is_vulnerable(&self) -> bool {
        self.mercy <= 0.0 && !self.is_fainted()
    }

    pub fn bounce(&mut self) {
        self.is_bouncing = true;
        self.has_air_jump = true;
        self.coyote = 0.0;
    }

    pub fn take_hit(&mut self) {
        self.queued = None;
        self.jump_buffer = 0.0;
        self.is_bouncing = false;
        self.onigiri = self.onigiri.saturating_sub(1);
        self.mercy = MERCY_SECONDS;
        self.action = if self.onigiri == 0 {
            Action::Fainted { elapsed: 0.0 }
        } else {
            Action::Hurt { elapsed: 0.0 }
        };
    }

    fn is_in_control(&self) -> bool {
        !matches!(self.action, Action::Hurt { .. } | Action::Fainted { .. })
    }

    fn tick(&mut self, seconds: f32, is_grounded: bool) {
        self.mercy -= seconds;
        self.sticky -= seconds;
        self.jump_buffer -= seconds;
        self.combo_timeout -= seconds;
        self.coyote = if is_grounded {
            COYOTE_SECONDS
        } else {
            self.coyote - seconds
        };
        if is_grounded {
            self.has_air_jump = true;
        }
        if self.combo_timeout <= 0.0 {
            self.next_swing = 0;
        }
        self.action = self.action.after(seconds);
    }

    fn take_leap(&mut self) -> Option<Leap> {
        if self.jump_buffer <= 0.0 {
            return None;
        }
        let leap = if self.coyote > 0.0 {
            Leap::Ground
        } else if self.has_air_jump {
            self.has_air_jump = false;
            Leap::Air
        } else {
            return None;
        };
        self.jump_buffer = 0.0;
        self.coyote = 0.0;
        self.is_bouncing = false;
        Some(leap)
    }

    fn request(&mut self, controls: &Controls, seconds: f32) {
        let fresh = if controls.slash {
            Some(Request::Slash)
        } else if controls.slide {
            Some(Request::Slide)
        } else if controls.throw && self.has_chopsticks {
            Some(Request::Throw)
        } else {
            None
        };
        self.queued = fresh
            .map(|request| (request, ACTION_BUFFER_SECONDS))
            .or_else(|| {
                self.queued.and_then(|(request, left)| {
                    (left > seconds).then_some((request, left - seconds))
                })
            });
    }

    fn take_request(&mut self, grounded: bool) -> Option<Request> {
        let (request, _) = self.queued?;
        let ready = match request {
            Request::Slash => {
                !matches!(self.action, Action::Slashing { elapsed, .. } if elapsed < SLASH_SECONDS * 0.7)
            }
            Request::Slide => grounded && !matches!(self.action, Action::Sliding { .. }),
            Request::Throw => self.action == Action::Free,
        };
        if !ready || !self.is_in_control() {
            return None;
        }
        self.queued = None;
        Some(request)
    }

    fn start_slash(&mut self) {
        self.action = Action::Slashing {
            elapsed: 0.0,
            swing: self.next_swing,
        };
        self.next_swing = (self.next_swing + 1) % COMBO_LENGTH;
        self.combo_timeout = COMBO_WINDOW;
    }

    fn target_speed(&self, direction: f32) -> f32 {
        match self.action {
            Action::Sliding { .. } => self.facing * SLIDE_SPEED,
            Action::Slashing { elapsed, .. } if elapsed < 0.1 => self.facing * SLASH_LUNGE,
            _ if self.sticky > 0.0 => direction * STICKY_SPEED,
            _ => direction * RUN_SPEED,
        }
    }
}

impl Action {
    fn after(self, seconds: f32) -> Self {
        let advance = |elapsed: f32, limit: f32| Some(elapsed + seconds).filter(|now| *now < limit);
        let next = match self {
            Self::Free => None,
            Self::Sliding { elapsed } => {
                advance(elapsed, SLIDE_SECONDS).map(|elapsed| Self::Sliding { elapsed })
            }
            Self::Slashing { elapsed, swing } => {
                advance(elapsed, SLASH_SECONDS).map(|elapsed| Self::Slashing { elapsed, swing })
            }
            Self::Throwing { elapsed } => {
                advance(elapsed, THROW_SECONDS).map(|elapsed| Self::Throwing { elapsed })
            }
            Self::Hurt { elapsed } => {
                advance(elapsed, HURT_SECONDS).map(|elapsed| Self::Hurt { elapsed })
            }
            Self::Fainted { elapsed } => Some(Self::Fainted {
                elapsed: elapsed + seconds,
            }),
        };
        next.unwrap_or(Self::Free)
    }
}

pub fn plugin(app: &mut App) {
    app.add_message::<ThrowChopsticks>()
        .add_systems(Update, (choose_action, leap).chain().in_set(Step::Think))
        .add_systems(Update, travel.in_set(Step::Move));
}

fn choose_action(
    time: Res<Time>,
    controls: Res<Controls>,
    solids: Res<Solids>,
    player: Single<(&mut Hero, &mut Body, &Transform)>,
    mut throws: MessageWriter<ThrowChopsticks>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut hero, mut body, transform) = player.into_inner();
    let feet = transform.translation.truncate();
    let was_sliding = matches!(hero.action, Action::Sliding { .. });
    hero.tick(time.delta_secs(), body.is_grounded);

    hero.request(&controls, time.delta_secs());
    let is_sliding = matches!(hero.action, Action::Sliding { .. });
    if was_sliding && !is_sliding && !has_headroom(feet, &solids) {
        hero.action = Action::Sliding {
            elapsed: SLIDE_SECONDS * 0.6,
        };
    }
    if hero.is_in_control() {
        if controls.direction != 0.0 && !is_sliding {
            hero.facing = controls.direction.signum();
        }
        start_requested_action(&mut hero, body.is_grounded, feet, &mut throws, &mut sounds);
    }
    body.size.y = match hero.action {
        Action::Sliding { .. } => SLIDING_HEIGHT,
        _ => STANDING_HEIGHT,
    };
}

fn start_requested_action(
    hero: &mut Hero,
    is_grounded: bool,
    feet: Vec2,
    throws: &mut MessageWriter<ThrowChopsticks>,
    sounds: &mut MessageWriter<Sound>,
) {
    let Some(request) = hero.take_request(is_grounded) else {
        return;
    };
    sounds.write(match request {
        Request::Slash => {
            hero.start_slash();
            Sound::Slash
        }
        Request::Slide => {
            hero.action = Action::Sliding { elapsed: 0.0 };
            Sound::Slide
        }
        Request::Throw => {
            hero.action = Action::Throwing { elapsed: 0.0 };
            throws.write(ThrowChopsticks {
                from: feet + vec2(hero.facing * 26.0, 38.0),
                facing: hero.facing,
            });
            Sound::Throw
        }
    });
}

fn has_headroom(feet: Vec2, solids: &Solids) -> bool {
    let standing = Hero::body().area(feet + Vec2::Y);
    solids
        .0
        .iter()
        .all(|solid| solid.area.intersect(standing).is_empty())
}

fn leap(
    controls: Res<Controls>,
    player: Single<(&mut Hero, &mut Body, &Transform)>,
    mut rig: Single<&mut Rig, With<super::puppet::HeroPuppet>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut hero, mut body, transform) = player.into_inner();
    if controls.jump {
        hero.jump_buffer = JUMP_BUFFER_SECONDS;
    }
    if !hero.is_in_control() {
        return;
    }
    let Some(leap) = hero.take_leap() else {
        return;
    };
    body.velocity.y = match leap {
        Leap::Ground => JUMP_SPEED,
        Leap::Air => AIR_JUMP_SPEED,
    };
    if matches!(hero.action, Action::Sliding { .. }) {
        hero.action = Action::Free;
    }
    rig.squash = vec2(0.72, 1.32);
    bursts.write(Burst::Dust(transform.translation.truncate()));
    sounds.write(Sound::Jump);
}

fn travel(
    time: Res<Time>,
    controls: Res<Controls>,
    solids: Res<Solids>,
    player: Single<(&Hero, &mut Body, &mut Transform)>,
    mut rig: Single<&mut Rig, With<super::puppet::HeroPuppet>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (hero, mut body, mut transform) = player.into_inner();
    let seconds = time.delta_secs();
    if hero.is_in_control() {
        let grip = if body.is_grounded {
            GROUND_GRIP
        } else {
            AIR_GRIP
        };
        let target = hero.target_speed(controls.direction);
        body.velocity.x.smooth_nudge(&target, grip, seconds);
    } else if body.is_grounded {
        body.velocity.x.smooth_nudge(&0.0, AIR_GRIP, seconds);
    }
    let gravity = gravity_for(body.velocity.y, controls.is_jump_held || hero.is_bouncing);
    body.velocity.y = (body.velocity.y - gravity * seconds).max(-TERMINAL_SPEED);

    let was_grounded = body.is_grounded;
    let fall_speed = -body.velocity.y;
    let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
    transform.translation = feet.extend(transform.translation.z);
    if body.is_grounded && !was_grounded && fall_speed > 260.0 {
        rig.squash = vec2(1.3, 0.72);
        bursts.write(Burst::Dust(feet));
        sounds.write(Sound::Land);
    }
}

fn gravity_for(vertical_speed: f32, is_jump_held: bool) -> f32 {
    if vertical_speed <= 0.0 {
        FALLING_GRAVITY
    } else if is_jump_held {
        RISING_GRAVITY
    } else {
        RELEASED_GRAVITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn airborne_hero() -> Hero {
        Hero {
            jump_buffer: JUMP_BUFFER_SECONDS,
            ..Hero::default()
        }
    }

    #[test]
    fn double_jump_clears_the_height_levels_rely_on() {
        let height = |speed: f32| speed * speed / (2.0 * RISING_GRAVITY);
        assert!(height(JUMP_SPEED) + height(AIR_JUMP_SPEED) >= DOUBLE_JUMP_HEIGHT);
    }

    #[test]
    fn only_one_air_jump_is_allowed_before_landing() {
        let mut hero = airborne_hero();
        assert_eq!(hero.take_leap(), Some(Leap::Air));
        hero.jump_buffer = JUMP_BUFFER_SECONDS;
        assert_eq!(hero.take_leap(), None);
    }

    #[test]
    fn jump_just_after_leaving_an_edge_counts_as_a_ground_jump() {
        let mut hero = airborne_hero();
        hero.tick(0.01, true);
        hero.tick(COYOTE_SECONDS * 0.5, false);
        hero.jump_buffer = JUMP_BUFFER_SECONDS;
        assert_eq!(hero.take_leap(), Some(Leap::Ground));
    }

    #[test]
    fn combo_cycles_and_resets_after_a_pause() {
        let mut hero = Hero::default();
        for expected in [0, 1, 2, 0] {
            hero.start_slash();
            assert!(matches!(hero.action, Action::Slashing { swing, .. } if swing == expected));
        }
        hero.tick(COMBO_WINDOW + 0.1, true);
        assert_eq!(hero.next_swing, 0);
    }

    #[test]
    fn last_onigiri_lost_makes_hero_faint() {
        let mut hero = Hero {
            onigiri: 1,
            ..Hero::default()
        };
        hero.take_hit();
        assert!(hero.is_fainted());
        assert!(!hero.is_vulnerable());
    }

    #[test]
    fn slightly_early_second_swing_fires_once() {
        let mut hero = Hero::default();
        hero.start_slash();
        hero.tick(0.10, true);
        hero.request(
            &Controls {
                slash: true,
                ..default()
            },
            0.01,
        );
        assert_eq!(hero.take_request(true), None);
        hero.tick(0.08, true);
        hero.request(&Controls::default(), 0.08);
        assert_eq!(hero.take_request(true), Some(Request::Slash));
        assert_eq!(hero.take_request(true), None);
    }

    #[test]
    fn buffered_slide_expires_before_a_late_landing() {
        let mut hero = Hero::default();
        hero.request(
            &Controls {
                slide: true,
                ..default()
            },
            0.01,
        );
        assert_eq!(hero.take_request(false), None);
        hero.request(&Controls::default(), ACTION_BUFFER_SECONDS + 0.01);
        assert_eq!(hero.take_request(true), None);
    }

    #[test]
    fn newest_intent_wins_and_locked_throws_never_queue() {
        let mut hero = Hero::default();
        hero.request(
            &Controls {
                throw: true,
                ..default()
            },
            0.01,
        );
        hero.has_chopsticks = true;
        assert_eq!(hero.take_request(true), None);
        hero.request(
            &Controls {
                slide: true,
                ..default()
            },
            0.01,
        );
        hero.request(
            &Controls {
                throw: true,
                ..default()
            },
            0.01,
        );
        assert_eq!(hero.take_request(true), Some(Request::Throw));
        assert_eq!(hero.take_request(true), None);
    }
}
