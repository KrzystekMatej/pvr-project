use bevy::{
    app::Update,
    ecs::{
        component::Component,
        system::{Query, Res},
    },
    math::{Quat, Vec3},
    time::Time,
    transform::components::Transform,
};
use thiserror::Error;

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, update_motion_recorders);
    }
}

#[derive(Clone, Copy)]
pub struct MotionState {
    pub translation: Vec3,
    pub rotation: Quat,
}

pub struct MotionSample {
    pub state: MotionState,
    pub time: f32,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Phase {
    Idle,
    Start,
    Active,
    Finished,
}

#[derive(Component)]
pub struct MotionRecorder {
    sample_interval: f32,
    phase: Phase,
    elapsed_time: f32,
    next_sample_time: f32,
    samples: Vec<MotionSample>,
}

#[derive(Debug, Error)]
pub enum MotionRecorderError {
    #[error("Motion recorder is in use!")]
    RecorderAlreadyInUse,
    #[error("Only active motion recorders can be stopped!")]
    RecorderNotActive,
}

impl MotionRecorder {
    pub fn new(sample_interval: f32) -> Self {
        Self {
            sample_interval,
            phase: Phase::Idle,
            elapsed_time: 0.0,
            next_sample_time: sample_interval,
            samples: Vec::new(),
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn samples(&self) -> &[MotionSample] {
        &self.samples
    }

    pub fn start(&mut self, sample_interval: f32) -> Result<(), MotionRecorderError> {
        if self.phase == Phase::Idle || self.phase == Phase::Finished {
            self.sample_interval = sample_interval;
            self.phase = Phase::Start;
            return Ok(());
        }
        Err(MotionRecorderError::RecorderAlreadyInUse)
    }

    pub fn stop(&mut self) -> Result<(), MotionRecorderError> {
        if self.phase == Phase::Active {
            self.phase = Phase::Finished;
            return Ok(());
        }
        Err(MotionRecorderError::RecorderNotActive)
    }

    pub fn resample_motion(&self) -> Vec<MotionState> {
        debug_assert!(self.sample_interval > 0.0);

        if self.samples.is_empty() {
            return Vec::new();
        }

        if self.samples.len() == 1 {
            return vec![self.samples[0].state];
        }

        let first_sample_time = self.samples[0].time;
        let last_sample_time = self.samples.last().unwrap().time;
        let duration = last_sample_time - first_sample_time;

        let mut resampled =
            Vec::with_capacity((duration / self.sample_interval).floor() as usize + 1);
        resampled.push(self.samples[0].state);

        for i in 1..self.samples().len() {
            let previous = &self.samples[i - 1];
            let current = &self.samples[i];

            debug_assert!(current.time > previous.time);

            loop {
                let target_time = first_sample_time + resampled.len() as f32 * self.sample_interval;

                if target_time > current.time {
                    break;
                }

                let t = (target_time - previous.time) / (current.time - previous.time);
                resampled.push(MotionState {
                    translation: previous
                        .state
                        .translation
                        .lerp(current.state.translation, t),
                    rotation: previous.state.rotation.slerp(current.state.rotation, t),
                });
            }
        }

        resampled
    }

    pub fn expected_sample_count(&self) -> u32 {
        (self.elapsed_time / self.sample_interval) as u32
    }
}

fn update_motion_recorders(time: Res<Time>, query: Query<(&mut MotionRecorder, &Transform)>) {
    for (mut recorder, transform) in query {
        if recorder.phase == Phase::Start {
            recorder.samples.clear();
            recorder.phase = Phase::Active;
            recorder.elapsed_time = 0.0;
            recorder.next_sample_time = recorder.sample_interval;

            recorder.samples.push(MotionSample {
                state: MotionState {
                    translation: transform.translation,
                    rotation: transform.rotation,
                },
                time: 0.0,
            });
            continue;
        }

        if recorder.phase != Phase::Active {
            continue;
        }

        recorder.elapsed_time += time.delta_secs();

        if recorder.elapsed_time >= recorder.next_sample_time {
            let elapsed_time = recorder.elapsed_time;
            recorder.samples.push(MotionSample {
                state: MotionState {
                    translation: transform.translation,
                    rotation: transform.rotation,
                },
                time: elapsed_time,
            });
            recorder.next_sample_time =
                (recorder.expected_sample_count() + 1) as f32 * recorder.sample_interval;
        }
    }
}
