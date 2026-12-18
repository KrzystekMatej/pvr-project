mod capture;
mod desktop;
mod preview;
mod raytracer;
mod scene;
mod ui;
use bevy::app::App;

fn main() {
    App::new()
        .add_plugins(desktop::Layer)
        .add_plugins(capture::camera_recorder::Layer)
        .add_plugins(raytracer::Layer)
        .add_plugins(scene::Layer)
        .add_plugins(preview::Layer)
        .add_plugins(ui::render::Layer)
        .run();
}
