use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::{CameraPose, CameraProjection, Settings};

pub struct Renderer {
    current_job: Option<RenderJob>,
    output_directory: PathBuf,
}

pub struct RenderJob {
    pub batch_name: String,
    pub raytracer_settings: Settings,
    pub projection: CameraProjection,
    camera_frames: Vec<CameraPose>,

    completed_frames: usize,
    completed_samples_in_frame: u64,
}

impl RenderJob {
    pub fn total_frames(&self) -> usize {
        self.camera_frames.len()
    }

    pub fn completed_frames(&self) -> usize {
        self.completed_frames
    }

    pub fn completed_samples_in_frame(&self) -> u64 {
        self.completed_samples_in_frame
    }
}

#[derive(PartialEq, Eq, Debug, Error)]
pub enum RenderError {
    #[error("No camera frames to render")]
    NoFramesToRender,
    #[error("A render job is already running")]
    AlreadyStarted,
    #[error("No render job is running")]
    NotActive,
}

impl Renderer {
    pub fn new(output_directory: PathBuf) -> Self {
        Self {
            current_job: None,
            output_directory,
        }
    }

    pub fn is_running(&self) -> bool {
        self.current_job.is_some()
    }

    pub fn current_job(&self) -> Option<&RenderJob> {
        self.current_job.as_ref()
    }

    pub fn output_directory(&self) -> &Path {
        &self.output_directory
    }

    pub fn start(
        &mut self,
        batch_name: String,
        raytracer_settings: Settings,
        projection: CameraProjection,
        camera_frames: Vec<CameraPose>,
    ) -> Result<(), RenderError> {
        if camera_frames.is_empty() {
            return Err(RenderError::NoFramesToRender);
        }

        if self.is_running() {
            return Err(RenderError::AlreadyStarted);
        }

        self.current_job = Some(RenderJob {
            batch_name,
            raytracer_settings,
            projection,
            camera_frames,
            completed_frames: 0,
            completed_samples_in_frame: 0,
        });

        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), RenderError> {
        if !self.is_running() {
            return Err(RenderError::NotActive);
        }
        self.current_job = None;
        Ok(())
    }
}
