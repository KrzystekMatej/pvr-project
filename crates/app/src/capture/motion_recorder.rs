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

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Phase {
    #[default]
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

#[derive(PartialEq, Eq, Debug, Error)]
pub enum MotionRecorderError {
    #[error("Sample interval has to be positive")]
    SampleIntervalNotPositive,
    #[error("Motion recorder is in use!")]
    RecorderAlreadyInUse,
    #[error("Only active motion recorders can be stopped!")]
    RecorderNotActive,
}

impl MotionRecorder {
    pub fn new() -> Self {
        Self {
            sample_interval: 0.0,
            phase: Phase::Idle,
            elapsed_time: 0.0,
            next_sample_time: 0.0,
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
        if sample_interval <= 0.0 {
            return Err(MotionRecorderError::SampleIntervalNotPositive);
        }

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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{app::App, ecs::entity::Entity};
    use std::time::Duration;

    fn test_app() -> App {
        let mut app = App::new();
        app.init_resource::<Time>().add_plugins(Plugin);
        app
    }

    fn spawn_recorder(app: &mut App, interval: f32, transform: Transform) -> Entity {
        let mut recorder = MotionRecorder::new();
        recorder.start(interval).unwrap();
        app.world_mut().spawn((recorder, transform)).id()
    }

    fn advance(app: &mut App, milliseconds: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(milliseconds));
        app.update();
    }

    fn recorder(app: &App, entity: Entity) -> &MotionRecorder {
        app.world().get::<MotionRecorder>(entity).unwrap()
    }

    mod lifecycle {
        use super::*;

        #[test]
        fn nonpositive_interval() {
            let mut recorder = MotionRecorder::new();
            for interval in [0.0, -1.0] {
                assert_eq!(
                    recorder.start(interval),
                    Err(MotionRecorderError::SampleIntervalNotPositive)
                );
                assert_eq!(recorder.phase(), Phase::Idle);
            }
        }

        #[test]
        fn stop_before_activation_and_repeated_start() {
            let mut recorder = MotionRecorder::new();
            assert_eq!(recorder.stop(), Err(MotionRecorderError::RecorderNotActive));
            recorder.start(0.25).unwrap();
            assert_eq!(recorder.stop(), Err(MotionRecorderError::RecorderNotActive));
            assert_eq!(
                recorder.start(1.0),
                Err(MotionRecorderError::RecorderAlreadyInUse)
            );
            assert_eq!(recorder.phase(), Phase::Start);
        }

        #[test]
        fn bevy_update() {
            let mut app = test_app();
            let entity = spawn_recorder(&mut app, 0.25, Transform::IDENTITY);
            app.update();
            {
                let mut active = app.world_mut().get_mut::<MotionRecorder>(entity).unwrap();
                assert_eq!(active.phase(), Phase::Active);
                assert_eq!(
                    active.start(1.0),
                    Err(MotionRecorderError::RecorderAlreadyInUse)
                );
            }
            advance(&mut app, 250);
            {
                let mut active = app.world_mut().get_mut::<MotionRecorder>(entity).unwrap();
                active.stop().unwrap();
                assert_eq!(active.phase(), Phase::Finished);
                assert_eq!(active.stop(), Err(MotionRecorderError::RecorderNotActive));
            }

            advance(&mut app, 500);
            let samples = recorder(&app, entity).samples();
            assert_eq!(samples.len(), 2);
            assert_eq!(samples[1].time, 0.25);
        }
    }

    mod resampling {
        use super::*;

        fn frame_count(interval: f32, sample_times: &[f32]) -> usize {
            let mut recorder = MotionRecorder::new();
            recorder.start(interval).unwrap();
            for &time in sample_times {
                recorder.samples.push(MotionSample {
                    time,
                    state: MotionState {
                        translation: Vec3::ZERO,
                        rotation: Quat::IDENTITY,
                    },
                });
            }
            recorder.resample_motion().len()
        }

        #[test]
        fn empty_and_single_sample_recordings() {
            assert_eq!(frame_count(0.5, &[]), 0);
            assert_eq!(frame_count(0.5, &[0.0]), 1);
        }

        #[test]
        fn includes_the_first_frame_and_each_complete_interval() {
            assert_eq!(frame_count(0.5, &[0.0, 0.25]), 1);
            assert_eq!(frame_count(0.5, &[0.0, 1.0]), 3);
            assert_eq!(frame_count(0.5, &[0.0, 1.25]), 3);
        }

        #[test]
        fn extra_samples_between_endpoints_preserve_frame_count() {
            assert_eq!(frame_count(0.5, &[0.0, 2.0]), 5);
            assert_eq!(frame_count(0.5, &[0.0, 1.25, 1.5, 2.0]), 5);
        }
    }
}
