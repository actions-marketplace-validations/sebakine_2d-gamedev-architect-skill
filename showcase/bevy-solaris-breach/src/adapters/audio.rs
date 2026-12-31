//! 48 kHz WAV audio adapter reacting cleanly to `SimEventMessage`s.

use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume},
    prelude::*,
};

use crate::{app::SimEventMessage, domain::sim::SimEvent};

#[derive(Resource, Default)]
pub struct AudioState {
    pub muted: bool,
}

#[derive(Component)]
struct AmbientTrack;

#[derive(Resource)]
struct SoundBank {
    ambient: Handle<AudioSource>,
    pulse_fire: Handle<AudioSource>,
    demon_hit: Handle<AudioSource>,
    demon_die: Handle<AudioSource>,
    player_hit: Handle<AudioSource>,
    dash_whoosh: Handle<AudioSource>,
    seal_pickup: Handle<AudioSource>,
    gate_locked: Handle<AudioSource>,
    gate_open: Handle<AudioSource>,
    victory: Handle<AudioSource>,
}

pub struct AudioAdapterPlugin;

impl Plugin for AudioAdapterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioState>()
            .add_systems(Startup, setup_audio)
            .add_systems(Update, (play_sim_cues, sync_ambient_mute));
    }
}

fn setup_audio(mut commands: Commands, asset_server: Res<AssetServer>) {
    let bank = SoundBank {
        ambient: asset_server.load("audio/ambient_citadel.wav"),
        pulse_fire: asset_server.load("audio/pulse_fire.wav"),
        demon_hit: asset_server.load("audio/demon_hit.wav"),
        demon_die: asset_server.load("audio/demon_die.wav"),
        player_hit: asset_server.load("audio/player_hit.wav"),
        dash_whoosh: asset_server.load("audio/dash_whoosh.wav"),
        seal_pickup: asset_server.load("audio/seal_pickup.wav"),
        gate_locked: asset_server.load("audio/gate_locked.wav"),
        gate_open: asset_server.load("audio/gate_open.wav"),
        victory: asset_server.load("audio/victory.wav"),
    };
    commands.spawn((
        AmbientTrack,
        AudioPlayer::new(bank.ambient.clone()),
        PlaybackSettings {
            volume: Volume::Linear(0.28),
            ..PlaybackSettings::LOOP
        },
    ));
    commands.insert_resource(bank);
}

fn play_sim_cues(
    mut commands: Commands,
    audio: Res<AudioState>,
    bank: Res<SoundBank>,
    mut reader: MessageReader<SimEventMessage>,
) {
    if audio.muted {
        reader.clear();
        return;
    }
    for SimEventMessage(ev) in reader.read() {
        let (handle, vol) = match ev {
            SimEvent::PlayerFired => (bank.pulse_fire.clone(), 0.55),
            SimEvent::PlayerDashed => (bank.dash_whoosh.clone(), 0.52),
            SimEvent::DemonHit(_) => (bank.demon_hit.clone(), 0.62),
            SimEvent::DemonKilled(_) => (bank.demon_die.clone(), 0.72),
            SimEvent::PlayerDamaged(_) | SimEvent::PlayerDied => (bank.player_hit.clone(), 0.72),
            SimEvent::SealCollected(_) => (bank.seal_pickup.clone(), 0.72),
            SimEvent::GateRejected(_) => (bank.gate_locked.clone(), 0.65),
            SimEvent::GateUnsealed => (bank.gate_open.clone(), 0.80),
            SimEvent::Victory => (bank.victory.clone(), 0.85),
            SimEvent::Reset => continue,
        };
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings {
                volume: Volume::Linear(vol),
                ..PlaybackSettings::DESPAWN
            },
        ));
    }
}

fn sync_ambient_mute(audio: Res<AudioState>, sink_q: Query<&AudioSink, With<AmbientTrack>>) {
    if !audio.is_changed() {
        return;
    }
    if let Ok(sink) = sink_q.single() {
        if audio.muted {
            sink.pause();
        } else {
            sink.play();
        }
    }
}
