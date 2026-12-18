use bevy::camera::visibility::RenderLayers;
use bevy::camera_controller::free_camera::{FreeCamera, FreeCameraPlugin};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::world_serialization::WorldInstanceReady;
use bevy::{camera, prelude::*};
use bevy_egui::{EguiTextureHandle, EguiUserTextures};

pub struct Layer;

pub const MAIN_SCENE_RENDER_LAYER: RenderLayers = RenderLayers::layer(1);

impl Plugin for Layer {
    fn build(&self, app: &mut App) {
        app.insert_resource(DirectionalLightShadowMap { size: 4096 })
            .add_plugins(FreeCameraPlugin)
            .add_systems(Startup, setup);
    }
}

#[derive(Component)]
pub struct MainCameraMarker;

#[derive(Event)]
pub struct SceneLoaded {}

fn setup(
    mut egui_user_textures: ResMut<EguiUserTextures>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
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
        MainCameraMarker,
        Transform::from_xyz(0.7, 0.7, 1.0).looking_at(Vec3::new(0.0, 0.3, 0.0), Vec3::Y),
        EnvironmentMapLight {
            diffuse_map: asset_server.load("environment_maps/pisa/diffuse.ktx2"),
            specular_map: asset_server.load("environment_maps/pisa/specular.ktx2"),
            intensity: 250.0,
            ..default()
        },
        MAIN_SCENE_RENDER_LAYER.clone(),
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
        MAIN_SCENE_RENDER_LAYER.clone(),
    ));

    commands
        .spawn((
            WorldAssetRoot(asset_server.load(
                GltfAssetLabel::Scene(0).from_asset("models/flight_helmet/FlightHelmet.gltf"),
            )),
            MAIN_SCENE_RENDER_LAYER.clone(),
        ))
        .observe(apply_scene_render_layers);
}

fn apply_scene_render_layers(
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

    commands.trigger(SceneLoaded{});
}
