mod capture;
mod desktop;
mod preview;
mod raytracer;
mod scene;
mod ui;
use bevy::app::{App, AppExit};

fn main() -> AppExit {
    App::new()
        .add_plugins((
            desktop::Plugin,
            capture::camera_recorder::Plugin,
            raytracer::Plugin,
            scene::Plugin,
            preview::Plugin,
            ui::render::Plugin,
        ))
        .run()
}
