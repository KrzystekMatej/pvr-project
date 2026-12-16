mod camera_recorder;
mod desktop;
mod raytracer;
mod scene_display;
mod scene_preview;
mod ui;
use bevy::app::App;

fn main() {
    App::new()
        .add_plugins(desktop::Layer)
        .add_plugins(camera_recorder::Layer)
        .add_plugins(raytracer::Layer)
        .add_plugins(scene_preview::Layer)
        .add_plugins(ui::Layer)
        .run();
}
