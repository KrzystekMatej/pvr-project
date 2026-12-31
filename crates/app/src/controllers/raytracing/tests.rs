use super::{Phase, Plugin, Runtime, Settings, Start, Status, Stop};

use crate::{
    controllers::camera_recording, motion_recorder::MotionRecorder, scene::MainCameraMarker,
};
use bevy::prelude::*;
use raytracer::{Renderer, renderer::hooks};
use std::time::Duration;

fn create_app_with_running_recorder(target_fps: u32) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<bevy_egui::EguiUserTextures>()
        .init_resource::<Assets<Image>>()
        .add_plugins((camera_recording::Plugin, Plugin));
    let camera = app
        .world_mut()
        .spawn((
            MainCameraMarker,
            Transform::IDENTITY,
            Projection::Perspective(default()),
        ))
        .id();
    app.world_mut().trigger(camera_recording::Start {
        settings: camera_recording::Settings { target_fps },
    });
    app.update();
    (app, camera)
}

#[test]
fn camera_frames_stored_on_finish() {
    let (mut app, camera) = create_app_with_running_recorder(60);

    for x in [1.0, 2.0, 3.0] {
        let world = app.world_mut();
        *world.get_mut::<Transform>(camera).unwrap() =
            Transform::from_xyz(x, 0.0, 0.0).with_rotation(Quat::from_rotation_y(x));
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(50));
        app.update();
    }

    let expected_frames = app
        .world()
        .get::<MotionRecorder>(camera)
        .unwrap()
        .resample_motion();
    assert!(expected_frames.len() > 1);
    assert!(app.world().resource::<Runtime>().recorded_frames.is_empty());

    app.world_mut().trigger(camera_recording::Stop {});
    app.update();

    let recorded_frames = &app.world().resource::<Runtime>().recorded_frames;
    assert_eq!(recorded_frames.len(), expected_frames.len());
    for (recorded, expected) in recorded_frames.iter().zip(expected_frames) {
        assert_eq!(recorded.translation, expected.translation);
        assert_eq!(recorded.rotation, expected.rotation);
    }
}

fn create_app_with_running_raytracer() -> (App, hooks::Controller) {
    let (mut app, _) = create_app_with_running_recorder(2);
    let (renderer, hooks) = Renderer::with_test_hooks(".".into());
    app.world_mut().resource_mut::<Runtime>().renderer = renderer;

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(500));
    app.update();
    app.world_mut().trigger(camera_recording::Stop {});
    app.update();
    assert_eq!(app.world().resource::<Status>().phase, Phase::Ready);

    app.world_mut().trigger(Start {
        settings: Settings {
            grid_size: UVec2::new(4, 3),
            spp: 4,
            ..default()
        },
    });
    assert_eq!(
        hooks.wait_for_checkpoint(),
        Ok(hooks::Checkpoint::RenderingStarted)
    );
    (app, hooks)
}

#[test]
fn start_and_stop_raytracer() {
    let (mut app, hooks) = create_app_with_running_raytracer();

    let status = app.world().resource::<Status>();
    assert_eq!(status.phase, Phase::Active);
    assert_eq!(status.completed_frames, 0);
    assert_eq!(status.total_frames, 2);
    assert_eq!(status.completed_samples_in_frame, 0);
    assert_eq!(status.samples_per_frame, 48);

    app.world_mut().trigger(Stop);
    app.update();
    assert_eq!(app.world().resource::<Status>().phase, Phase::Stopping);

    hooks.resume().unwrap();
    assert_eq!(
        hooks.wait_for_checkpoint_and_resume(),
        Ok(hooks::Checkpoint::RenderingStopped)
    );
    app.update();
    assert_eq!(app.world().resource::<Status>().phase, Phase::Ready);
}

#[test]
fn update_raytracing_progress_until_finished() {
    let (mut app, hooks) = create_app_with_running_raytracer();

    hooks.resume().unwrap();
    assert_eq!(
        hooks.wait_for_checkpoint(),
        Ok(hooks::Checkpoint::FrameCompleted)
    );
    app.update();

    let status = app.world().resource::<Status>();
    assert_eq!(status.phase, Phase::Active);
    assert_eq!(status.completed_frames, 1);
    assert_eq!(status.completed_samples_in_frame, status.samples_per_frame);

    hooks.resume().unwrap();
    assert_eq!(
        hooks.wait_for_checkpoint_and_resume(),
        Ok(hooks::Checkpoint::FrameCompleted)
    );
    assert_eq!(
        hooks.wait_for_checkpoint_and_resume(),
        Ok(hooks::Checkpoint::RenderingCompleted)
    );
    app.update();

    let status = app.world().resource::<Status>();
    assert_eq!(status.phase, Phase::Ready);
    assert_eq!(status.completed_frames, 2);
}
