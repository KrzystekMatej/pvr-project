#[cfg(feature = "test-hooks")]
pub mod hooks;
pub mod worker;

use crossbeam_channel::{Sender, TrySendError};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread::{self, JoinHandle},
};

use crate::{CameraPose, CameraProjection, SceneSnapshot, Settings};

pub struct Renderer {
    handle: Option<JoinHandle<Result<(), worker::Error>>>,
    task_sender: Sender<worker::Task>,
    status: Arc<worker::Status>,
    stop_requested: Arc<AtomicBool>,
    output_directory: PathBuf,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("No camera frames to render")]
    NoFramesToRender,
    #[error("A render task is already running")]
    AlreadyRunning,
    #[error("No render task is running")]
    NotRunning,
    #[error("Renderer has been shut down")]
    Shutdown,
    #[error("Renderer worker disconnected")]
    WorkerDisconnected,
    #[error("Renderer worker panicked")]
    WorkerPanicked,
    #[error("Renderer worker failed: {0}")]
    Worker(#[from] worker::Error),
}

impl Renderer {
    pub fn new(output_directory: PathBuf) -> Self {
        Self::spawn_worker_thread(
            output_directory,
            #[cfg(feature = "test-hooks")]
            None,
        )
    }

    #[cfg(feature = "test-hooks")]
    pub fn with_test_hooks(output_directory: PathBuf) -> (Self, hooks::Controller) {
        let (subject, controller) = hooks::pair();
        (
            Self::spawn_worker_thread(output_directory, Some(subject)),
            controller,
        )
    }

    fn spawn_worker_thread(
        output_directory: PathBuf,
        #[cfg(feature = "test-hooks")] hooks: Option<hooks::Subject>,
    ) -> Self {
        let (task_sender, task_receiver) = crossbeam_channel::bounded(1);
        let status = Arc::new(worker::Status::new());
        let worker = worker::Worker::new(
            Arc::clone(&status),
            task_receiver,
            #[cfg(feature = "test-hooks")]
            hooks,
        );
        let handle = thread::spawn(move || worker.run());

        Self {
            handle: Some(handle),
            task_sender,
            status,
            stop_requested: Arc::new(AtomicBool::new(false)),
            output_directory,
        }
    }

    pub fn phase(&self) -> worker::Phase {
        self.status.phase()
    }

    pub fn is_idle(&self) -> bool {
        self.phase() == worker::Phase::Idle
    }

    pub fn is_running(&self) -> bool {
        self.phase() == worker::Phase::Running
    }

    pub fn is_shutdown(&self) -> bool {
        self.phase() == worker::Phase::Shutdown
    }

    pub fn output_directory(&self) -> &Path {
        &self.output_directory
    }

    pub fn completed_samples_in_frame(&self) -> u64 {
        self.status.completed_samples_in_frame()
    }

    pub fn completed_frames(&self) -> usize {
        self.status.completed_frames()
    }

    pub fn start(
        &mut self,
        batch_name: String,
        settings: Settings,
        projection: CameraProjection,
        camera_frames: Vec<CameraPose>,
        new_scene: Option<SceneSnapshot>,
    ) -> Result<(), Error> {
        if camera_frames.is_empty() {
            return Err(Error::NoFramesToRender);
        }

        match self.status.begin_rendering() {
            Ok(()) => {}
            Err(worker::Phase::Running) => return Err(Error::AlreadyRunning),
            Err(worker::Phase::Shutdown) => return Err(Error::Shutdown),
            Err(worker::Phase::Idle) => unreachable!(),
        }

        self.stop_requested = Arc::new(AtomicBool::new(false));
        let task = worker::RenderTask {
            _batch_name: batch_name,
            settings,
            _projection: projection,
            camera_frames,
            new_scene,
            stop_requested: Arc::clone(&self.stop_requested),
        };

        match self.task_sender.try_send(worker::Task::Render(task)) {
            Ok(()) => Ok(()),
            Err(TrySendError::Disconnected(_)) => {
                self.shutdown()?;
                Err(Error::WorkerDisconnected)
            }
            Err(TrySendError::Full(_)) => unreachable!(),
        }
    }

    pub fn stop(&mut self) -> Result<(), Error> {
        if !self.is_running() {
            return Err(Error::NotRunning);
        }

        self.stop_requested.store(true, Relaxed);
        Ok(())
    }

    pub fn shutdown(&mut self) -> Result<(), Error> {
        let Some(handle) = self.handle.take() else {
            return Ok(());
        };

        self.stop_requested.store(true, Relaxed);
        let send_result = self.task_sender.send(worker::Task::Shutdown);
        handle.join().map_err(|_| Error::WorkerPanicked)??;
        send_result.map_err(|_| Error::WorkerDisconnected)
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
