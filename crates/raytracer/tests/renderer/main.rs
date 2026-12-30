mod lifecycle;

use glam::{Quat, UVec2, Vec3};
use raytracer::{
    CameraPose, CameraProjection, Checkpoint, Renderer, RendererError, Settings, SettingsRequest,
    TestHooks,
};

fn start(renderer: &mut Renderer, frame_count: usize) -> Result<(), RendererError> {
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

fn pause_after_frames(hooks: &TestHooks, count: usize) {
    assert_eq!(
        hooks.wait_for_checkpoint(),
        Ok(Checkpoint::RenderingStarted)
    );
    for _ in 0..count {
        hooks.resume().unwrap();
        assert_eq!(hooks.wait_for_checkpoint(), Ok(Checkpoint::FrameCompleted));
    }
}

fn resume_until_outcome(hooks: &TestHooks, expected: Checkpoint) {
    hooks.resume().unwrap();
    assert_eq!(hooks.wait_for_checkpoint_and_resume(), Ok(expected));
}
