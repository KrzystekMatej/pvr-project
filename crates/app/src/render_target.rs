use std::marker::PhantomData;

use bevy::image::Image as BevyImage;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy_egui::{EguiTextureHandle, EguiUserTextures};

#[derive(Resource)]
pub struct Image<T> {
    pub handle: Handle<BevyImage>,
    marker: PhantomData<fn() -> T>,
}

impl<T> Image<T> {
    fn new(handle: Handle<BevyImage>) -> Self {
        Self {
            handle,
            marker: PhantomData,
        }
    }
}

pub fn setup<T: 'static>(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut images: ResMut<Assets<BevyImage>>,
    mut commands: Commands,
) {
    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };

    let image = BevyImage {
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
    commands.insert_resource(Image::<T>::new(handle.clone()));
}
