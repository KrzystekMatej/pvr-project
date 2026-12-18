use bevy::prelude::*;

pub struct Layer;

impl Plugin for Layer {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .init_resource::<State>()
            .add_systems(Startup, setup)
            .add_systems(Update, update_state)
            .add_observer(on_start)
            .add_observer(on_stop)
            .add_observer(on_finish);
    }
}

#[derive(Default, Clone, Resource)]
pub struct Settings {
    pub target_fps: u32,
}

#[derive(Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Active,
    Finished,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Active => "Active",
            Self::Finished => "Finished",
        }
    }
}

#[derive(Default, Resource)]
pub struct State {
    pub phase: Phase,
    pub done_frames: u32,
}

#[derive(Event)]
pub struct Start {
    pub settings: Settings,
}

#[derive(Event)]
pub struct Stop {}

#[derive(Event)]
pub struct Finish {}

fn setup(mut settings: ResMut<Settings>) {
    settings.target_fps = 24;
}

fn update_state() {}

fn on_stop(_: On<Stop>) {
    info!("Tried to stop recording");
}

fn on_start(settings: On<Start>) {
    info!("Tried to start recording");
}

fn on_finish(_: On<Finish>) {
    info!("Recording finished");
}
