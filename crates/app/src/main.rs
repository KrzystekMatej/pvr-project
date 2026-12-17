mod camera_recorder;
mod desktop;
mod preview;
mod raytracer;
mod scene_display;
mod ui;
use bevy::app::App;

fn main() {
    App::new()
        .add_plugins(desktop::Layer)
        .add_plugins(camera_recorder::Layer)
        .add_plugins(raytracer::Layer)
        .add_plugins(preview::Layer)
        .add_plugins(ui::Layer)
        .run();
}
