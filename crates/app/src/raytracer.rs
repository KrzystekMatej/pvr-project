use bevy::prelude::*;
#[cfg(test)]
mod tests;

use crate::capture::{MotionState, camera_recorder::Finish};

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PluginState>()
            .init_resource::<Settings>()
            .init_resource::<State>()
            .add_systems(Startup, setup)
            .add_systems(PostUpdate, update_state)
            .add_observer(on_start)
            .add_observer(on_stop)
            .add_observer(on_recording_finished);
    }
}

#[derive(Default, Resource)]
struct PluginState {
    recorded_frames: Vec<MotionState>,
}

#[derive(Default, Clone, Resource)]
pub struct Settings {
    pub spp: u32,
    pub path_depth_limit: u32,
    pub use_next_event_estimation: bool,
    pub render_batch_name: String,
}

#[derive(Default, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "Raytracer crate doesn't exist yet - phases are not used"
)]
pub enum Phase {
    #[default]
    Idle,
    Ready,
    Active,
    Stopping,
    Finished,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Ready => "Ready",
            Self::Stopping => "Stopping",
            Self::Active => "Active",
            Self::Finished => "Finished",
        }
    }
}

#[derive(Default, Resource)]
pub struct State {
    pub phase: Phase,

    pub done_frames: u32,
    pub total_frames: u32,

    pub done_samples: u64,
    pub total_samples: u64,
}

#[derive(Event)]
pub struct Start {
    pub _settings: Settings,
}

#[derive(Event)]
pub struct Stop;

fn setup(mut settings: ResMut<Settings>) {
    settings.spp = 32 * 32;
    settings.path_depth_limit = 20;
    settings.use_next_event_estimation = true;
    settings.render_batch_name = "Batch_1".to_string();
}

fn update_state() {}

fn on_start(_start: On<Start>) {
    info!("Tried to start rendering");
}

fn on_stop(_: On<Stop>) {
    info!("Tried to stop rendering");
}

fn on_recording_finished(event: On<Finish>, mut raytracer_plugin_state: ResMut<PluginState>) {
    raytracer_plugin_state.recorded_frames = event.frames.clone();
}
