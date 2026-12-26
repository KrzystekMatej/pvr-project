use bevy::{camera, prelude::*};

use crate::{
    render_target,
    scene::{MainCameraMarker, SceneLoaded},
};

pub struct Plugin;

pub struct RenderTargetMarker;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, render_target::setup::<RenderTargetMarker>)
            .add_observer(assign_camera_render_target);
    }
}

fn assign_camera_render_target(
    _: On<SceneLoaded>,
    render_target: Res<render_target::Image<RenderTargetMarker>>,
    mut commands: Commands,
    camera_entity: Query<Entity, With<MainCameraMarker>>,
) -> Result {
    let camera_entity = camera_entity.single().error()?;
    commands
        .entity(camera_entity)
        .insert(camera::RenderTarget::Image(
            render_target.handle.clone().into(),
        ));
    Ok(())
}
