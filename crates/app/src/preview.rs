use bevy::camera::visibility::RenderLayers;
use bevy::camera_controller::free_camera::{FreeCamera, FreeCameraPlugin};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::world_serialization::WorldInstanceReady;
use bevy::{camera, prelude::*};
use bevy_egui::{EguiTextureHandle, EguiUserTextures};

#[derive(Deref, Resource)]
pub struct RenderTarget {
    pub handle: Handle<Image>,
}

pub struct Layer;

impl Plugin for Layer {
    fn build(&self, app: &mut App) {
        app.insert_resource(DirectionalLightShadowMap { size: 4096 })
            .add_plugins(FreeCameraPlugin)
            .add_systems(Startup, setup);
    }
}

#[derive(Component)]
struct CameraMarker;

fn setup(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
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

    let preview_pass_layer = RenderLayers::layer(1);

    commands.spawn((
        Camera3d::default(),
        Camera {
            // render before the "main pass" camera
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        FreeCamera {
            sensitivity: 0.2,
            friction: 25.0,
            walk_speed: 3.0,
            run_speed: 9.0,
            ..default()
        },
        CameraMarker,
        camera::RenderTarget::Image(handle.into()),
        Transform::from_xyz(0.7, 0.7, 1.0).looking_at(Vec3::new(0.0, 0.3, 0.0), Vec3::Y),
        EnvironmentMapLight {
            diffuse_map: asset_server.load("environment_maps/pisa/diffuse.ktx2"),
            specular_map: asset_server.load("environment_maps/pisa/specular.ktx2"),
            intensity: 250.0,
            ..default()
        },
        preview_pass_layer.clone(),
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 1.6,
            ..default()
        }
        .build(),
        preview_pass_layer.clone(),
    ));

    commands
        .spawn((
            WorldAssetRoot(asset_server.load(
                GltfAssetLabel::Scene(0).from_asset("models/flight_helmet/FlightHelmet.gltf"),
            )),
            preview_pass_layer,
        ))
        .observe(apply_preview_render_layers);
}

fn apply_preview_render_layers(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    render_layers: Query<&RenderLayers>,
    mut commands: Commands,
) {
    let Ok(layers) = render_layers.get(ready.entity) else {
        return;
    };

    for entity in children.iter_descendants(ready.entity) {
        commands.entity(entity).insert(layers.clone());
    }
}
