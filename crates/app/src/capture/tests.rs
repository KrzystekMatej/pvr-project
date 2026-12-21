use std::time::Duration;

use super::{camera_recorder, motion_recorder::MotionRecorder};
use crate::scene::MainCameraMarker;
use bevy::prelude::*;

fn create_app_with_running_recorder(target_fps: u32) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .add_plugins(camera_recorder::Plugin);
    app.world_mut()
        .spawn((MainCameraMarker, Transform::IDENTITY));
    app.world_mut().trigger(camera_recorder::Start {
        settings: camera_recorder::Settings { target_fps },
    });
    app.update();
    app
}

#[test]
fn start_camera_recorder() {
    let app = create_app_with_running_recorder(60);

    let state = app.world().resource::<camera_recorder::State>();
    assert!(state.phase == camera_recorder::Phase::Active);
    assert_eq!(state.done_frames, 1);
    assert_eq!(
        app.world()
            .resource::<camera_recorder::Settings>()
            .target_fps,
        60
    );
}

#[test]
fn start_clamps_target_fps() {
    use camera_recorder::Settings;

    for (requested, expected) in [
        (0, Settings::MIN_TARGET_FPS),
        (Settings::MAX_TARGET_FPS + 1, Settings::MAX_TARGET_FPS),
    ] {
        let app = create_app_with_running_recorder(requested);
        assert_eq!(app.world().resource::<Settings>().target_fps, expected);
        let state = app.world().resource::<camera_recorder::State>();
        assert!(state.phase == camera_recorder::Phase::Active);
    }
}

#[test]
fn stop_camera_recorder() {
    let mut app = create_app_with_running_recorder(60);
    let frames_before_stop = app.world().resource::<camera_recorder::State>().done_frames;

    app.world_mut().trigger(camera_recorder::Stop {});
    advance_app_time(&mut app, 100);

    let state = app.world().resource::<camera_recorder::State>();
    assert!(state.phase == camera_recorder::Phase::Finished);
    assert_eq!(state.done_frames, frames_before_stop);
}

fn main_camera_recorder(app: &mut App) -> &MotionRecorder {
    let world = app.world_mut();
    world
        .query_filtered::<&MotionRecorder, With<MainCameraMarker>>()
        .single(world)
        .unwrap()
}

fn advance_app_time(app: &mut App, milliseconds: u64) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(milliseconds));
    app.update();
}

#[test]
fn record_more_frames() {
    let mut app = create_app_with_running_recorder(60);
    let initial_count = main_camera_recorder(&mut app).samples().len();

    for milliseconds in [20, 50, 100] {
        advance_app_time(&mut app, milliseconds);
        let sample_count = main_camera_recorder(&mut app).samples().len();
        let state = app.world().resource::<camera_recorder::State>();
        assert_eq!(state.done_frames, sample_count);
    }

    assert!(main_camera_recorder(&mut app).samples().len() > initial_count);
}
