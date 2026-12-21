use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::{camera, prelude::*};
use bevy_egui::{EguiTextureHandle, EguiUserTextures};

use crate::scene::{MainCameraMarker, SceneLoaded};

#[derive(Deref, Resource)]
pub struct RenderTarget {
    pub handle: Handle<Image>,
}

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_observer(assign_camera_render_target);
    }
}

fn setup(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };

    let image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8UnormSrgb,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        data: None,
        ..default()
    };

    let handle = images.add(image);
    egui_user_textures.add_image(EguiTextureHandle::Strong(handle.clone()));
    commands.insert_resource(RenderTarget {
        handle: handle.clone(),
    });
}

fn assign_camera_render_target(
    _: On<SceneLoaded>,
    render_target: Res<RenderTarget>,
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
