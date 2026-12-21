use bevy::{
    diagnostic::{FrameCount, FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin},
    prelude::*,
    window::{PresentMode, WindowTheme},
};
use bevy_egui::input::egui_wants_any_keyboard_input;

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Raytracer".into(),
                    resolution: (1280, 720).into(),
                    resize_constraints: WindowResizeConstraints {
                        min_width: 800.0,
                        min_height: 450.0,
                        ..default()
                    },
                    present_mode: PresentMode::AutoVsync,
                    prevent_default_event_handling: false,
                    window_theme: Some(WindowTheme::Dark),
                    visible: false,
                    ..default()
                }),
                ..default()
            }),
            LogDiagnosticsPlugin::default(),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .add_systems(
            Update,
            (
                toggle_vsync.run_if(not(egui_wants_any_keyboard_input)),
                make_visible,
            ),
        );
    }
}

fn make_visible(mut window: Query<&mut Window>, frames: Res<FrameCount>) -> Result {
    let mut window = window.single_mut().panic()?;
    if frames.0 == 3 {
        window.visible = true;
    }
    Ok(())
}

fn toggle_vsync(input: Res<ButtonInput<KeyCode>>, mut window: Query<&mut Window>) -> Result {
    let mut window = window.single_mut().error()?;
    if (input.pressed(KeyCode::ControlRight) || input.pressed(KeyCode::ControlLeft))
        && input.just_pressed(KeyCode::KeyV)
    {
        window.present_mode = if matches!(window.present_mode, PresentMode::AutoVsync) {
            PresentMode::AutoNoVsync
        } else {
            PresentMode::AutoVsync
        };
        info!("PRESENT_MODE: {:?}", window.present_mode);
    }
    Ok(())
}
