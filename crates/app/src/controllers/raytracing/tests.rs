use super::{Plugin, Runtime};

use crate::{
    controllers::camera_recording, motion_recorder::MotionRecorder, scene::MainCameraMarker,
};
use bevy::prelude::*;
use std::time::Duration;

fn create_app_with_running_recorder(target_fps: u32) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<bevy_egui::EguiUserTextures>()
        .init_resource::<Assets<Image>>()
        .add_plugins((camera_recording::Plugin, Plugin));
    let camera = app
        .world_mut()
        .spawn((MainCameraMarker, Transform::IDENTITY))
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
