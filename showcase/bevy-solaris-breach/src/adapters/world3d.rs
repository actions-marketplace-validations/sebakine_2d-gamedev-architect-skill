//! 2.5D DOOM-style Bevy 0.17 world scene setup: upright obsidian masonry quads, emissive runes,
//! HDR bloom, dynamic torch braziers, and crisp 2D billboard enemies/seals.

use bevy::{
    pbr::{DistanceFog, FogFalloff},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::Hdr,
};
use std::collections::HashMap;

use crate::{app::SimResource, domain::map::TILE_SIZE};

pub const WALL_HEIGHT: f32 = 3.4;
pub const EYE_HEIGHT: f32 = 1.55;

#[derive(Component)]
pub struct PlayerCamera;

#[derive(Component)]
pub struct MuzzleLight;

#[derive(Component)]
pub struct DemonBillboard {
    pub id: u32,
}

#[derive(Component)]
pub struct SealBillboard {
    pub id: u32,
}

#[derive(Component)]
pub struct PortalGateVisual;

#[derive(Component)]
pub struct PortalGateLight;

#[derive(Component)]
pub struct TorchFlame {
    pub phase: f32,
    pub base_y: f32,
}

#[derive(Component)]
pub struct TorchLight {
    pub phase: f32,
}

#[derive(Component)]
pub struct ProjectileVisual {
    pub id: u32,
}

#[derive(Resource)]
pub struct WorldAssets {
    pub portal_material: Handle<StandardMaterial>,
    pub demon_materials: HashMap<u32, Handle<StandardMaterial>>,
    pub player_bolt_mesh: Handle<Mesh>,
    pub player_bolt_mat: Handle<StandardMaterial>,
    pub demon_bolt_mesh: Handle<Mesh>,
    pub demon_bolt_mat: Handle<StandardMaterial>,
}

pub struct World3dPlugin;

impl Plugin for World3dPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.025, 0.034, 0.06)))
            .insert_resource(AmbientLight {
                color: Color::srgb(0.54, 0.64, 0.88),
                brightness: 380.0,
                affects_lightmapped_meshes: true,
            })
            .add_systems(Startup, setup_world);
    }
}

fn setup_world(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    sim: Res<SimResource>,
) {
    let map = &sim.world.map;

    let wall_tex: Handle<Image> = asset_server.load("textures/wall_obsidian.png");
    let wall_em: Handle<Image> = asset_server.load("textures/wall_obsidian_emissive.png");
    let floor_tex: Handle<Image> = asset_server.load("textures/floor_basalt.png");
    let ceil_tex: Handle<Image> = asset_server.load("textures/ceiling_vault.png");
    let portal_tex: Handle<Image> = asset_server.load("textures/portal_gate.png");
    let portal_em: Handle<Image> = asset_server.load("textures/portal_gate_emissive.png");
    let demon_tex: Handle<Image> = asset_server.load("sprites/demon_sentinel.png");
    let demon_em: Handle<Image> = asset_server.load("textures/demon_sentinel_emissive.png");
    let seal_tex: Handle<Image> = asset_server.load("sprites/solar_seal.png");

    let wall_quad = meshes.add(Rectangle::new(TILE_SIZE, WALL_HEIGHT));
    let floor_mesh = meshes.add(Plane3d::default().mesh().size(TILE_SIZE, TILE_SIZE));
    let ceil_mesh = meshes.add(Plane3d::new(-Vec3::Y, Vec2::splat(TILE_SIZE * 0.5)));

    let wall_mat = materials.add(StandardMaterial {
        base_color_texture: Some(wall_tex),
        emissive: LinearRgba::rgb(2.9, 1.85, 0.55),
        emissive_texture: Some(wall_em),
        perceptual_roughness: 0.72,
        metallic: 0.24,
        ..default()
    });
    let floor_mat = materials.add(StandardMaterial {
        base_color_texture: Some(floor_tex),
        perceptual_roughness: 0.80,
        metallic: 0.14,
        ..default()
    });
    let ceil_mat = materials.add(StandardMaterial {
        base_color_texture: Some(ceil_tex),
        perceptual_roughness: 0.90,
        metallic: 0.08,
        ..default()
    });

    // Spawn floor, ceiling, and upright exposed wall quads (keeps gothic arches vertical on all 4 axes).
    let half = TILE_SIZE * 0.5;
    let wall_y = WALL_HEIGHT * 0.5;
    for (gz, row) in map.walls.iter().enumerate() {
        for (gx, &solid) in row.iter().enumerate() {
            let cx = (gx as f32 + 0.5) * TILE_SIZE;
            let cz = (gz as f32 + 0.5) * TILE_SIZE;
            if solid {
                let faces = [
                    (0, 1, Vec3::new(cx, wall_y, cz + half), 0.0),
                    (
                        0,
                        -1,
                        Vec3::new(cx, wall_y, cz - half),
                        std::f32::consts::PI,
                    ),
                    (
                        1,
                        0,
                        Vec3::new(cx + half, wall_y, cz),
                        std::f32::consts::FRAC_PI_2,
                    ),
                    (
                        -1,
                        0,
                        Vec3::new(cx - half, wall_y, cz),
                        -std::f32::consts::FRAC_PI_2,
                    ),
                ];
                for (dx, dz, pos, yaw) in faces {
                    if !map.is_solid_tile(gx as i32 + dx, gz as i32 + dz) {
                        commands.spawn((
                            Mesh3d(wall_quad.clone()),
                            MeshMaterial3d(wall_mat.clone()),
                            Transform::from_translation(pos)
                                .with_rotation(Quat::from_rotation_y(yaw)),
                        ));
                    }
                }
            } else {
                commands.spawn((
                    Mesh3d(floor_mesh.clone()),
                    MeshMaterial3d(floor_mat.clone()),
                    Transform::from_xyz(cx, 0.0, cz),
                ));
                commands.spawn((
                    Mesh3d(ceil_mesh.clone()),
                    MeshMaterial3d(ceil_mat.clone()),
                    Transform::from_xyz(cx, WALL_HEIGHT, cz),
                ));
            }
        }
    }

    let portal_mat = materials.add(StandardMaterial {
        base_color_texture: Some(portal_tex),
        emissive: LinearRgba::rgb(0.6, 0.9, 1.3),
        emissive_texture: Some(portal_em),
        perceptual_roughness: 0.52,
        metallic: 0.30,
        ..default()
    });
    let portal_mesh = meshes.add(Rectangle::new(TILE_SIZE * 0.96, WALL_HEIGHT * 0.96));
    commands.spawn((
        PortalGateVisual,
        Mesh3d(portal_mesh),
        MeshMaterial3d(portal_mat.clone()),
        Transform::from_xyz(map.gate_pos.x, WALL_HEIGHT * 0.48, TILE_SIZE + 0.03),
    ));
    commands.spawn((
        PortalGateLight,
        PointLight {
            color: Color::srgb(0.28, 0.88, 1.0),
            intensity: 95_000.0,
            range: 18.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(map.gate_pos.x, 1.9, map.gate_pos.z + 0.65),
    ));

    let pillar_mesh = meshes.add(Cylinder::new(0.20, 1.15));
    let bowl_mesh = meshes.add(Cylinder::new(0.36, 0.18));
    let flame_mesh = meshes.add(Sphere::new(0.20));
    let bronze_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.25, 0.16),
        metallic: 0.72,
        perceptual_roughness: 0.38,
        ..default()
    });
    let flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.82, 0.32),
        emissive: LinearRgba::rgb(7.5, 3.2, 0.55),
        unlit: true,
        ..default()
    });

    for (i, pos) in map.brazier_positions.iter().enumerate() {
        let phase = i as f32 * 1.37;
        commands.spawn((
            Mesh3d(pillar_mesh.clone()),
            MeshMaterial3d(bronze_mat.clone()),
            Transform::from_xyz(pos.x, 0.575, pos.z),
        ));
        commands.spawn((
            Mesh3d(bowl_mesh.clone()),
            MeshMaterial3d(bronze_mat.clone()),
            Transform::from_xyz(pos.x, 1.18, pos.z),
        ));
        commands.spawn((
            TorchFlame {
                phase,
                base_y: 1.44,
            },
            Mesh3d(flame_mesh.clone()),
            MeshMaterial3d(flame_mat.clone()),
            Transform::from_xyz(pos.x, 1.44, pos.z).with_scale(Vec3::new(0.88, 1.55, 0.88)),
        ));
        commands.spawn((
            TorchLight { phase },
            PointLight {
                color: Color::srgb(1.0, 0.65, 0.26),
                intensity: 155_000.0,
                range: 18.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_xyz(pos.x, 2.05, pos.z),
        ));
    }

    let demon_mesh = meshes.add(Rectangle::new(2.05, 2.05));
    let mut demon_materials = HashMap::new();
    for demon in &sim.world.demons {
        let mat = materials.add(StandardMaterial {
            base_color_texture: Some(demon_tex.clone()),
            emissive: LinearRgba::rgb(2.6, 1.1, 0.45),
            emissive_texture: Some(demon_em.clone()),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            perceptual_roughness: 0.62,
            metallic: 0.18,
            ..default()
        });
        demon_materials.insert(demon.id, mat.clone());
        commands
            .spawn((
                DemonBillboard { id: demon.id },
                Mesh3d(demon_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(demon.pos.x, 1.55, demon.pos.z),
            ))
            .with_children(|parent| {
                parent.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.36, 0.22),
                        intensity: 75_000.0,
                        range: 11.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.25, 0.95),
                ));
            });
    }

    let seal_mesh = meshes.add(Rectangle::new(1.18, 1.18));
    let seal_mat = materials.add(StandardMaterial {
        base_color_texture: Some(seal_tex),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        emissive: LinearRgba::rgb(0.45, 0.85, 0.95),
        unlit: true,
        ..default()
    });
    for seal in &sim.world.seals {
        commands
            .spawn((
                SealBillboard { id: seal.id },
                Mesh3d(seal_mesh.clone()),
                MeshMaterial3d(seal_mat.clone()),
                Transform::from_xyz(seal.pos.x, 1.32, seal.pos.z),
            ))
            .with_children(|parent| {
                parent.spawn((
                    PointLight {
                        color: Color::srgb(0.32, 0.94, 0.92),
                        intensity: 90_000.0,
                        range: 13.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.25, 0.0),
                ));
            });
    }

    commands
        .spawn((
            PlayerCamera,
            Camera3d::default(),
            Hdr,
            Bloom {
                intensity: 0.26,
                ..Bloom::NATURAL
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 74.0_f32.to_radians(),
                near: 0.12,
                far: 85.0,
                ..default()
            }),
            DistanceFog {
                color: Color::srgb(0.032, 0.044, 0.082),
                falloff: FogFalloff::ExponentialSquared { density: 0.022 },
                ..default()
            },
            Transform::from_xyz(map.player_spawn.x, EYE_HEIGHT, map.player_spawn.z),
        ))
        .with_children(|parent| {
            parent.spawn((
                MuzzleLight,
                PointLight {
                    color: Color::srgb(0.55, 0.95, 1.0),
                    intensity: 34_000.0,
                    range: 14.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, -0.1, -0.65),
            ));
        });

    let player_bolt_mesh = meshes.add(Capsule3d::new(0.075, 0.58));
    let player_bolt_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.65, 1.0, 1.0),
        emissive: LinearRgba::rgb(2.6, 7.2, 8.2),
        unlit: true,
        ..default()
    });
    let demon_bolt_mesh = meshes.add(Sphere::new(0.20));
    let demon_bolt_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.42, 0.22),
        emissive: LinearRgba::rgb(8.0, 1.9, 0.5),
        unlit: true,
        ..default()
    });

    commands.insert_resource(WorldAssets {
        portal_material: portal_mat,
        demon_materials,
        player_bolt_mesh,
        player_bolt_mat,
        demon_bolt_mesh,
        demon_bolt_mat,
    });
}
