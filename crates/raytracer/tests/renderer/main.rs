mod lifecycle;

use glam::{Quat, UVec2, Vec3};
use raytracer::{
    CameraPose, CameraProjection, Renderer, Settings, SettingsRequest,
    renderer::{self, hooks},
};

fn start(renderer: &mut Renderer, frame_count: usize) -> Result<(), renderer::Error> {
    let settings = Settings::prepare(SettingsRequest::new(UVec2::new(4, 3), 1, 1, false)).settings;
    let frames = (0..frame_count)
        .map(|_| CameraPose {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        })
        .collect();

    renderer.start(
        "batch".into(),
        settings,
        CameraProjection::new(1.0, 0.1, 100.0),
        frames,
        None,
    )
}

fn pause_after_frames(hooks: &hooks::Controller, count: usize) {
    assert_eq!(
        hooks.wait_for_checkpoint(),
        Ok(hooks::Checkpoint::RenderingStarted)
    );
    for _ in 0..count {
        hooks.resume().unwrap();
        assert_eq!(
            hooks.wait_for_checkpoint(),
            Ok(hooks::Checkpoint::FrameCompleted)
        );
    }
}

fn resume_until_outcome(hooks: &hooks::Controller, expected: hooks::Checkpoint) {
    hooks.resume().unwrap();
    assert_eq!(hooks.wait_for_checkpoint_and_resume(), Ok(expected));
}
