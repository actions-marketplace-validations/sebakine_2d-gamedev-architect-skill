//! Per-frame 3D presentation sync for camera bob/shake, billboards, projectiles, portal, and torches.

use bevy::prelude::*;
use std::collections::HashMap;

use crate::{
    adapters::world3d::{
        DemonBillboard, MuzzleLight, PlayerCamera, PortalGateLight, ProjectileVisual,
        SealBillboard, TorchFlame, TorchLight, WorldAssets, EYE_HEIGHT,
    },
    app::SimResource,
    domain::sim::DemonPhase,
};

pub struct Sync3dPlugin;

impl Plugin for Sync3dPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                sync_camera_and_muzzle,
                sync_demons,
                sync_seals,
                sync_portal_gate,
                sync_projectiles,
                animate_torches,
            ),
        );
    }
}

fn sync_camera_and_muzzle(
    sim: Res<SimResource>,
    mut cam_q: Query<&mut Transform, With<PlayerCamera>>,
    mut muzzle_q: Query<&mut PointLight, With<MuzzleLight>>,
) {
    let p = &sim.world.player;
    let bob_y = (p.bob_phase * 2.0).sin() * 0.045 * p.speed_ratio.min(1.0);
    let trauma = sim.world.trauma;
    let shake_x = (sim.world.elapsed * 53.0).sin() * trauma * trauma * 0.08;
    let shake_y = (sim.world.elapsed * 67.0).cos() * trauma * trauma * 0.06;
    let roll = p.bob_phase.sin() * 0.012 * p.speed_ratio.min(1.0);
    let pitch = p.recoil * 0.032;

    if let Ok(mut tf) = cam_q.single_mut() {
        tf.translation = Vec3::new(p.pos.x + shake_x, EYE_HEIGHT + bob_y + shake_y, p.pos.z);
        tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw, pitch, roll);
    }
    if let Ok(mut light) = muzzle_q.single_mut() {
        let flash = (p.recoil - 0.35).max(0.0) / 0.65;
        light.intensity = 34_000.0 + flash * 180_000.0;
        light.range = 14.0 + flash * 8.0;
    }
}

fn sync_demons(
    sim: Res<SimResource>,
    assets: Res<WorldAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut query: Query<(&DemonBillboard, &mut Transform, &mut Visibility)>,
) {
    let player_pos = sim.world.player.pos;
    let t = sim.world.elapsed;
    for (marker, mut tf, mut vis) in &mut query {
        let Some(demon) = sim.world.demons.iter().find(|d| d.id == marker.id) else {
            continue;
        };
        if demon.phase == DemonPhase::Dead {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let hover = (t * 2.8 + demon.id as f32 * 1.4).sin() * 0.14;
        tf.translation = Vec3::new(demon.pos.x, 1.55 + hover, demon.pos.z);
        let dx = player_pos.x - demon.pos.x;
        let dz = player_pos.z - demon.pos.z;
        let yaw = dx.atan2(dz);
        let scale = if demon.phase == DemonPhase::Telegraph {
            1.0 + ((t * 18.0).sin() * 0.06).abs()
        } else {
            1.0
        };
        tf.rotation = Quat::from_rotation_y(yaw);
        tf.scale = Vec3::splat(scale);

        if let Some(handle) = assets.demon_materials.get(&demon.id) {
            if let Some(mat) = materials.get_mut(handle) {
                if demon.hit_flash > 0.05 {
                    let f = demon.hit_flash;
                    mat.base_color = Color::srgb(1.0 + 0.4 * f, 1.0 + 0.3 * f, 1.0);
                    mat.emissive = LinearRgba::rgb(6.5 * f + 2.0, 4.0 * f + 0.8, 2.4 * f);
                } else if demon.phase == DemonPhase::Telegraph {
                    mat.base_color = Color::srgb(1.0, 0.90, 0.86);
                    mat.emissive = LinearRgba::rgb(6.0, 1.6, 0.45);
                } else {
                    mat.base_color = Color::WHITE;
                    mat.emissive = LinearRgba::rgb(2.6, 1.1, 0.45);
                }
            }
        }
    }
}

fn sync_seals(
    sim: Res<SimResource>,
    mut query: Query<(&SealBillboard, &mut Transform, &mut Visibility)>,
) {
    let player_pos = sim.world.player.pos;
    let t = sim.world.elapsed;
    for (marker, mut tf, mut vis) in &mut query {
        let Some(seal) = sim.world.seals.iter().find(|s| s.id == marker.id) else {
            continue;
        };
        if seal.collected {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let bob = (t * 3.1 + seal.id as f32).sin() * 0.16;
        tf.translation = Vec3::new(seal.pos.x, 1.32 + bob, seal.pos.z);
        let yaw = (player_pos.x - seal.pos.x).atan2(player_pos.z - seal.pos.z);
        tf.rotation = Quat::from_rotation_y(yaw);
    }
}

fn sync_portal_gate(
    sim: Res<SimResource>,
    assets: Res<WorldAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut light_q: Query<&mut PointLight, With<PortalGateLight>>,
) {
    let pulse = 0.85 + 0.15 * (sim.world.elapsed * 3.8).sin();
    if let Some(mat) = materials.get_mut(&assets.portal_material) {
        if sim.world.gate_unlocked {
            mat.emissive = LinearRgba::rgb(1.4 * pulse, 3.6 * pulse, 4.4 * pulse);
        } else {
            mat.emissive = LinearRgba::rgb(0.32 * pulse, 0.45 * pulse, 0.65 * pulse);
        }
    }
    if let Ok(mut light) = light_q.single_mut() {
        if sim.world.gate_unlocked {
            light.intensity = 220_000.0 * pulse;
            light.color = Color::srgb(0.38, 0.96, 1.0);
        } else {
            light.intensity = 85_000.0 * pulse;
            light.color = Color::srgb(0.45, 0.55, 0.90);
        }
    }
}

fn sync_projectiles(
    mut commands: Commands,
    sim: Res<SimResource>,
    assets: Res<WorldAssets>,
    mut existing: Query<(Entity, &ProjectileVisual, &mut Transform)>,
) {
    let mut seen = HashMap::new();
    for (entity, marker, mut tf) in &mut existing {
        if let Some(proj) = sim.world.projectiles.iter().find(|p| p.id == marker.id) {
            tf.translation = Vec3::new(proj.pos.x, 1.32, proj.pos.z);
            let yaw = proj.vel.x.atan2(proj.vel.z);
            tf.rotation =
                Quat::from_rotation_y(yaw) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            seen.insert(marker.id, entity);
        } else {
            commands.entity(entity).despawn();
        }
    }

    for proj in &sim.world.projectiles {
        if seen.contains_key(&proj.id) {
            continue;
        }
        let (mesh, mat, light_color, intensity) = if proj.from_player {
            (
                assets.player_bolt_mesh.clone(),
                assets.player_bolt_mat.clone(),
                Color::srgb(0.35, 0.95, 1.0),
                65_000.0,
            )
        } else {
            (
                assets.demon_bolt_mesh.clone(),
                assets.demon_bolt_mat.clone(),
                Color::srgb(1.0, 0.28, 0.12),
                75_000.0,
            )
        };
        let yaw = proj.vel.x.atan2(proj.vel.z);
        commands
            .spawn((
                ProjectileVisual { id: proj.id },
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                Transform::from_xyz(proj.pos.x, 1.32, proj.pos.z).with_rotation(
                    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
            ))
            .with_children(|parent| {
                parent.spawn(PointLight {
                    color: light_color,
                    intensity,
                    range: 9.0,
                    shadows_enabled: false,
                    ..default()
                });
            });
    }
}

fn animate_torches(
    sim: Res<SimResource>,
    mut flames: Query<(&TorchFlame, &mut Transform)>,
    mut lights: Query<(&TorchLight, &mut PointLight)>,
) {
    let t = sim.world.elapsed;
    for (flame, mut tf) in &mut flames {
        let wave = (t * 8.5 + flame.phase).sin() * 0.04;
        tf.translation.y = flame.base_y + wave * 0.6;
        tf.scale = Vec3::new(0.82 + wave, 1.40 + wave * 2.2, 0.82 + wave);
    }
    for (torch, mut light) in &mut lights {
        let flicker = 1.0
            + 0.10 * (t * 9.3 + torch.phase).sin()
            + 0.06 * (t * 17.1 + torch.phase * 2.0).cos();
        light.intensity = 155_000.0 * flicker;
    }
}
