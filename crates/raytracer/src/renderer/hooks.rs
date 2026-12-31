use crossbeam_channel::{Receiver, RecvTimeoutError, SendTimeoutError, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq, Eq)]
pub enum Checkpoint {
    SceneUpdatingStarted,
    SceneUpdatingCompleted,
    RenderingStarted,
    FrameCompleted,
    RenderingStopped,
    RenderingCompleted,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ControllerError {
    #[error("Failed to resume worker: {0}")]
    SendResume(#[from] SendTimeoutError<()>),
    #[error("Failed to receive checkpoint: {0}")]
    ReceiveCheckpoint(#[from] RecvTimeoutError),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SubjectError {
    #[error("Failed to send checkpoint: {0}")]
    SendCheckpoint(#[from] SendTimeoutError<Checkpoint>),
    #[error("Failed to receive resume signal: {0}")]
    ReceiveResume(#[from] RecvTimeoutError),
}

#[derive(Clone)]
pub struct Controller {
    checkpoint_receiver: Receiver<Checkpoint>,
    resume_sender: Sender<()>,
}

impl Controller {
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

    pub fn wait_for_checkpoint(&self) -> Result<Checkpoint, ControllerError> {
        self.wait_for_checkpoint_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn wait_for_checkpoint_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Checkpoint, ControllerError> {
        Ok(self.checkpoint_receiver.recv_timeout(timeout)?)
    }

    pub fn resume(&self) -> Result<(), ControllerError> {
        self.resume_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn resume_timeout(&self, timeout: Duration) -> Result<(), ControllerError> {
        Ok(self.resume_sender.send_timeout((), timeout)?)
    }

    pub fn wait_for_checkpoint_and_resume(&self) -> Result<Checkpoint, ControllerError> {
        self.wait_for_checkpoint_and_resume_timeout(Self::DEFAULT_TIMEOUT)
    }

    pub fn wait_for_checkpoint_and_resume_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Checkpoint, ControllerError> {
        let start = Instant::now();
        let checkpoint = self.wait_for_checkpoint_timeout(timeout)?;
        self.resume_timeout(timeout.saturating_sub(start.elapsed()))?;
        Ok(checkpoint)
    }
}

pub struct Subject {
    checkpoint_sender: Sender<Checkpoint>,
    resume_receiver: Receiver<()>,
}

impl Subject {
    const TIMEOUT: Duration = Duration::from_secs(30);

    pub fn checkpoint(&self, checkpoint: Checkpoint) -> Result<(), SubjectError> {
        self.checkpoint_sender
            .send_timeout(checkpoint, Self::TIMEOUT)?;
        Ok(self.resume_receiver.recv_timeout(Self::TIMEOUT)?)
    }
}

pub fn pair() -> (Subject, Controller) {
    let (checkpoint_sender, checkpoint_receiver) = crossbeam_channel::bounded(0);
    let (resume_sender, resume_receiver) = crossbeam_channel::bounded(0);

    let subject = Subject {
        checkpoint_sender,
        resume_receiver,
    };
    let controller = Controller {
        checkpoint_receiver,
        resume_sender,
    };

    (subject, controller)
}
