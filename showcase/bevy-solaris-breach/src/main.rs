use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};
use solaris_breach::{
    adapters::{capture::CapturePlan, SolarisPresentationPlugin},
    app::SolarisCorePlugin,
};
use std::path::PathBuf;

fn parse_capture_dir() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--capture-shots" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "SOLARIS BREACH · GDA Bevy 0.17 Showcase".into(),
                resolution: WindowResolution::new(1280, 720),
                present_mode: PresentMode::AutoVsync,
                resizable: true,
                ..default()
            }),
            ..default()
        }),
        SolarisCorePlugin,
        SolarisPresentationPlugin,
    ));

    if let Some(out_dir) = parse_capture_dir() {
        let _ = std::fs::create_dir_all(&out_dir);
        app.insert_resource(CapturePlan {
            out_dir,
            step: 0,
            wait_frames: 24,
        });
    }

    app.run();
}
