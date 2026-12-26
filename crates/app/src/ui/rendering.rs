use crate::controllers;
use crate::preview;
use crate::render_target;
use crate::ui::scene_display;
use crate::ui::scene_display::ViewMode;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy_egui::EguiGlobalSettings;
use bevy_egui::PrimaryEguiContext;
use bevy_egui::egui::TextureId;
use bevy_egui::{
    EguiContexts, EguiPlugin, EguiPrimaryContextPass,
    egui::{self, CollapsingHeader, Frame, ScrollArea, scroll_area::ScrollBarVisibility},
};
use egui_extras::{Column, TableBuilder};

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .insert_resource(EguiGlobalSettings {
                auto_create_primary_context: false,
                ..default()
            })
            .init_resource::<scene_display::Settings>()
            .add_systems(Startup, setup)
            .add_systems(EguiPrimaryContextPass, update);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, PrimaryEguiContext));
}

#[derive(SystemParam)]
struct Raytracing<'w> {
    settings: ResMut<'w, controllers::raytracing::Settings>,
    status: Res<'w, controllers::raytracing::Status>,
}

#[derive(SystemParam)]
struct CameraRecording<'w> {
    settings: ResMut<'w, controllers::camera_recording::Settings>,
    status: Res<'w, controllers::camera_recording::Status>,
}

#[derive(SystemParam)]
struct Controllers<'w> {
    raytracing: Raytracing<'w>,
    camera_recording: CameraRecording<'w>,
}

#[derive(SystemParam)]
struct DisplayTargets<'w> {
    preview_target: Res<'w, render_target::Image<preview::RenderTargetMarker>>,
    raytraced_target: Res<'w, render_target::Image<controllers::raytracing::RenderTargetMarker>>,
}

impl<'w> DisplayTargets<'w> {
    pub fn handle(&self, view_mode: ViewMode) -> Handle<Image> {
        match view_mode {
            ViewMode::LivePreview => self.preview_target.handle.clone(),
            ViewMode::RayTracedOutput => self.raytraced_target.handle.clone(),
        }
    }
}

fn update(
    mut contexts: EguiContexts,
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut display_settings: ResMut<scene_display::Settings>,
    display_targets: DisplayTargets<'_>,
    mut images: ResMut<Assets<Image>>,
    mut controllers: Controllers<'_>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut ui = egui::Ui::new(
        ctx.clone(),
        egui::Id::new("root"),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.content_rect()),
    );

    let target_id = display_targets.handle(display_settings.view_mode).id();

    let mut target_image = images
        .get_mut(target_id)
        .ok_or("Selected render target image is missing")
        .panic()?;

    side_panel(
        &mut ui,
        &time,
        &mut display_settings,
        target_image.size(),
        &mut controllers,
    );

    let texture_id = contexts
        .image_id(target_id)
        .ok_or("Selected render target has no registered egui texture")
        .panic()?;

    central_panel(
        &mut ui,
        &mut commands,
        &mut display_settings,
        &mut target_image,
        texture_id,
        &mut controllers,
    );
    Ok(())
}

fn side_panel(
    ui: &mut egui::Ui,
    time: &Time<Real>,
    display_settings: &mut scene_display::Settings,
    display_size: UVec2,
    controllers: &mut Controllers<'_>,
) {
    egui::Panel::right("side_panel")
        .resizable(true)
        .default_size(300.0)
        .size_range(200.0..=500.0)
        .show(ui, |ui| {
            ui.spacing_mut().interact_size.x = 70.0;
            ui.spacing_mut().text_edit_width = 70.0;
            ScrollArea::vertical()
                .auto_shrink(false)
                .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    display_frame(ui, time, display_settings, display_size);
                    camera_recording_frame(ui, &mut controllers.camera_recording);
                    raytracing_frame(
                        ui,
                        display_settings,
                        display_size,
                        &mut controllers.raytracing,
                    );
                    ui.take_available_width();
                });
        });
}

fn display_frame(
    ui: &mut egui::Ui,
    time: &Time<Real>,
    display_settings: &mut scene_display::Settings,
    display_size: UVec2,
) {
    CollapsingHeader::new("Display")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("display.info.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        // the display size is one frame behind
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Width:");
                            });
                            row.col(|ui| {
                                ui.label(format!("{} px", display_size.x));
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Height:");
                            });
                            row.col(|ui| {
                                ui.label(format!("{} px", display_size.y));
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Aspect ratio:");
                            });
                            row.col(|ui| {
                                let aspect = display_size.x as f32 / display_size.y as f32;
                                ui.label(format!("{aspect:.2}"));
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("FPS:");
                            });
                            row.col(|ui| {
                                ui.label(format!("{:.2}", 1.0 / time.delta_secs()));
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Frame time:");
                            });
                            row.col(|ui| {
                                ui.label(format!("{:.2} ms", time.delta_secs() * 1000.0));
                            });
                        });
                    });
            });
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("display.settings.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.checkbox(
                                    &mut display_settings.lock_display_ratio,
                                    "Lock to 16:9",
                                );
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                egui::ComboBox::from_label("View Mode")
                                    .selected_text(display_settings.view_mode.label())
                                    .width(140.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut display_settings.view_mode,
                                            scene_display::ViewMode::LivePreview,
                                            "Live Preview",
                                        );
                                        ui.selectable_value(
                                            &mut display_settings.view_mode,
                                            scene_display::ViewMode::RayTracedOutput,
                                            "Ray Traced Output",
                                        );
                                    });
                            });
                        });
                    });
            });
        });
}

fn drag_value_aligned_left<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut T,
) -> egui::Response {
    ui.with_layout(
        egui::Layout::left_to_right(egui::Align::Center).with_main_align(egui::Align::Min),
        |ui| ui.add(egui::DragValue::new(value)),
    )
    .inner
}

fn camera_recording_frame(ui: &mut egui::Ui, camera_recording: &mut CameraRecording<'_>) {
    CollapsingHeader::new("Camera Recording")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("camera_recording.status.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Phase:");
                            });
                            row.col(|ui| {
                                ui.label(camera_recording.status.phase.label());
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Recorded frames:");
                            });
                            row.col(|ui| {
                                ui.label(camera_recording.status.recorded_frames.to_string());
                            });
                        });
                    });
            });

            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("camera_recording.settings.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Target FPS:");
                            });
                            row.col(|ui| {
                                drag_value_aligned_left(
                                    ui,
                                    &mut camera_recording.settings.target_fps,
                                );
                            });
                        });
                    });
            });
        });
}

fn raytracing_frame(
    ui: &mut egui::Ui,
    display_settings: &mut scene_display::Settings,
    display_size: UVec2,
    raytracing: &mut Raytracing<'_>,
) {
    CollapsingHeader::new("Ray Tracing")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("raytracing.status.frames.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Phase:");
                            });
                            row.col(|ui| {
                                ui.label(raytracing.status.phase.label());
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Frames:");
                            });
                            row.col(|ui| {
                                ui.label(format!(
                                    "{} / {}",
                                    raytracing.status.completed_frames,
                                    raytracing.status.total_frames
                                ));
                            });
                        });
                    });

                let progress = if raytracing.status.total_frames > 0 {
                    raytracing.status.completed_frames as f32
                        / raytracing.status.total_frames as f32
                } else {
                    0.0
                };

                ui.add(
                    egui::ProgressBar::new(progress)
                        .show_percentage()
                        .animate(raytracing.status.total_frames > 0),
                );
                TableBuilder::new(ui)
                    .id_salt("raytracing.status.samples.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Frame samples:");
                            });
                            row.col(|ui| {
                                ui.label(format!(
                                    "{} / {}",
                                    raytracing.status.completed_samples_in_frame,
                                    raytracing.status.samples_per_frame
                                ));
                            });
                        });
                    });

                let progress = if raytracing.status.samples_per_frame > 0 {
                    raytracing.status.completed_samples_in_frame as f32
                        / raytracing.status.samples_per_frame as f32
                } else {
                    0.0
                };

                ui.add(
                    egui::ProgressBar::new(progress)
                        .show_percentage()
                        .animate(raytracing.status.samples_per_frame > 0),
                );
            });

            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("raytracing.settings.table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Batch name:");
                            });
                            row.col(|ui| {
                                ui.add(egui::TextEdit::singleline(
                                    &mut raytracing.settings.render_batch_name,
                                ));
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Width:");
                            });

                            if display_settings.sync_grid_with_display {
                                row.col(|ui| {
                                    ui.label(format!("{} px", display_size.x));
                                });
                            } else {
                                row.col(|ui| {
                                    drag_value_aligned_left(
                                        ui,
                                        &mut raytracing.settings.grid_size.x,
                                    );
                                });
                            }
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Height:");
                            });

                            if display_settings.sync_grid_with_display {
                                row.col(|ui| {
                                    ui.label(format!("{} px", display_size.y));
                                });
                            } else {
                                row.col(|ui| {
                                    drag_value_aligned_left(
                                        ui,
                                        &mut raytracing.settings.grid_size.y,
                                    );
                                });
                            }
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("SPP:");
                            });

                            row.col(|ui| {
                                drag_value_aligned_left(ui, &mut raytracing.settings.spp);
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Path depth limit:");
                            });
                            row.col(|ui| {
                                drag_value_aligned_left(
                                    ui,
                                    &mut raytracing.settings.path_depth_limit,
                                );
                            });
                        });
                    });
                ui.checkbox(
                    &mut raytracing.settings.use_next_event_estimation,
                    "Next event estimation",
                );
                ui.checkbox(
                    &mut display_settings.sync_grid_with_display,
                    "Sync grid size with display",
                );
            });
        });
}

fn central_panel(
    ui: &mut egui::Ui,
    commands: &mut Commands,
    display_settings: &mut scene_display::Settings,
    target_image: &mut Image,
    texture_id: TextureId,
    controllers: &mut Controllers<'_>,
) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            control_frame(
                ui,
                commands,
                display_settings.sync_grid_with_display,
                target_image.size(),
                controllers,
            );
            scene_frame(
                ui,
                display_settings.lock_display_ratio,
                target_image,
                texture_id,
            );
        });
}

fn control_frame(
    ui: &mut egui::Ui,
    commands: &mut Commands,
    sync_grid_with_display: bool,
    display_size: UVec2,
    controllers: &mut Controllers<'_>,
) {
    let is_recording =
        controllers.camera_recording.status.phase == controllers::camera_recording::Phase::Active;
    let is_rendering = controllers.raytracing.status.phase
        == controllers::raytracing::Phase::Active
        || controllers.raytracing.status.phase == controllers::raytracing::Phase::Stopping;
    let camera_recording_label = if is_recording {
        "Stop Recording"
    } else {
        "Start Recording"
    };
    let rendering_label = if is_rendering {
        "Stop Rendering"
    } else {
        "Start Rendering"
    };

    egui::Panel::bottom("controls")
        .frame(egui::Frame::new().inner_margin(5))
        .resizable(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.columns(2, |columns| {
                if columns[0]
                    .add_sized(
                        [columns[0].available_width(), 50.0],
                        egui::Button::new(camera_recording_label),
                    )
                    .clicked()
                {
                    if is_recording {
                        commands.trigger(controllers::camera_recording::Stop {});
                    } else {
                        commands.trigger(controllers::camera_recording::Start {
                            settings: controllers.camera_recording.settings.clone(),
                        });
                    }
                }

                if columns[1]
                    .add_sized(
                        [columns[1].available_width(), 50.0],
                        egui::Button::new(rendering_label),
                    )
                    .clicked()
                {
                    if is_rendering {
                        commands.trigger(controllers::raytracing::Stop {});
                    } else {
                        let mut settings = controllers.raytracing.settings.clone();

                        if sync_grid_with_display {
                            settings.grid_size = display_size;
                        }

                        commands.trigger(controllers::raytracing::Start { settings });
                    }
                }
            });
        });
}

fn scene_frame(
    ui: &mut egui::Ui,
    lock_display_ratio: bool,
    target_image: &mut Image,
    texture_id: TextureId,
) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let available = ui.available_rect_before_wrap();
            let mut size = available.size();

            if lock_display_ratio {
                let desired_height = size.x / scene_display::Settings::DEFAULT_ASPECT_RATIO;
                if desired_height > size.y {
                    size.x = size.y * scene_display::Settings::DEFAULT_ASPECT_RATIO;
                } else {
                    size.y = desired_height;
                }
            }

            let pixels_per_point = ui.ctx().pixels_per_point();
            let size_in_pixels = size * pixels_per_point;

            let new_size = Extent3d {
                width: size_in_pixels.x.round().max(1.0) as u32,
                height: size_in_pixels.y.round().max(1.0) as u32,
                depth_or_array_layers: 1,
            };

            if target_image.texture_descriptor.size != new_size {
                target_image.resize(new_size);
            }
            let rect = egui::Rect::from_center_size(available.center(), size);
            let texture = egui::load::SizedTexture::new(texture_id, size);
            ui.put(rect, egui::Image::new(texture));
        });
}
