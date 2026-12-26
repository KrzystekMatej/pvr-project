use bevy::ecs::resource::Resource;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ViewMode {
    LivePreview,
    RayTracedOutput,
}

impl ViewMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::LivePreview => "Live Preview",
            Self::RayTracedOutput => "Ray Traced Output",
        }
    }
}

#[derive(Resource)]
pub struct Settings {
    pub lock_display_ratio: bool,
    pub sync_grid_with_display: bool,
    pub view_mode: ViewMode,
}

impl Settings {
    pub const DEFAULT_ASPECT_RATIO: f32 = 16.0 / 9.0;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lock_display_ratio: true,
            sync_grid_with_display: true,
            view_mode: ViewMode::LivePreview,
        }
    }
}
