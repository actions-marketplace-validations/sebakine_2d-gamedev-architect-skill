//! Pure deterministic simulation for SOLARIS BREACH (no GPU, audio, or windowing dependencies).

use crate::domain::map::{CitadelMap, Vec2d};
pub use crate::domain::types::*;

#[derive(Clone, Debug)]
pub struct SimWorld {
    pub map: CitadelMap,
    pub state: RunState,
    pub player: Player,
    pub demons: Vec<Demon>,
    pub seals: Vec<Seal>,
    pub projectiles: Vec<Projectile>,
    pub gate_unlocked: bool,
    pub gate_reject_timer: f32,
    pub elapsed: f32,
    pub hitstop_timer: f32,
    pub trauma: f32,
    pub next_projectile_id: u32,
    pub events: Vec<SimEvent>,
}

impl Default for SimWorld {
    fn default() -> Self {
        Self::new(CitadelMap::standard())
    }
}

impl SimWorld {
    pub fn new(map: CitadelMap) -> Self {
        let mut world = Self {
            player: Self::initial_player(map.player_spawn),
            demons: Self::initial_demons(&map),
            seals: Self::initial_seals(&map),
            map,
            state: RunState::Playing,
            projectiles: Vec::new(),
            gate_unlocked: false,
            gate_reject_timer: 0.0,
            elapsed: 0.0,
            hitstop_timer: 0.0,
            trauma: 0.0,
            next_projectile_id: 1,
            events: Vec::new(),
        };
        world.events.clear();
        world
    }

    fn initial_player(spawn: Vec2d) -> Player {
        Player {
            pos: spawn,
            yaw: 0.0,
            hp: PLAYER_MAX_HP,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            dash_dir: Vec2d::new(0.0, -1.0),
            iframe_timer: 0.0,
            fire_cooldown: 0.0,
            recoil: 0.0,
            bob_phase: 0.0,
            speed_ratio: 0.0,
        }
    }

    fn initial_demons(map: &CitadelMap) -> Vec<Demon> {
        map.demon_spawns
            .iter()
            .enumerate()
            .map(|(idx, &pos)| Demon {
                id: idx as u32 + 1,
                pos,
                home: pos,
                hp: DEMON_MAX_HP,
                phase: DemonPhase::Patrol,
                phase_timer: 0.7 + idx as f32 * 0.25,
                hit_flash: 0.0,
                strafe_sign: if idx % 2 == 0 { 1.0 } else { -1.0 },
            })
            .collect()
    }

    fn initial_seals(map: &CitadelMap) -> Vec<Seal> {
        map.seal_spawns
            .iter()
            .enumerate()
            .map(|(idx, &pos)| Seal {
                id: idx as u32 + 1,
                pos,
                collected: false,
            })
            .collect()
    }

    pub fn reset(&mut self) {
        self.state = RunState::Playing;
        self.player = Self::initial_player(self.map.player_spawn);
        self.demons = Self::initial_demons(&self.map);
        self.seals = Self::initial_seals(&self.map);
        self.projectiles.clear();
        self.gate_unlocked = false;
        self.gate_reject_timer = 0.0;
        self.elapsed = 0.0;
        self.hitstop_timer = 0.0;
        self.trauma = 0.0;
        self.next_projectile_id = 1;
        self.events.push(SimEvent::Reset);
    }

    pub fn collected_seals(&self) -> usize {
        self.seals.iter().filter(|s| s.collected).count()
    }

    pub fn total_seals(&self) -> usize {
        self.seals.len()
    }

    pub fn alive_demons(&self) -> usize {
        self.demons
            .iter()
            .filter(|d| d.phase != DemonPhase::Dead)
            .count()
    }

    pub fn forward_vec(&self) -> Vec2d {
        Vec2d::new(-self.player.yaw.sin(), -self.player.yaw.cos())
    }

    pub fn right_vec(&self) -> Vec2d {
        Vec2d::new(self.player.yaw.cos(), -self.player.yaw.sin())
    }

    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn step(&mut self, dt: f32, action: PlayerAction) {
        if dt <= 0.0 {
            return;
        }
        self.elapsed += dt;
        self.trauma = (self.trauma - dt * 2.4).max(0.0);
        self.player.recoil = (self.player.recoil - dt * 5.8).max(0.0);
        self.gate_reject_timer = (self.gate_reject_timer - dt).max(0.0);

        if self.state != RunState::Playing {
            return;
        }
        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt).max(0.0);
            return;
        }

        self.step_player(dt, action);
        self.step_demons(dt);
        self.step_projectiles(dt);
        self.step_seals_and_gate();
    }

    fn step_player(&mut self, dt: f32, action: PlayerAction) {
        self.player.yaw += action.yaw_delta;
        self.player.dash_cooldown = (self.player.dash_cooldown - dt).max(0.0);
        self.player.iframe_timer = (self.player.iframe_timer - dt).max(0.0);
        self.player.fire_cooldown = (self.player.fire_cooldown - dt).max(0.0);

        let fwd = self.forward_vec();
        let right = self.right_vec();
        let wish = Vec2d::new(
            fwd.x * action.forward + right.x * action.strafe,
            fwd.z * action.forward + right.z * action.strafe,
        )
        .normalized();

        if action.dash_pressed && self.player.dash_cooldown <= 0.0 && self.player.dash_timer <= 0.0
        {
            self.player.dash_timer = DASH_DURATION;
            self.player.dash_cooldown = DASH_COOLDOWN;
            self.player.iframe_timer = self.player.iframe_timer.max(DASH_DURATION + 0.06);
            self.player.dash_dir = if wish.length_sq() > 0.01 { wish } else { fwd };
            self.trauma = (self.trauma + 0.14).min(1.0);
            self.events.push(SimEvent::PlayerDashed);
        }

        let (move_dir, speed) = if self.player.dash_timer > 0.0 {
            self.player.dash_timer = (self.player.dash_timer - dt).max(0.0);
            (self.player.dash_dir, DASH_SPEED)
        } else {
            (wish, PLAYER_SPEED)
        };

        let delta = Vec2d::new(move_dir.x * speed * dt, move_dir.z * speed * dt);
        let prev = self.player.pos;
        self.player.pos = self.map.move_with_slide(prev, delta, PLAYER_RADIUS);
        let moved = self.player.pos.dist(prev) / dt;
        self.player.speed_ratio = (moved / PLAYER_SPEED).clamp(0.0, 1.5);
        if self.player.speed_ratio > 0.1 {
            self.player.bob_phase += dt * 9.5 * self.player.speed_ratio.min(1.2);
        }

        if action.fire_pressed && self.player.fire_cooldown <= 0.0 {
            self.player.fire_cooldown = FIRE_COOLDOWN;
            self.player.recoil = 1.0;
            self.trauma = (self.trauma + 0.18).min(1.0);
            let muzzle = Vec2d::new(
                self.player.pos.x + fwd.x * 0.65,
                self.player.pos.z + fwd.z * 0.65,
            );
            let id = self.next_projectile_id;
            self.next_projectile_id += 1;
            self.projectiles.push(Projectile {
                id,
                pos: muzzle,
                vel: Vec2d::new(fwd.x * PLAYER_BOLT_SPEED, fwd.z * PLAYER_BOLT_SPEED),
                from_player: true,
                ttl: 1.8,
            });
            self.events.push(SimEvent::PlayerFired);
        }
    }

    fn step_demons(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let mut spawned = Vec::new();
        for demon in &mut self.demons {
            if demon.phase == DemonPhase::Dead {
                continue;
            }
            demon.hit_flash = (demon.hit_flash - dt * 4.5).max(0.0);
            let to_player = Vec2d::new(player_pos.x - demon.pos.x, player_pos.z - demon.pos.z);
            let dist = to_player.length();
            let can_see = dist < 16.5 && self.map.has_line_of_sight(demon.pos, player_pos);

            match demon.phase {
                DemonPhase::Patrol => {
                    demon.phase_timer -= dt;
                    if can_see {
                        let dir = to_player.normalized();
                        let side =
                            Vec2d::new(-dir.z * demon.strafe_sign, dir.x * demon.strafe_sign);
                        let move_vec = if dist > 7.5 {
                            Vec2d::new(dir.x * 2.2 + side.x * 1.1, dir.z * 2.2 + side.z * 1.1)
                        } else if dist < 4.0 {
                            Vec2d::new(-dir.x * 1.5 + side.x * 1.8, -dir.z * 1.5 + side.z * 1.8)
                        } else {
                            Vec2d::new(side.x * 1.9, side.z * 1.9)
                        };
                        demon.pos = self.map.move_with_slide(
                            demon.pos,
                            Vec2d::new(move_vec.x * dt, move_vec.z * dt),
                            DEMON_RADIUS,
                        );
                        if demon.phase_timer <= 0.0 {
                            demon.phase = DemonPhase::Telegraph;
                            demon.phase_timer = 0.55;
                        }
                    } else if demon.phase_timer <= 0.0 {
                        demon.strafe_sign = -demon.strafe_sign;
                        demon.phase_timer = 1.1;
                    }
                }
                DemonPhase::Telegraph => {
                    demon.phase_timer -= dt;
                    if demon.phase_timer <= 0.0 {
                        if can_see {
                            let dir = to_player.normalized();
                            spawned.push((
                                Vec2d::new(demon.pos.x + dir.x * 0.7, demon.pos.z + dir.z * 0.7),
                                Vec2d::new(dir.x * DEMON_BOLT_SPEED, dir.z * DEMON_BOLT_SPEED),
                            ));
                        }
                        demon.phase = DemonPhase::Cooldown;
                        demon.phase_timer = 1.35;
                        demon.strafe_sign = -demon.strafe_sign;
                    }
                }
                DemonPhase::Cooldown => {
                    demon.phase_timer -= dt;
                    if demon.phase_timer <= 0.0 {
                        demon.phase = DemonPhase::Patrol;
                        demon.phase_timer = 0.85;
                    }
                }
                DemonPhase::Dead => {}
            }
        }

        for (pos, vel) in spawned {
            let id = self.next_projectile_id;
            self.next_projectile_id += 1;
            self.projectiles.push(Projectile {
                id,
                pos,
                vel,
                from_player: false,
                ttl: 2.6,
            });
        }
    }

    fn step_projectiles(&mut self, dt: f32) {
        let mut surviving = Vec::with_capacity(self.projectiles.len());
        let pending = std::mem::take(&mut self.projectiles);
        for mut proj in pending {
            proj.ttl -= dt;
            if proj.ttl <= 0.0 {
                continue;
            }
            proj.pos.x += proj.vel.x * dt;
            proj.pos.z += proj.vel.z * dt;
            if self.map.is_solid_world(proj.pos) {
                continue;
            }

            if proj.from_player {
                let mut hit = false;
                for demon in &mut self.demons {
                    if demon.phase == DemonPhase::Dead {
                        continue;
                    }
                    if proj.pos.dist(demon.pos) <= DEMON_RADIUS + 0.35 {
                        hit = true;
                        demon.hp -= 1;
                        demon.hit_flash = 1.0;
                        let push = proj.vel.normalized();
                        demon.pos = self.map.move_with_slide(
                            demon.pos,
                            Vec2d::new(push.x * 0.45, push.z * 0.45),
                            DEMON_RADIUS,
                        );
                        if demon.hp <= 0 {
                            demon.hp = 0;
                            demon.phase = DemonPhase::Dead;
                            self.hitstop_timer = 0.045;
                            self.trauma = (self.trauma + 0.38).min(1.0);
                            self.events.push(SimEvent::DemonKilled(demon.id));
                        } else {
                            self.hitstop_timer = 0.025;
                            self.trauma = (self.trauma + 0.22).min(1.0);
                            self.events.push(SimEvent::DemonHit(demon.id));
                        }
                        break;
                    }
                }
                if !hit {
                    surviving.push(proj);
                }
            } else if proj.pos.dist(self.player.pos) <= PLAYER_RADIUS + 0.32 {
                self.damage_player(1);
            } else {
                surviving.push(proj);
            }
        }
        self.projectiles = surviving;
    }

    pub fn damage_player(&mut self, amount: i32) -> bool {
        if self.state != RunState::Playing || self.player.iframe_timer > 0.0 || amount <= 0 {
            return false;
        }
        self.player.hp = (self.player.hp - amount).max(0);
        self.player.iframe_timer = PLAYER_IFRAME_DURATION;
        self.trauma = (self.trauma + 0.48).min(1.0);
        self.events.push(SimEvent::PlayerDamaged(self.player.hp));
        if self.player.hp == 0 {
            self.state = RunState::Lost;
            self.events.push(SimEvent::PlayerDied);
        }
        true
    }

    fn step_seals_and_gate(&mut self) {
        let mut newly_collected = 0usize;
        for seal in &mut self.seals {
            if !seal.collected && self.player.pos.dist(seal.pos) <= SEAL_PICKUP_RADIUS {
                seal.collected = true;
                newly_collected += 1;
            }
        }
        if newly_collected > 0 {
            let count = self.collected_seals();
            self.events.push(SimEvent::SealCollected(count));
            if count == self.total_seals() && !self.gate_unlocked {
                self.gate_unlocked = true;
                self.events.push(SimEvent::GateUnsealed);
            }
        }

        if self.player.pos.dist(self.map.gate_pos) <= GATE_TRIGGER_RADIUS {
            self.try_trigger_gate();
        }
    }

    /// Attempt to extract through the northern gate. Strictly enforces the 3-seal prerequisite.
    pub fn try_trigger_gate(&mut self) -> bool {
        if self.state != RunState::Playing {
            return false;
        }
        if self.gate_unlocked && self.collected_seals() == self.total_seals() {
            self.state = RunState::Won;
            self.events.push(SimEvent::Victory);
            true
        } else {
            if self.gate_reject_timer <= 0.0 {
                self.gate_reject_timer = GATE_REJECT_COOLDOWN;
                self.events
                    .push(SimEvent::GateRejected(self.collected_seals()));
            }
            false
        }
    }
}
