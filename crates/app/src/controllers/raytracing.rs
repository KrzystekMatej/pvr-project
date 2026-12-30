use bevy::{asset::io::file::FileAssetReader, prelude::*};
use raytracer::{Renderer, RendererError, WorkerPhase};
#[cfg(test)]
mod tests;

use crate::{
    controllers::camera_recording::Finish,
    motion_recorder::MotionState,
    render_target,
    scene::{MainCameraMarker, SceneLoaded},
};

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        let asset_root = FileAssetReader::get_base_path().join(AssetPlugin::default().file_path);
        let renderer = Renderer::new(asset_root.join("renderer_output"));
        app.insert_resource(Runtime::new(renderer))
            .init_resource::<Settings>()
            .init_resource::<Status>()
            .add_systems(Startup, render_target::setup::<RenderTargetMarker>)
            .add_systems(PostUpdate, update_status)
            .add_observer(on_start)
            .add_observer(on_stop)
            .add_observer(on_scene_loaded)
            .add_observer(on_recording_finished);
    }
}

pub struct RenderTargetMarker;

#[derive(Resource)]
struct Runtime {
    renderer: raytracer::Renderer,
    recorded_frames: Vec<MotionState>,
    scene_changed: bool,
}

impl Runtime {
    fn new(renderer: raytracer::Renderer) -> Self {
        Self {
            renderer,
            recorded_frames: Vec::new(),
            scene_changed: false,
        }
    }

    fn is_ready(&self) -> bool {
        self.renderer.is_idle() && !self.recorded_frames.is_empty()
    }
}

#[derive(Clone, Resource)]
pub struct Settings {
    pub render_batch_name: String,
    pub grid_size: UVec2,
    pub spp: u32,
    pub path_depth_limit: u32,
    pub use_next_event_estimation: bool,
}

impl Settings {
    pub fn build_raytracer_settings_request(&self) -> raytracer::SettingsRequest {
        raytracer::SettingsRequest {
            grid_size: self.grid_size,
            spp: self.spp,
            path_depth_limit: self.path_depth_limit,
            use_next_event_estimation: self.use_next_event_estimation,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            render_batch_name: "Batch_0".to_string(),
            grid_size: UVec2 { x: 512, y: 512 },
            spp: 32 * 32,
            path_depth_limit: 20,
            use_next_event_estimation: true,
        }
    }
}

#[derive(Default, PartialEq, Eq, Debug)]
pub enum Phase {
    #[default]
    Idle,
    Ready,
    Active,
    Stopping,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Ready => "Ready",
            Self::Stopping => "Stopping",
            Self::Active => "Active",
        }
    }
}

#[derive(Default, Resource, PartialEq, Eq)]
pub struct Status {
    pub phase: Phase,

    pub completed_frames: usize,
    pub total_frames: usize,

    pub completed_samples_in_frame: u64,
    pub samples_per_frame: u64,
}

#[derive(Event)]
pub struct Start {
    pub settings: Settings,
}

#[derive(Event)]
pub struct Stop;

fn update_status(mut status: ResMut<Status>, runtime: Res<Runtime>) {
    let phase = match runtime.renderer.phase() {
        WorkerPhase::Idle => {
            if runtime.recorded_frames.is_empty() {
                Phase::Idle
            } else {
                Phase::Ready
            }
        }
        WorkerPhase::Running => {
            if status.phase == Phase::Stopping {
                Phase::Stopping
            } else {
                Phase::Active
            }
        }
        // TODO: In future we should try to recover the state
        WorkerPhase::Shutdown => panic!("Renderer was shutdown"),
    };

    let updated_status = Status {
        phase,
        completed_frames: runtime.renderer.completed_frames(),
        completed_samples_in_frame: runtime.renderer.completed_samples_in_frame(),
        ..*status
    };

    status.set_if_neq(updated_status);
}

fn on_start(
    start: On<Start>,
    mut status: ResMut<Status>,
    mut runtime: ResMut<Runtime>,
    camera_projection: Query<&Projection, With<MainCameraMarker>>,
) -> Result {
    if !runtime.is_ready() {
        warn!("Renderer is not ready to start a render job");
        return Ok(());
    }

    let camera_projection = camera_projection.single()?;
    let Projection::Perspective(perspective_projection) = camera_projection else {
        panic!("Expected a perspective projection");
    };

    let prepared = raytracer::Settings::prepare(start.settings.build_raytracer_settings_request());

    for adjustment in prepared.adjustments {
        warn!("{adjustment}");
    }

    let camera_poses = runtime
        .recorded_frames
        .iter()
        .map(|motion_state| raytracer::CameraPose {
            translation: motion_state.translation,
            rotation: motion_state.rotation,
        })
        .collect();

    let samples_per_frame = prepared.settings.grid().samples_per_frame();

    match runtime.renderer.start(
        start.settings.render_batch_name.clone(),
        prepared.settings,
        raytracer::CameraProjection::new(
            perspective_projection.fov,
            perspective_projection.near,
            perspective_projection.far,
        ),
        camera_poses,
        None,
    ) {
        Ok(()) => {
            status.phase = Phase::Active;
            status.completed_frames = 0;
            status.total_frames = runtime.recorded_frames.len();
            status.completed_samples_in_frame = 0;
            status.samples_per_frame = samples_per_frame;
        }
        Err(RendererError::AlreadyRunning) => warn!("Renderer is already running"),
        error => error.error()?,
    }

    Ok(())
}

fn on_stop(_: On<Stop>, mut status: ResMut<Status>, mut runtime: ResMut<Runtime>) -> Result {
    if status.phase != Phase::Active {
        warn!("Cannot stop inactive renderer");
        return Ok(());
    }
    match runtime.renderer.stop() {
        Ok(()) => status.phase = Phase::Stopping,
        Err(RendererError::NotRunning) => warn!("Cannot stop inactive renderer"),
        error => error.error()?,
    }
    Ok(())
}

fn on_scene_loaded(_: On<SceneLoaded>, mut runtime: ResMut<Runtime>) {
    runtime.scene_changed = true;
}

fn on_recording_finished(event: On<Finish>, mut runtime: ResMut<Runtime>) {
    runtime.recorded_frames = event.frames.clone();
}
