//! DOOM-inspired tactical HUD, first-person Solar Pulse Cannon viewmodel, and status banners.

use bevy::prelude::*;

use crate::domain::sim::PLAYER_MAX_HP;

#[derive(Component)]
pub struct WeaponViewmodel;

#[derive(Component)]
pub struct MuzzleFlashOverlay;

#[derive(Component)]
pub struct DamageVignette;

#[derive(Component)]
pub struct HpPip(pub i32);

#[derive(Component)]
pub struct SealPip(pub usize);

#[derive(Component)]
pub struct DashBarFill;

#[derive(Component)]
pub struct ObjectiveText;

#[derive(Component)]
pub struct AudioStatusText;

#[derive(Component)]
pub struct CenterBanner;

#[derive(Component)]
pub struct CenterBannerTitle;

#[derive(Component)]
pub struct CenterBannerSub;

#[derive(Resource, Default)]
pub struct HudFeedback {
    pub gate_denied_timer: f32,
    pub damage_flash: f32,
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudFeedback>()
            .add_systems(Startup, setup_hud);
    }
}

fn setup_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let cannon_tex: Handle<Image> = asset_server.load("sprites/pulse_cannon.png");

    // Full-screen translucent damage flash vignette (starts transparent).
    commands.spawn((
        DamageVignette,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            border: UiRect::all(Val::Px(14.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(1.0, 0.2, 0.15, 0.0)),
        BackgroundColor(Color::srgba(0.95, 0.12, 0.08, 0.0)),
    ));

    // Muzzle flash glow flare behind the cannon muzzle.
    commands.spawn((
        MuzzleFlashOverlay,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(235.0),
            width: Val::Px(140.0),
            height: Val::Px(140.0),
            margin: UiRect::left(Val::Px(-70.0)),
            ..default()
        },
        BorderRadius::all(Val::Percent(50.0)),
        BackgroundColor(Color::srgba(0.45, 0.98, 1.0, 0.0)),
    ));

    // Classic DOOM centered first-person Solar Pulse Cannon viewmodel.
    commands.spawn((
        WeaponViewmodel,
        ImageNode::new(cannon_tex),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(-14.0),
            width: Val::Px(420.0),
            height: Val::Px(315.0),
            margin: UiRect::left(Val::Px(-210.0)),
            ..default()
        },
    ));

    // Subtle crisp crosshair reticle.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(18.0),
            height: Val::Px(18.0),
            margin: UiRect {
                left: Val::Px(-9.0),
                top: Val::Px(-9.0),
                ..default()
            },
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Node {
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    ..default()
                },
                BorderRadius::all(Val::Percent(50.0)),
                BackgroundColor(Color::srgba(0.44, 0.97, 0.88, 0.92)),
            ));
        });

    // Top-left panel: VITALITY pips + DASH charge bar.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(8.0)),
            BorderColor::all(Color::srgba(0.42, 0.62, 0.72, 0.55)),
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.82)),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("VITALITY"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.78, 0.86)),
                    ));
                    for idx in 1..=PLAYER_MAX_HP {
                        row.spawn((
                            HpPip(idx),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(2.0)),
                            BackgroundColor(Color::srgb(0.95, 0.29, 0.26)),
                        ));
                    }
                });

            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("DASH    "),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.78, 0.86)),
                    ));
                    row.spawn((
                        Node {
                            width: Val::Px(120.0),
                            height: Val::Px(8.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(3.0)),
                        BackgroundColor(Color::srgba(0.16, 0.22, 0.30, 0.9)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            DashBarFill,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(3.0)),
                            BackgroundColor(Color::srgb(0.32, 0.95, 0.88)),
                        ));
                    });
                });
        });

    // Top-right panel: SOLAR SEALS + live mission objective.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                right: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(8.0)),
            BorderColor::all(Color::srgba(0.42, 0.62, 0.72, 0.55)),
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.82)),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("SOLAR SEALS"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.78, 0.86)),
                    ));
                    for idx in 1..=3 {
                        row.spawn((
                            SealPip(idx),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(3.0)),
                            BorderColor::all(Color::srgb(0.95, 0.74, 0.28)),
                            BackgroundColor(Color::srgba(0.10, 0.14, 0.20, 0.85)),
                        ));
                    }
                });
            panel.spawn((
                ObjectiveText,
                Text::new("Claim 3 Solar Seals to unseal the Portal (0/3)"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.95, 0.98)),
            ));
        });

    // Bottom-left compact control strip (zero overlap with top panels or centered weapon viewmodel).
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(14.0),
                left: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BorderColor::all(Color::srgba(0.32, 0.44, 0.54, 0.48)),
            BackgroundColor(Color::srgba(0.03, 0.05, 0.08, 0.78)),
        ))
        .with_children(|strip| {
            strip.spawn((
                AudioStatusText,
                Text::new(
                    "WASD Move | QE/Mouse Turn | LMB/Space Fire\nShift Dash | R Reset | M Audio:ON",
                ),
                TextFont {
                    font_size: 11.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 0.84, 0.90)),
            ));
        });

    // Centered Victory / Defeat banner (hidden during active play).
    commands
        .spawn((
            CenterBanner,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(36.0),
                width: Val::Px(460.0),
                margin: UiRect::left(Val::Px(-230.0)),
                padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(10.0)),
            BorderColor::all(Color::srgb(0.38, 0.95, 0.88)),
            BackgroundColor(Color::srgba(0.03, 0.05, 0.09, 0.92)),
        ))
        .with_children(|banner| {
            banner.spawn((
                CenterBannerTitle,
                Text::new("CITADEL BREACHED"),
                TextFont {
                    font_size: 30.0,
                    ..default()
                },
                TextColor(Color::srgb(0.45, 0.98, 0.88)),
            ));
            banner.spawn((
                CenterBannerSub,
                Text::new("Press R to run the Solaris Citadel again"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.91, 0.96)),
            ));
        });
}
