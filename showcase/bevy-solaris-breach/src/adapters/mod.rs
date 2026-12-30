pub mod audio;
pub mod capture;
pub mod hud;
pub mod hud_sync;
pub mod input;
pub mod sync3d;
pub mod world3d;

use bevy::prelude::*;

pub struct SolarisPresentationPlugin;

impl Plugin for SolarisPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            world3d::World3dPlugin,
            sync3d::Sync3dPlugin,
            hud::HudPlugin,
            hud_sync::HudSyncPlugin,
            input::InputPlugin,
            audio::AudioAdapterPlugin,
            capture::CapturePlugin,
        ));
    }
}
