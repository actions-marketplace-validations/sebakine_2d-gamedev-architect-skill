//! Core domain types and tuning constants for SOLARIS BREACH.

use crate::domain::map::Vec2d;

pub const PLAYER_MAX_HP: i32 = 5;
pub const PLAYER_RADIUS: f32 = 0.52;
pub const PLAYER_SPEED: f32 = 7.4;
pub const DASH_SPEED: f32 = 19.5;
pub const DASH_DURATION: f32 = 0.16;
pub const DASH_COOLDOWN: f32 = 0.85;
pub const PLAYER_IFRAME_DURATION: f32 = 0.60;
pub const FIRE_COOLDOWN: f32 = 0.22;
pub const PLAYER_BOLT_SPEED: f32 = 28.0;
pub const DEMON_BOLT_SPEED: f32 = 11.5;
pub const DEMON_MAX_HP: i32 = 3;
pub const DEMON_RADIUS: f32 = 0.68;
pub const SEAL_PICKUP_RADIUS: f32 = 1.25;
pub const GATE_TRIGGER_RADIUS: f32 = 1.75;
pub const GATE_REJECT_COOLDOWN: f32 = 0.90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemonPhase {
    Patrol,
    Telegraph,
    Cooldown,
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub pos: Vec2d,
    /// Yaw in radians; 0.0 faces North (-Z), positive turns left (CCW).
    pub yaw: f32,
    pub hp: i32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub dash_dir: Vec2d,
    pub iframe_timer: f32,
    pub fire_cooldown: f32,
    pub recoil: f32,
    pub bob_phase: f32,
    pub speed_ratio: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Demon {
    pub id: u32,
    pub pos: Vec2d,
    pub home: Vec2d,
    pub hp: i32,
    pub phase: DemonPhase,
    pub phase_timer: f32,
    pub hit_flash: f32,
    pub strafe_sign: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seal {
    pub id: u32,
    pub pos: Vec2d,
    pub collected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub id: u32,
    pub pos: Vec2d,
    pub vel: Vec2d,
    pub from_player: bool,
    pub ttl: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerAction {
    /// Forward (+1) / Backward (-1) in player view space.
    pub forward: f32,
    /// Right (+1) / Left (-1) strafe in player view space.
    pub strafe: f32,
    /// Delta yaw in radians applied this tick.
    pub yaw_delta: f32,
    pub fire_pressed: bool,
    pub dash_pressed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimEvent {
    PlayerFired,
    PlayerDashed,
    DemonHit(u32),
    DemonKilled(u32),
    PlayerDamaged(i32),
    PlayerDied,
    SealCollected(usize),
    GateUnsealed,
    GateRejected(usize),
    Victory,
    Reset,
}
