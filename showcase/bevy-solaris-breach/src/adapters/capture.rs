//! Optional GPU screenshot capture mode (`--capture-shots DIR`) for visual QA verification.

use bevy::{
    app::AppExit,
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};
use std::path::PathBuf;

use crate::{
    app::SimResource,
    domain::{
        map::{tile_center, Vec2d},
        sim::{DemonPhase, Projectile},
    },
};

#[derive(Resource)]
pub struct CapturePlan {
    pub out_dir: PathBuf,
    pub step: usize,
    pub wait_frames: u32,
}

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, drive_capture);
    }
}

fn drive_capture(
    mut commands: Commands,
    plan: Option<ResMut<CapturePlan>>,
    mut sim: ResMut<SimResource>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut plan) = plan else {
        return;
    };

    if plan.wait_frames > 0 {
        plan.wait_frames -= 1;
        return;
    }

    match plan.step {
        // Shot 1: Entrance sanctum looking north at the glowing Solar Seal and twin torch braziers.
        0 => {
            sim.world.reset();
            sim.world.player.pos = Vec2d::new(tile_center(7, 13).x, tile_center(7, 13).z + 0.65);
            sim.world.player.yaw = 0.0;
            sim.world.player.recoil = 0.0;
            plan.step = 1;
            plan.wait_frames = 22;
        }
        1 => {
            let path = plan.out_dir.join("solaris_01_corridor.png");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            plan.step = 2;
            plan.wait_frames = 8;
        }
        // Shot 2: Mid-citadel combat facing the horned Obsidian Demon Sentinel + streaking cyan bolt.
        2 => {
            sim.world.reset();
            sim.world.seals[2].collected = true;
            sim.world.player.pos =
                Vec2d::new(tile_center(7, 7).x + 0.70, tile_center(7, 7).z + 0.15);
            sim.world.player.yaw = std::f32::consts::FRAC_PI_2;
            sim.world.player.recoil = 0.68;
            sim.world.demons[1].pos = Vec2d::new(tile_center(5, 7).x - 0.15, tile_center(5, 7).z);
            sim.world.demons[1].phase = DemonPhase::Telegraph;
            sim.world.projectiles = vec![Projectile {
                id: 901,
                pos: Vec2d::new(tile_center(6, 7).x + 0.65, tile_center(6, 7).z - 0.38),
                vel: Vec2d::new(-24.0, 0.0),
                from_player: true,
                ttl: 1.5,
            }];
            plan.step = 3;
            plan.wait_frames = 10;
        }
        3 => {
            let path = plan.out_dir.join("solaris_02_combat.png");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            plan.step = 4;
            plan.wait_frames = 8;
        }
        // Shot 3: Northern Sanctum facing the unsealed Extraction Portal Gate (3/3 seals).
        4 => {
            sim.world.reset();
            for seal in &mut sim.world.seals {
                seal.collected = true;
            }
            sim.world.gate_unlocked = true;
            sim.world.demons[0].phase = DemonPhase::Dead;
            sim.world.player.pos = Vec2d::new(tile_center(7, 3).x, tile_center(7, 3).z + 0.65);
            sim.world.player.yaw = 0.0;
            sim.world.player.recoil = 0.0;
            plan.step = 5;
            plan.wait_frames = 12;
        }
        5 => {
            let path = plan.out_dir.join("solaris_03_portal.png");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            plan.step = 6;
            plan.wait_frames = 10;
        }
        _ => {
            exit.write(AppExit::Success);
        }
    }
}
