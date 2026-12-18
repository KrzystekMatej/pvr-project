use bevy::ecs::resource::Resource;

#[derive(Debug, PartialEq)]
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
    pub view_mode: ViewMode,
}

impl Settings {
    pub const DEFAULT_WIDTH_TO_HEIGHT_RATIO: f32 = 16.0 / 9.0;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lock_display_ratio: true,
            view_mode: ViewMode::LivePreview,
        }
    }
}
