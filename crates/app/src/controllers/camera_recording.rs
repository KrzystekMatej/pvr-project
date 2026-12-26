use bevy::prelude::*;
#[cfg(test)]
mod tests;

use crate::{
    motion_recorder::{self, MotionRecorder, MotionState},
    scene::MainCameraMarker,
};

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(motion_recorder::Plugin)
            .register_required_components_with::<MainCameraMarker, MotionRecorder>(
                MotionRecorder::new,
            )
            .init_resource::<Settings>()
            .init_resource::<Status>()
            .add_systems(PostUpdate, update_status)
            .add_observer(on_start)
            .add_observer(on_stop);
    }
}

#[derive(Clone, Resource)]
pub struct Settings {
    pub target_fps: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { target_fps: 24 }
    }
}

impl Settings {
    pub const MIN_TARGET_FPS: u32 = 1;
    pub const MAX_TARGET_FPS: u32 = 120;

    pub fn clamp_fps(target_fps: u32) -> u32 {
        target_fps.clamp(Self::MIN_TARGET_FPS, Self::MAX_TARGET_FPS)
    }
}

#[derive(Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Active,
    Finished,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Active => "Active",
            Self::Finished => "Finished",
        }
    }
}

impl From<motion_recorder::Phase> for Phase {
    fn from(phase: motion_recorder::Phase) -> Self {
        use motion_recorder::Phase::*;

        match phase {
            Idle | Start => Phase::Idle,
            Active => Phase::Active,
            Finished => Phase::Finished,
        }
    }
}

#[derive(Default, Resource)]
pub struct Status {
    pub phase: Phase,
    pub recorded_frames: usize,
}

#[derive(Event)]
pub struct Start {
    pub settings: Settings,
}

#[derive(Event)]
pub struct Stop {}

#[derive(Event)]
pub struct Finish {
    pub frames: Vec<MotionState>,
}

fn update_status(
    mut status: ResMut<Status>,
    camera_recorder: Single<&MotionRecorder, With<MainCameraMarker>>,
) {
    status.phase = camera_recorder.phase().into();
    status.recorded_frames = camera_recorder.samples().len();
}

fn on_stop(
    _: On<Stop>,
    mut commands: Commands,
    mut camera_recorder: Query<&mut MotionRecorder, With<MainCameraMarker>>,
) -> Result {
    let mut camera_recorder = camera_recorder.single_mut().error()?;
    camera_recorder.stop().error()?;
    let frames = camera_recorder.resample_motion();
    commands.trigger(Finish { frames });
    Ok(())
}

fn on_start(
    start_event: On<Start>,
    mut camera_recorder: Query<&mut MotionRecorder, With<MainCameraMarker>>,
    mut settings: ResMut<Settings>,
) -> Result {
    let mut camera_recorder = camera_recorder.single_mut().error()?;
    let target_fps = Settings::clamp_fps(start_event.settings.target_fps);
    if target_fps != start_event.settings.target_fps {
        warn!(
            "Trying to start camera recorder with out of range target fps ({}) - clamping_to {}",
            target_fps, start_event.settings.target_fps
        );
    }

    settings.target_fps = target_fps;
    camera_recorder.start(1.0 / target_fps as f32).error()?;
    Ok(())
}
