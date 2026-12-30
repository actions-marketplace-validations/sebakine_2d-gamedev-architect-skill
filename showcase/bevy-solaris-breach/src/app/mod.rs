//! Headless Bevy 0.17 simulation bridge (`MinimalPlugins`-safe).

use bevy::prelude::*;

use crate::domain::sim::{PlayerAction, SimEvent, SimWorld};

pub const FIXED_HZ: f64 = 64.0;

#[derive(Resource, Default)]
pub struct SimResource {
    pub world: SimWorld,
}

#[derive(Resource, Default)]
pub struct InputBuffer {
    pub forward: f32,
    pub strafe: f32,
    pub yaw_delta: f32,
    pub fire_edge: bool,
    pub fire_held: bool,
    pub dash_edge: bool,
    pub reset_edge: bool,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimEventMessage(pub SimEvent);

pub struct SolarisCorePlugin;

impl Plugin for SolarisCorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .init_resource::<SimResource>()
            .init_resource::<InputBuffer>()
            .add_message::<SimEventMessage>()
            .add_systems(FixedUpdate, step_simulation);
    }
}

pub fn step_simulation(
    time: Res<Time<Fixed>>,
    mut input: ResMut<InputBuffer>,
    mut sim: ResMut<SimResource>,
    mut writer: MessageWriter<SimEventMessage>,
) {
    if input.reset_edge {
        input.reset_edge = false;
        input.fire_edge = false;
        input.dash_edge = false;
        input.yaw_delta = 0.0;
        sim.world.reset();
        for ev in sim.world.drain_events() {
            writer.write(SimEventMessage(ev));
        }
        return;
    }

    let action = PlayerAction {
        forward: input.forward,
        strafe: input.strafe,
        yaw_delta: std::mem::take(&mut input.yaw_delta),
        fire_pressed: std::mem::take(&mut input.fire_edge) || input.fire_held,
        dash_pressed: std::mem::take(&mut input.dash_edge),
    };

    sim.world.step(time.delta_secs(), action);
    for ev in sim.world.drain_events() {
        writer.write(SimEventMessage(ev));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sim::RunState;
    use std::time::Duration;

    #[test]
    fn minimal_plugins_fixed_step_consumes_edge_once_across_zero_and_two_ticks() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, SolarisCorePlugin));

        // Frame 1: 0 ms elapsed -> zero FixedUpdate ticks; buffered edge stays armed.
        app.world_mut().resource_mut::<InputBuffer>().dash_edge = true;
        app.update();
        assert!(app.world().resource::<InputBuffer>().dash_edge);

        // Advance two full fixed ticks (32 ms at 64 Hz): dash consumes exactly once.
        let mut time = app.world_mut().resource_mut::<Time<Fixed>>();
        time.advance_by(Duration::from_millis(16));
        app.world_mut().run_schedule(FixedUpdate);
        assert!(!app.world().resource::<InputBuffer>().dash_edge);

        let mut time = app.world_mut().resource_mut::<Time<Fixed>>();
        time.advance_by(Duration::from_millis(16));
        app.world_mut().run_schedule(FixedUpdate);

        let world = &app.world().resource::<SimResource>().world;
        assert_eq!(world.state, RunState::Playing);
        assert!(world.player.dash_cooldown > 0.0);
    }

    #[test]
    fn minimal_plugins_reset_edge_restores_world_cleanly() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, SolarisCorePlugin));
        {
            let mut sim = app.world_mut().resource_mut::<SimResource>();
            sim.world.seals[0].collected = true;
            sim.world.damage_player(2);
            assert_eq!(sim.world.player.hp, 3);
        }
        app.world_mut().resource_mut::<InputBuffer>().reset_edge = true;
        app.world_mut().run_schedule(FixedUpdate);

        let sim = app.world().resource::<SimResource>();
        assert_eq!(sim.world.player.hp, 5);
        assert_eq!(sim.world.collected_seals(), 0);
        assert!(!sim.world.gate_unlocked);
    }
}
