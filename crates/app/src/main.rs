mod controllers;
mod desktop;
mod motion_recorder;
mod preview;
mod render_target;
mod scene;
mod ui;
use bevy::app::{App, AppExit};

fn main() -> AppExit {
    App::new()
        .add_plugins((
            desktop::Plugin,
            controllers::camera_recording::Plugin,
            controllers::raytracing::Plugin,
            scene::Plugin,
            preview::Plugin,
            ui::rendering::Plugin,
        ))
        .run()
}
