//! Deterministic headless domain tests for SOLARIS BREACH.

use solaris_breach::domain::{
    map::Vec2d,
    sim::{DemonPhase, PlayerAction, RunState, SimEvent, SimWorld, PLAYER_MAX_HP, PLAYER_RADIUS},
};

#[test]
fn negative_gate_rejects_extraction_before_all_three_seals() {
    let mut sim = SimWorld::default();
    assert_eq!(sim.total_seals(), 3);
    sim.player.pos = sim.map.gate_pos;
    assert!(!sim.try_trigger_gate());
    assert_eq!(sim.state, RunState::Playing);
    assert!(!sim.gate_unlocked);
    assert!(sim.drain_events().contains(&SimEvent::GateRejected(0)));

    sim.seals[0].collected = true;
    sim.seals[1].collected = true;
    sim.gate_reject_timer = 0.0;
    assert!(!sim.try_trigger_gate());
    assert_eq!(sim.state, RunState::Playing);
    assert!(sim.drain_events().contains(&SimEvent::GateRejected(2)));

    sim.player.pos = sim.seals[2].pos;
    sim.step(0.016, PlayerAction::default());
    assert!(sim.gate_unlocked);
    assert_eq!(sim.collected_seals(), 3);

    sim.player.pos = sim.map.gate_pos;
    sim.step(0.016, PlayerAction::default());
    assert_eq!(sim.state, RunState::Won);
    assert!(sim.drain_events().contains(&SimEvent::Victory));
}

#[test]
fn wall_collision_blocks_clipping_and_dash_respects_cooldown() {
    let mut sim = SimWorld::default();
    for _ in 0..80 {
        sim.step(
            0.016,
            PlayerAction {
                forward: -1.0,
                ..Default::default()
            },
        );
    }
    assert!(!sim.map.collides_circle(sim.player.pos, PLAYER_RADIUS));

    sim.step(
        0.016,
        PlayerAction {
            forward: 1.0,
            dash_pressed: true,
            ..Default::default()
        },
    );
    assert!(sim.drain_events().contains(&SimEvent::PlayerDashed));
    sim.step(
        0.016,
        PlayerAction {
            forward: 1.0,
            dash_pressed: true,
            ..Default::default()
        },
    );
    assert!(!sim.drain_events().contains(&SimEvent::PlayerDashed));
}

#[test]
fn combat_iframes_kill_and_double_reset_hygiene() {
    let mut sim = SimWorld::default();
    assert!(sim.damage_player(1));
    assert_eq!(sim.player.hp, PLAYER_MAX_HP - 1);
    assert!(!sim.damage_player(1));
    assert_eq!(sim.player.hp, PLAYER_MAX_HP - 1);

    let target_id = sim.demons[0].id;
    sim.player.pos = Vec2d::new(sim.demons[0].pos.x, sim.demons[0].pos.z + 2.2);
    sim.player.yaw = 0.0;
    for _ in 0..3 {
        sim.player.fire_cooldown = 0.0;
        sim.step(
            0.016,
            PlayerAction {
                fire_pressed: true,
                ..Default::default()
            },
        );
        for _ in 0..12 {
            sim.step(0.016, PlayerAction::default());
        }
    }
    assert_eq!(sim.demons[0].phase, DemonPhase::Dead);
    assert!(sim
        .drain_events()
        .contains(&SimEvent::DemonKilled(target_id)));

    for _ in 0..2 {
        sim.seals[0].collected = true;
        sim.damage_player(2);
        sim.reset();
        assert_eq!(sim.state, RunState::Playing);
        assert_eq!(sim.player.hp, PLAYER_MAX_HP);
        assert_eq!(sim.collected_seals(), 0);
        assert!(!sim.gate_unlocked);
        assert_eq!(sim.alive_demons(), 3);
        assert!(sim.projectiles.is_empty());
    }
}
