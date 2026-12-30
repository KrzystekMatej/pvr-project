#[cfg(feature = "test-hooks")]
mod hooks;

use atomic_enum::atomic_enum;
use crossbeam_channel::{Receiver, Sender};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use thiserror::Error;

use crate::{CameraPose, CameraProjection, Settings};
#[cfg(feature = "test-hooks")]
pub use hooks::{Checkpoint, HookError, TestHooks};

pub struct Renderer {
    handle: Option<thread::JoinHandle<Result<(), WorkerError>>>,
    rendering_state: Arc<RenderingState>,
    task_sender: Sender<TaskCommand>,
    stop_requested: Arc<AtomicBool>,
    output_directory: PathBuf,
}

#[atomic_enum]
#[derive(PartialEq, Eq)]
pub enum WorkerPhase {
    Idle,
    Running,
    Shutdown,
}

struct RenderingState {
    pub completed_samples_in_frame: AtomicU64,
    pub completed_frames: AtomicUsize,
    pub worker_phase: AtomicWorkerPhase,
}

impl RenderingState {
    pub fn reset(&self) {
        self.completed_frames.store(0, Relaxed);
        self.completed_samples_in_frame.store(0, Relaxed);
        self.worker_phase.store(WorkerPhase::Idle, Relaxed);
    }
}

enum TaskCommand {
    Render(RenderTask),
    Shutdown,
}

struct RenderTask {
    pub _batch_name: String,
    pub raytracer_settings: Settings,
    pub _projection: CameraProjection,
    pub camera_frames: Vec<CameraPose>,
    pub new_scene: Option<SceneSnapshot>,
    pub stop_requested: Arc<AtomicBool>,
}

pub struct SceneSnapshot {}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum RendererError {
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
    Worker(#[from] WorkerError),
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum WorkerError {
    #[error("Task channel disconnected")]
    TaskChannelDisconnected,
    #[cfg(feature = "test-hooks")]
    #[error("Test hook disconnected")]
    HookDisconnected,
    #[cfg(feature = "test-hooks")]
    #[error("Timed out sending a checkpoint to the test")]
    CheckpointTimeout,
    #[cfg(feature = "test-hooks")]
    #[error("Timed out waiting for the test to resume the worker")]
    ResumeTimeout,
}

impl Renderer {
    pub fn new(output_directory: PathBuf) -> Self {
        Self::spawn(
            output_directory,
            #[cfg(feature = "test-hooks")]
            None,
        )
    }

    #[cfg(feature = "test-hooks")]
    pub fn with_test_hooks(output_directory: PathBuf) -> (Self, TestHooks) {
        let (worker_hooks, test_hooks) = hooks::pair();
        (
            Self::spawn(output_directory, Some(worker_hooks)),
            test_hooks,
        )
    }

    fn spawn(
        output_directory: PathBuf,
        #[cfg(feature = "test-hooks")] hooks: Option<hooks::WorkerHooks>,
    ) -> Self {
        let rendering_state = Arc::new(RenderingState {
            completed_samples_in_frame: AtomicU64::new(0),
            completed_frames: AtomicUsize::new(0),
            worker_phase: AtomicWorkerPhase::new(WorkerPhase::Idle),
        });
        let (task_sender, task_receiver) = crossbeam_channel::bounded(1);

        Self {
            handle: Some(create_worker(
                rendering_state.clone(),
                task_receiver,
                #[cfg(feature = "test-hooks")]
                hooks,
            )),
            rendering_state,
            task_sender,
            stop_requested: Arc::new(AtomicBool::new(false)),
            output_directory,
        }
    }

    pub fn phase(&self) -> WorkerPhase {
        self.rendering_state.worker_phase.load(Relaxed)
    }

    pub fn is_idle(&self) -> bool {
        self.phase() == WorkerPhase::Idle
    }

    pub fn is_running(&self) -> bool {
        self.phase() == WorkerPhase::Running
    }

    pub fn is_shutdown(&self) -> bool {
        self.phase() == WorkerPhase::Shutdown
    }

    pub fn output_directory(&self) -> &Path {
        &self.output_directory
    }

    pub fn completed_samples_in_frame(&self) -> u64 {
        self.rendering_state
            .completed_samples_in_frame
            .load(Relaxed)
    }

    pub fn completed_frames(&self) -> usize {
        self.rendering_state.completed_frames.load(Relaxed)
    }

    pub fn start(
        &mut self,
        batch_name: String,
        raytracer_settings: Settings,
        projection: CameraProjection,
        camera_frames: Vec<CameraPose>,
        new_scene: Option<SceneSnapshot>,
    ) -> Result<(), RendererError> {
        if camera_frames.is_empty() {
            return Err(RendererError::NoFramesToRender);
        }

        if self.is_running() {
            return Err(RendererError::AlreadyRunning);
        }

        if self.is_shutdown() {
            return Err(RendererError::Shutdown);
        }

        self.rendering_state
            .worker_phase
            .store(WorkerPhase::Running, Relaxed);
        self.rendering_state.completed_frames.store(0, Relaxed);
        self.rendering_state
            .completed_samples_in_frame
            .store(0, Relaxed);
        self.stop_requested = Arc::new(AtomicBool::new(false));

        match self.task_sender.try_send(TaskCommand::Render(RenderTask {
            _batch_name: batch_name,
            raytracer_settings,
            _projection: projection,
            camera_frames,
            new_scene,
            stop_requested: self.stop_requested.clone(),
        })) {
            Ok(()) => Ok(()),
            Err(crossbeam_channel::TrySendError::Disconnected(_)) => {
                self.shutdown()?;
                Err(RendererError::WorkerDisconnected)
            }
            _ => unreachable!(),
        }
    }

    pub fn stop(&mut self) -> Result<(), RendererError> {
        if !self.is_running() {
            return Err(RendererError::NotRunning);
        }

        self.stop_requested.store(true, Relaxed);
        Ok(())
    }

    pub fn shutdown(&mut self) -> Result<(), RendererError> {
        let Some(handle) = self.handle.take() else {
            return Ok(());
        };

        self.stop_requested.store(true, Relaxed);

        let send_result = self.task_sender.send(TaskCommand::Shutdown);
        let worker_result = handle.join();

        self.rendering_state
            .worker_phase
            .store(WorkerPhase::Shutdown, Relaxed);

        worker_result.map_err(|_| RendererError::WorkerPanicked)??;
        send_result.map_err(|_| RendererError::WorkerDisconnected)?;

        Ok(())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

struct WorkerExitGuard<'a> {
    phase: &'a AtomicWorkerPhase,
}

impl Drop for WorkerExitGuard<'_> {
    fn drop(&mut self) {
        self.phase.store(WorkerPhase::Shutdown, Relaxed);
    }
}

fn create_worker(
    rendering_state: Arc<RenderingState>,
    task_receiver: Receiver<TaskCommand>,
    #[cfg(feature = "test-hooks")] hooks: Option<hooks::WorkerHooks>,
) -> JoinHandle<Result<(), WorkerError>> {
    thread::spawn(move || -> Result<(), WorkerError> {
        let _exit_guard = WorkerExitGuard {
            phase: &rendering_state.worker_phase,
        };
        macro_rules! checkpoint {
            ($event:ident) => {
                #[cfg(feature = "test-hooks")]
                if let Some(hooks) = &hooks {
                    hooks.checkpoint(Checkpoint::$event)?;
                }
            };
        }

        'task_loop: loop {
            match task_receiver.recv() {
                Ok(TaskCommand::Render(task)) => {
                    if task.new_scene.is_some() {
                        checkpoint!(SceneUpdatingStarted);
                        thread::sleep(Duration::from_secs(3));
                        checkpoint!(SceneUpdatingCompleted);
                    }
                    checkpoint!(RenderingStarted);
                    for _ in 0..task.camera_frames.len() {
                        rendering_state.completed_samples_in_frame.store(0, Relaxed);
                        let samples_per_frame = task.raytracer_settings.grid().samples_per_frame();
                        let batch_count = 12;
                        let batch = samples_per_frame / batch_count;
                        for _ in 0..batch_count {
                            if task.stop_requested.load(Relaxed) {
                                rendering_state.reset();
                                checkpoint!(RenderingStopped);
                                continue 'task_loop;
                            }
                            thread::sleep(Duration::from_millis(200));
                            rendering_state
                                .completed_samples_in_frame
                                .fetch_add(batch, Relaxed);
                        }
                        rendering_state
                            .completed_samples_in_frame
                            .store(samples_per_frame, Relaxed);
                        rendering_state.completed_frames.fetch_add(1, Relaxed);
                        checkpoint!(FrameCompleted);
                    }
                    rendering_state
                        .worker_phase
                        .store(WorkerPhase::Idle, Relaxed);
                    checkpoint!(RenderingCompleted);
                }
                Ok(TaskCommand::Shutdown) => break 'task_loop,
                Err(crossbeam_channel::RecvError) => {
                    return Err(WorkerError::TaskChannelDisconnected);
                }
            }
        }
        Ok(())
    })
}
