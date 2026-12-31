use atomic_enum::atomic_enum;
use crossbeam_channel::Receiver;
use std::{
    sync::{
        Arc,
        atomic::{
            AtomicBool, AtomicU64, AtomicUsize,
            Ordering::{Acquire, Relaxed, Release},
        },
    },
    thread,
    time::Duration,
};

#[cfg(feature = "test-hooks")]
use super::hooks;
use crate::{CameraPose, CameraProjection, SceneSnapshot, Settings};

#[atomic_enum]
#[derive(PartialEq, Eq)]
pub enum Phase {
    Idle,
    Running,
    Shutdown,
}

pub struct Status {
    completed_samples_in_frame: AtomicU64,
    completed_frames: AtomicUsize,
    phase: AtomicPhase,
}

impl Status {
    pub(super) fn new() -> Self {
        Self {
            completed_samples_in_frame: AtomicU64::new(0),
            completed_frames: AtomicUsize::new(0),
            phase: AtomicPhase::new(Phase::Idle),
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase.load(Relaxed)
    }

    pub fn completed_samples_in_frame(&self) -> u64 {
        self.completed_samples_in_frame.load(Relaxed)
    }

    pub fn completed_frames(&self) -> usize {
        self.completed_frames.load(Relaxed)
    }

    pub fn begin_rendering(&self) -> Result<(), Phase> {
        self.phase
            .compare_exchange(Phase::Idle, Phase::Running, Acquire, Relaxed)?;
        self.reset_progress();
        Ok(())
    }

    fn reset_progress(&self) {
        self.completed_frames.store(0, Relaxed);
        self.completed_samples_in_frame.store(0, Relaxed);
    }

    fn begin_frame(&self) {
        self.completed_samples_in_frame.store(0, Relaxed);
    }

    fn add_samples(&self, count: u64) {
        self.completed_samples_in_frame.fetch_add(count, Relaxed);
    }

    fn finish_frame(&self, samples_per_frame: u64) {
        self.completed_samples_in_frame
            .store(samples_per_frame, Relaxed);
        self.completed_frames.fetch_add(1, Relaxed);
    }

    fn finish_rendering(&self) {
        self.phase.store(Phase::Idle, Release);
    }
}

pub(super) enum Task {
    Render(RenderTask),
    Shutdown,
}

pub(super) struct RenderTask {
    pub _batch_name: String,
    pub settings: Settings,
    pub _projection: CameraProjection,
    pub camera_frames: Vec<CameraPose>,
    pub new_scene: Option<SceneSnapshot>,
    pub stop_requested: Arc<AtomicBool>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Task channel disconnected")]
    TaskChannelDisconnected,
    #[cfg(feature = "test-hooks")]
    #[error("Test hook failed: {0}")]
    Hook(#[from] hooks::SubjectError),
}

pub(super) struct Worker {
    status: Arc<Status>,
    task_receiver: Receiver<Task>,
    #[cfg(feature = "test-hooks")]
    hooks: Option<hooks::Subject>,
}

struct WorkerExitGuard<'a> {
    phase: &'a AtomicPhase,
}

impl Drop for WorkerExitGuard<'_> {
    fn drop(&mut self) {
        self.phase.store(Phase::Shutdown, Relaxed);
    }
}

macro_rules! checkpoint {
    ($worker:expr, $event:ident) => {
        #[cfg(feature = "test-hooks")]
        if let Some(hooks) = &$worker.hooks {
            hooks.checkpoint(hooks::Checkpoint::$event)?;
        }
    };
}

impl Worker {
    pub fn new(
        status: Arc<Status>,
        task_receiver: Receiver<Task>,
        #[cfg(feature = "test-hooks")] hooks: Option<hooks::Subject>,
    ) -> Self {
        Self {
            status,
            task_receiver,
            #[cfg(feature = "test-hooks")]
            hooks,
        }
    }

    pub fn run(mut self) -> Result<(), Error> {
        let status = Arc::clone(&self.status);
        let _exit_guard = WorkerExitGuard {
            phase: &status.phase,
        };

        loop {
            match self.task_receiver.recv() {
                Ok(Task::Render(task)) => self.render(task)?,
                Ok(Task::Shutdown) => return Ok(()),
                Err(_) => return Err(Error::TaskChannelDisconnected),
            }
        }
    }

    fn render(&mut self, task: RenderTask) -> Result<(), Error> {
        if task.new_scene.is_some() {
            checkpoint!(self, SceneUpdatingStarted);
            thread::sleep(Duration::from_secs(3));
            checkpoint!(self, SceneUpdatingCompleted);
        }

        checkpoint!(self, RenderingStarted);
        let samples_per_frame = task.settings.grid().samples_per_frame();
        let batch_count = 12;
        let samples_per_batch = samples_per_frame / batch_count;

        for _ in task.camera_frames {
            self.status.begin_frame();
            for _ in 0..batch_count {
                if task.stop_requested.load(Relaxed) {
                    self.status.reset_progress();
                    self.status.finish_rendering();
                    checkpoint!(self, RenderingStopped);
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(200));
                self.status.add_samples(samples_per_batch);
            }
            self.status.finish_frame(samples_per_frame);
            checkpoint!(self, FrameCompleted);
        }
        self.status.finish_rendering();
        checkpoint!(self, RenderingCompleted);
        Ok(())
    }
}
