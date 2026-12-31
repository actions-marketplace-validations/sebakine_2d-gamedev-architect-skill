//! Per-frame HUD sync and combat/gate feedback updates.

use bevy::prelude::*;

use crate::{
    adapters::{
        audio::AudioState,
        hud::{
            AudioStatusText, CenterBanner, CenterBannerSub, CenterBannerTitle, DamageVignette,
            DashBarFill, HpPip, HudFeedback, MuzzleFlashOverlay, ObjectiveText, SealPip,
            WeaponViewmodel,
        },
    },
    app::{SimEventMessage, SimResource},
    domain::sim::{RunState, SimEvent, DASH_COOLDOWN},
};

pub struct HudSyncPlugin;

impl Plugin for HudSyncPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (handle_hud_events, sync_hud));
    }
}

fn handle_hud_events(
    time: Res<Time>,
    mut feedback: ResMut<HudFeedback>,
    mut reader: MessageReader<SimEventMessage>,
) {
    let dt = time.delta_secs();
    feedback.gate_denied_timer = (feedback.gate_denied_timer - dt).max(0.0);
    feedback.damage_flash = (feedback.damage_flash - dt * 2.8).max(0.0);

    for SimEventMessage(ev) in reader.read() {
        match ev {
            SimEvent::GateRejected(_) => feedback.gate_denied_timer = 1.6,
            SimEvent::PlayerDamaged(_) | SimEvent::PlayerDied => feedback.damage_flash = 1.0,
            SimEvent::Reset => {
                feedback.gate_denied_timer = 0.0;
                feedback.damage_flash = 0.0;
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_hud(
    sim: Res<SimResource>,
    audio: Res<AudioState>,
    feedback: Res<HudFeedback>,
    mut weapon_q: Query<&mut Node, With<WeaponViewmodel>>,
    mut flash_q: Query<
        &mut BackgroundColor,
        (
            With<MuzzleFlashOverlay>,
            Without<DamageVignette>,
            Without<HpPip>,
            Without<SealPip>,
        ),
    >,
    mut vig_q: Query<
        (&mut BackgroundColor, &mut BorderColor),
        (
            With<DamageVignette>,
            Without<MuzzleFlashOverlay>,
            Without<HpPip>,
            Without<SealPip>,
        ),
    >,
    mut hp_q: Query<
        (&HpPip, &mut BackgroundColor),
        (
            Without<MuzzleFlashOverlay>,
            Without<DamageVignette>,
            Without<SealPip>,
        ),
    >,
    mut seal_q: Query<
        (&SealPip, &mut BackgroundColor),
        (
            Without<MuzzleFlashOverlay>,
            Without<DamageVignette>,
            Without<HpPip>,
        ),
    >,
    mut dash_q: Query<&mut Node, (With<DashBarFill>, Without<WeaponViewmodel>)>,
    mut obj_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ObjectiveText>,
            Without<AudioStatusText>,
            Without<CenterBannerTitle>,
            Without<CenterBannerSub>,
        ),
    >,
    mut audio_txt_q: Query<
        &mut Text,
        (
            With<AudioStatusText>,
            Without<ObjectiveText>,
            Without<CenterBannerTitle>,
            Without<CenterBannerSub>,
        ),
    >,
    mut banner_q: Query<&mut Visibility, With<CenterBanner>>,
    mut title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<CenterBannerTitle>,
            Without<ObjectiveText>,
            Without<AudioStatusText>,
            Without<CenterBannerSub>,
        ),
    >,
) {
    let p = &sim.world.player;
    let sway_x = p.bob_phase.sin() * 14.0 * p.speed_ratio.min(1.0);
    let sway_y = (p.bob_phase * 2.0).cos().abs() * 10.0 * p.speed_ratio.min(1.0);
    let recoil_y = p.recoil * 34.0;

    if let Ok(mut node) = weapon_q.single_mut() {
        node.margin.left = Val::Px(-210.0 + sway_x);
        node.bottom = Val::Px(-14.0 - sway_y - recoil_y);
    }

    if let Ok(mut bg) = flash_q.single_mut() {
        let a = ((p.recoil - 0.55).max(0.0) / 0.45) * 0.65;
        *bg = BackgroundColor(Color::srgba(0.45, 0.98, 1.0, a));
    }

    if let Ok((mut bg, mut border)) = vig_q.single_mut() {
        let a = feedback.damage_flash;
        *bg = BackgroundColor(Color::srgba(0.95, 0.14, 0.08, a * 0.24));
        *border = BorderColor::all(Color::srgba(1.0, 0.22, 0.16, a * 0.72));
    }

    for (pip, mut bg) in &mut hp_q {
        *bg = if pip.0 <= p.hp {
            BackgroundColor(Color::srgb(0.96, 0.30, 0.26))
        } else {
            BackgroundColor(Color::srgba(0.18, 0.22, 0.29, 0.75))
        };
    }

    let collected = sim.world.collected_seals();
    for (pip, mut bg) in &mut seal_q {
        *bg = if pip.0 <= collected {
            BackgroundColor(Color::srgb(0.35, 0.96, 0.90))
        } else {
            BackgroundColor(Color::srgba(0.10, 0.14, 0.20, 0.85))
        };
    }

    if let Ok(mut node) = dash_q.single_mut() {
        let ready = 1.0 - (p.dash_cooldown / DASH_COOLDOWN).clamp(0.0, 1.0);
        node.width = Val::Percent(ready * 100.0);
    }

    if let Ok((mut txt, mut color)) = obj_q.single_mut() {
        if feedback.gate_denied_timer > 0.0 {
            txt.0 = format!("GATE SEALED - Claim all 3 Solar Seals ({collected}/3)");
            color.0 = Color::srgb(1.0, 0.45, 0.35);
        } else if sim.world.gate_unlocked {
            txt.0 = "Portal Unsealed - Enter the Northern Gate!".to_string();
            color.0 = Color::srgb(0.42, 0.98, 0.88);
        } else {
            txt.0 = format!("Claim 3 Solar Seals to unseal the Portal ({collected}/3)");
            color.0 = Color::srgb(0.92, 0.95, 0.98);
        }
    }

    if let Ok(mut txt) = audio_txt_q.single_mut() {
        let audio_lbl = if audio.muted { "OFF" } else { "ON" };
        txt.0 = format!(
            "WASD Move | QE/Mouse Turn | LMB/Space Fire\nShift Dash | R Reset | M Audio:{audio_lbl}"
        );
    }

    if let Ok(mut vis) = banner_q.single_mut() {
        match sim.world.state {
            RunState::Playing => *vis = Visibility::Hidden,
            RunState::Won => {
                *vis = Visibility::Visible;
                if let Ok((mut title, mut col)) = title_q.single_mut() {
                    title.0 = "CITADEL BREACHED - VICTORY".to_string();
                    col.0 = Color::srgb(0.42, 0.98, 0.88);
                }
            }
            RunState::Lost => {
                *vis = Visibility::Visible;
                if let Ok((mut title, mut col)) = title_q.single_mut() {
                    title.0 = "GUARDIAN FALLEN".to_string();
                    col.0 = Color::srgb(1.0, 0.35, 0.30);
                }
            }
        }
    }
}
