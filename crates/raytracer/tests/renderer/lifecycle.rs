use super::{pause_after_frames, resume_until_outcome, start};
use raytracer::{
    Renderer,
    renderer::{self, hooks, worker},
};

#[test]
fn initialized_renderer_is_idle() {
    let renderer = Renderer::new(".".into());
    assert_eq!(renderer.phase(), worker::Phase::Idle);
}

#[test]
fn empty_recording_leaves_renderer_idle() {
    let mut renderer = Renderer::new(".".into());
    assert_eq!(
        start(&mut renderer, 0),
        Err(renderer::Error::NoFramesToRender)
    );
    assert_eq!(renderer.phase(), worker::Phase::Idle);
}

#[test]
fn start_runs_until_all_frames_are_complete() {
    let (mut renderer, hooks) = Renderer::with_test_hooks(".".into());
    start(&mut renderer, 3).unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Running);

    pause_after_frames(&hooks, 2);
    assert_eq!(renderer.phase(), worker::Phase::Running);
    assert_eq!(renderer.completed_frames(), 2);

    hooks.resume().unwrap();
    assert_eq!(
        hooks.wait_for_checkpoint_and_resume(),
        Ok(hooks::Checkpoint::FrameCompleted)
    );
    assert_eq!(
        hooks.wait_for_checkpoint_and_resume(),
        Ok(hooks::Checkpoint::RenderingCompleted)
    );
    assert_eq!(renderer.phase(), worker::Phase::Idle);
    assert_eq!(renderer.completed_frames(), 3);
}

#[test]
fn double_start_is_rejected() {
    let (mut renderer, hooks) = Renderer::with_test_hooks(".".into());
    start(&mut renderer, 3).unwrap();
    assert_eq!(
        start(&mut renderer, 1),
        Err(renderer::Error::AlreadyRunning)
    );

    pause_after_frames(&hooks, 2);
    assert_eq!(
        start(&mut renderer, 1),
        Err(renderer::Error::AlreadyRunning)
    );
    assert_eq!(renderer.completed_frames(), 2);
    renderer.stop().unwrap();
    resume_until_outcome(&hooks, hooks::Checkpoint::RenderingStopped);
}

#[test]
fn stop_on_idle_is_rejected() {
    let mut renderer = Renderer::new(".".into());
    assert_eq!(renderer.stop(), Err(renderer::Error::NotRunning));
    assert_eq!(renderer.phase(), worker::Phase::Idle);
}

#[test]
fn stop_immediately_after_start() {
    let (mut renderer, hooks) = Renderer::with_test_hooks(".".into());
    start(&mut renderer, 1).unwrap();
    renderer.stop().unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Running);

    pause_after_frames(&hooks, 0);
    resume_until_outcome(&hooks, hooks::Checkpoint::RenderingStopped);
    assert_eq!(renderer.phase(), worker::Phase::Idle);
}

#[test]
fn repeated_stop_is_accepted_only_while_cancellation_is_pending() {
    for completed in [0, 2] {
        let (mut renderer, hooks) = Renderer::with_test_hooks(".".into());
        start(&mut renderer, 3).unwrap();
        pause_after_frames(&hooks, completed);

        renderer.stop().unwrap();
        renderer.stop().unwrap();
        assert_eq!(
            start(&mut renderer, 1),
            Err(renderer::Error::AlreadyRunning)
        );

        resume_until_outcome(&hooks, hooks::Checkpoint::RenderingStopped);
        assert_eq!(renderer.phase(), worker::Phase::Idle);
        assert_eq!(renderer.stop(), Err(renderer::Error::NotRunning));
    }
}

#[test]
fn start_and_stop_after_shutdown_are_rejected() {
    let mut renderer = Renderer::new(".".into());
    renderer.shutdown().unwrap();
    assert_eq!(start(&mut renderer, 1), Err(renderer::Error::Shutdown));
    assert_eq!(renderer.stop(), Err(renderer::Error::NotRunning));
    assert_eq!(renderer.phase(), worker::Phase::Shutdown);
}

#[test]
fn shutdown_on_idle_is_permanent() {
    let mut renderer = Renderer::new(".".into());
    renderer.shutdown().unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Shutdown);
    renderer.shutdown().unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Shutdown);
}

#[test]
fn shutdown_immediately_after_start() {
    let mut renderer = Renderer::new(".".into());
    start(&mut renderer, 3).unwrap();
    renderer.shutdown().unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Shutdown);
}

#[test]
fn shutdown_after_progress_stops_the_job() {
    let (mut renderer, hooks) = Renderer::with_test_hooks(".".into());
    start(&mut renderer, 3).unwrap();
    pause_after_frames(&hooks, 2);

    let checkpoints = std::thread::spawn(move || {
        resume_until_outcome(&hooks, hooks::Checkpoint::RenderingStopped);
    });
    renderer.shutdown().unwrap();
    checkpoints.join().unwrap();
    assert_eq!(renderer.phase(), worker::Phase::Shutdown);
}
