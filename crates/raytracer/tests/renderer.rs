use std::path::PathBuf;

use glam::{Quat, Vec3};
use raytracer::{CameraPose, CameraProjection, RenderError, Renderer, Settings, SettingsRequest};

fn test_renderer() -> Renderer {
    let test_output_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .unwrap()
        .to_path_buf()
        .join("renderer_output");
    Renderer::new(test_output_directory)
}

fn test_settings() -> Settings {
    Settings::prepare(SettingsRequest::new(
        glam::UVec2 { x: 1280, y: 720 },
        64,
        10,
        true,
    ))
    .settings
}

fn test_projection() -> CameraProjection {
    CameraProjection::new(std::f32::consts::PI / 2.0, f32::EPSILON, f32::INFINITY)
}

fn test_camera_frames() -> Vec<CameraPose> {
    vec![
        CameraPose {
            translation: Vec3::new(0.0, 1.5, 4.0),
            rotation: Quat::IDENTITY,
        },
        CameraPose {
            translation: Vec3::new(0.4, 1.5, 4.0),
            rotation: Quat::from_rotation_y(0.10),
        },
        CameraPose {
            translation: Vec3::new(0.8, 1.5, 4.0),
            rotation: Quat::from_rotation_y(0.20),
        },
    ]
}

#[test]
fn initialized_renderer_is_idle() {
    let renderer = test_renderer();

    assert!(!renderer.is_running());
    assert!(renderer.current_job().is_none());
}

#[test]
fn start_renderer_with_no_camera_frames() {
    let mut renderer = test_renderer();

    assert_eq!(
        renderer.start(
            String::from("batch_0"),
            test_settings(),
            test_projection(),
            Vec::new(),
        ),
        Err(RenderError::NoFramesToRender)
    );
}

fn run_start_with_test_params(
    renderer: &mut Renderer,
    batch_name: String,
) -> Result<(), RenderError> {
    renderer.start(
        batch_name,
        test_settings(),
        test_projection(),
        test_camera_frames(),
    )
}

#[test]
fn start_renderer() {
    let mut renderer = test_renderer();
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_0")),
        Ok(())
    );
    assert!(renderer.is_running());
    assert!(renderer.current_job().is_some());
}

#[test]
fn stop_inactive_renderer() {
    let mut renderer = test_renderer();
    assert_eq!(renderer.stop(), Err(RenderError::NotActive));
}

#[test]
fn stop_running_renderer() {
    let mut renderer = test_renderer();
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_0")),
        Ok(())
    );
    assert_eq!(renderer.stop(), Ok(()));
    assert!(!renderer.is_running());
    assert!(renderer.current_job().is_none());
}

#[test]
fn double_start() {
    let mut renderer = test_renderer();
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_0")),
        Ok(())
    );
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_1")),
        Err(RenderError::AlreadyStarted)
    );
}

#[test]
fn restart_after_stop() {
    let mut renderer = test_renderer();
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_0")),
        Ok(())
    );
    assert_eq!(renderer.stop(), Ok(()));
    assert_eq!(
        run_start_with_test_params(&mut renderer, String::from("batch_1")),
        Ok(())
    );
}
