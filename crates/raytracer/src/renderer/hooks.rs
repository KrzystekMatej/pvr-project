use crossbeam_channel::{Receiver, RecvTimeoutError, SendTimeoutError, Sender};
use std::time::{Duration, Instant};
use thiserror::Error;

use super::WorkerError;

pub(super) fn pair() -> (WorkerHooks, TestHooks) {
    let (checkpoint_sender, checkpoint_receiver) = crossbeam_channel::bounded(0);
    let (resume_sender, resume_receiver) = crossbeam_channel::bounded(0);

    let worker = WorkerHooks {
        checkpoint_sender,
        resume_receiver,
    };
    let test = TestHooks {
        checkpoint_receiver,
        resume_sender,
    };

    (worker, test)
}

pub struct TestHooks {
    checkpoint_receiver: Receiver<Checkpoint>,
    resume_sender: Sender<()>,
}

#[derive(PartialEq, Eq, Debug, Error)]
pub enum HookError {
    #[error("Failed to resume: {}", .0)]
    Send(#[from] SendTimeoutError<()>),
    #[error("Failed to receive checkpoint: {}", .0)]
    Recv(#[from] RecvTimeoutError),
}

impl TestHooks {
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

    pub fn wait_for_checkpoint(&self) -> Result<Checkpoint, HookError> {
        self.wait_for_checkpoint_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn wait_for_checkpoint_timeout(&self, timeout: Duration) -> Result<Checkpoint, HookError> {
        Ok(self.checkpoint_receiver.recv_timeout(timeout)?)
    }

    pub fn resume(&self) -> Result<(), HookError> {
        self.resume_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn resume_timeout(&self, timeout: Duration) -> Result<(), HookError> {
        Ok(self.resume_sender.send_timeout((), timeout)?)
    }

    pub fn wait_for_checkpoint_and_resume(&self) -> Result<Checkpoint, HookError> {
        self.wait_for_checkpoint_and_resume_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn wait_for_checkpoint_and_resume_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Checkpoint, HookError> {
        let start = Instant::now();
        let checkpoint = self.wait_for_checkpoint_timeout(timeout)?;
        self.resume_timeout(timeout.saturating_sub(start.elapsed()))?;
        Ok(checkpoint)
    }
}

pub(super) struct WorkerHooks {
    checkpoint_sender: Sender<Checkpoint>,
    resume_receiver: Receiver<()>,
}

impl WorkerHooks {
    const TIMEOUT: Duration = Duration::from_secs(30);

    pub(super) fn checkpoint(&self, checkpoint: Checkpoint) -> Result<(), WorkerError> {
        self.checkpoint_sender
            .send_timeout(checkpoint, Self::TIMEOUT)
            .map_err(|error| match error {
                SendTimeoutError::Timeout(_) => WorkerError::CheckpointTimeout,
                SendTimeoutError::Disconnected(_) => WorkerError::HookDisconnected,
            })?;

        self.resume_receiver
            .recv_timeout(Self::TIMEOUT)
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => WorkerError::ResumeTimeout,
                RecvTimeoutError::Disconnected => WorkerError::HookDisconnected,
            })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Checkpoint {
    SceneUpdatingStarted,
    SceneUpdatingCompleted,
    RenderingStarted,
    FrameCompleted,
    RenderingStopped,
    RenderingCompleted,
}
