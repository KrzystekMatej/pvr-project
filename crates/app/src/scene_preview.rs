use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::{camera, prelude::*};
use bevy_egui::{EguiTextureHandle, EguiUserTextures};

#[derive(Deref, Resource)]
pub struct PreviewRenderTarget {
    pub handle: Handle<Image>,
}

pub struct Layer;

impl Plugin for Layer {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, rotate);
    }
}

#[derive(Component)]
struct PreviewCamera;

#[derive(Component)]
pub struct PreviewPassCube;

fn setup(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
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
    commands.insert_resource(PreviewRenderTarget {
        handle: handle.clone(),
    });

    let cube_handle = meshes.add(Cuboid::new(4.0, 4.0, 4.0));
    let default_material = StandardMaterial {
        base_color: Color::srgb(0.8, 0.7, 0.6),
        reflectance: 0.02,
        unlit: false,
        ..default()
    };
    let preview_material_handle = materials.add(default_material.clone());

    let preview_pass_layer = camera::visibility::RenderLayers::layer(1);
    commands
        .spawn((
            Mesh3d(cube_handle),
            MeshMaterial3d(preview_material_handle),
            Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
        ))
        .insert(PreviewPassCube)
        .insert(preview_pass_layer.clone());

    commands
        .spawn((
            PointLight::default(),
            Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)),
        ))
        .insert(preview_pass_layer.clone());

    commands
        .spawn((
            Camera3d::default(),
            Camera {
                // render before the "main pass" camera
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::BLACK),
                ..default()
            },
            PreviewCamera,
            camera::RenderTarget::Image(handle.into()),
            Transform::from_translation(Vec3::new(0.0, 0.0, 15.0))
                .looking_at(Vec3::default(), Vec3::Y),
        ))
        .insert(preview_pass_layer);
}

// Rotates the cubes.
#[allow(clippy::type_complexity)]
fn rotate(time: Res<Time>, mut query: Query<&mut Transform, With<PreviewPassCube>>) {
    for mut transform in &mut query {
        transform.rotate_x(1.5 * time.delta_secs());
        transform.rotate_z(1.3 * time.delta_secs());
    }
}
