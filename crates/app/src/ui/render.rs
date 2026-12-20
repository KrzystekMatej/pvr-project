use crate::capture::camera_recorder;
use crate::preview;
use crate::raytracer;
use crate::ui::scene_display;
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
            .add_systems(EguiPrimaryContextPass, render_ui);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, PrimaryEguiContext));
}

fn render_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mut display_settings: ResMut<scene_display::Settings>,
    preview_target: Res<preview::RenderTarget>,
    mut images: ResMut<Assets<Image>>,
    time: Res<Time<Real>>,
    mut recorder_settings: ResMut<camera_recorder::Settings>,
    recorder_state: Res<camera_recorder::State>,
    mut raytracer_settings: ResMut<raytracer::Settings>,
    raytracer_state: Res<raytracer::State>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut ui = egui::Ui::new(
        ctx.clone(),
        egui::Id::new("root"),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.content_rect()),
    );

    side_panel(
        &mut ui,
        &mut display_settings,
        images
            .get(preview_target.id())
            .map(|image| image.size())
            .unwrap(),
        &time,
        &mut recorder_settings,
        &recorder_state,
        &mut raytracer_settings,
        &raytracer_state,
    );
    central_panel(
        &mut ui,
        &mut commands,
        contexts.image_id(preview_target.id()).unwrap(),
        preview_target.id(),
        &mut images,
        &recorder_settings,
        &recorder_state,
        &raytracer_settings,
        &raytracer_state,
        &mut display_settings,
    );
    Ok(())
}

fn side_panel(
    ui: &mut egui::Ui,
    display_settings: &mut scene_display::Settings,
    display_size: UVec2,
    time: &Time<Real>,
    recorder_settings: &mut camera_recorder::Settings,
    recorder_state: &camera_recorder::State,
    raytracer_settings: &mut raytracer::Settings,
    raytracer_state: &raytracer::State,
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
                    display_frame(ui, display_settings, display_size, time);
                    camera_recorder_frame(ui, recorder_settings, recorder_state);
                    raytracer_frame(ui, raytracer_settings, raytracer_state);
                    ui.take_available_width();
                });
        });
}

fn display_frame(
    ui: &mut egui::Ui,
    display_settings: &mut scene_display::Settings,
    display_size: UVec2,
    time: &Time<Real>,
) {
    CollapsingHeader::new("Display")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("display_info_table")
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
                                ui.label("Aspect:");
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
                    .id_salt("display_settings_table")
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

fn camera_recorder_frame(
    ui: &mut egui::Ui,
    settings: &mut camera_recorder::Settings,
    state: &camera_recorder::State,
) {
    CollapsingHeader::new("Camera Recording")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("recorder_info_table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("State:");
                            });
                            row.col(|ui| {
                                ui.label(state.phase.label());
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Recorded frames:");
                            });
                            row.col(|ui| {
                                ui.label(state.done_frames.to_string());
                            });
                        });
                    });
            });

            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("recorder_settings_table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Target FPS");
                            });
                            let mut target_fps = settings.target_fps as f32;
                            row.col(|ui| {
                                ui.add(egui::DragValue::new(&mut target_fps).speed(1.0));
                            });
                            settings.target_fps = target_fps as u32;
                        });
                    });
            });
        });
}

fn raytracer_frame(
    ui: &mut egui::Ui,
    settings: &mut raytracer::Settings,
    state: &raytracer::State,
) {
    CollapsingHeader::new("Ray tracing")
        .default_open(true)
        .show_background(true)
        .show(ui, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("raytracer_info_table_0")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("State:");
                            });
                            row.col(|ui| {
                                ui.label(state.phase.label());
                            });
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Frames:");
                            });
                            row.col(|ui| {
                                ui.label(format!("{} / {}", state.done_frames, state.total_frames));
                            });
                        });
                    });

                let progress = if state.total_frames > 0 {
                    state.done_frames as f32 / state.total_frames as f32
                } else {
                    0.0
                };

                ui.add(
                    egui::ProgressBar::new(progress)
                        .show_percentage()
                        .animate(state.total_frames > 0),
                );
                TableBuilder::new(ui)
                    .id_salt("raytracer_info_table_1")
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
                                    state.done_samples, state.total_samples
                                ));
                            });
                        });
                    });

                let progress = if state.total_samples > 0 {
                    state.done_samples as f32 / state.total_samples as f32
                } else {
                    0.0
                };

                ui.add(
                    egui::ProgressBar::new(progress)
                        .show_percentage()
                        .animate(state.total_samples > 0),
                );
            });

            Frame::group(ui.style()).show(ui, |ui| {
                TableBuilder::new(ui)
                    .id_salt("raytracer_settings_table")
                    .vscroll(false)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::auto().at_least(140.0))
                    .column(Column::remainder())
                    .body(|mut body| {
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("SPP:");
                            });

                            let mut spp = settings.spp as f32;
                            row.col(|ui| {
                                ui.add(egui::DragValue::new(&mut spp).speed(1.0));
                            });
                            settings.spp = spp as u32;
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Path depth:");
                            });
                            let mut path_depth = settings.path_depth_limit as f32;
                            row.col(|ui| {
                                ui.add(egui::DragValue::new(&mut path_depth).speed(1.0));
                            });
                            settings.path_depth_limit = path_depth as u32;
                        });
                        body.row(24.0, |mut row| {
                            row.col(|ui| {
                                ui.label("Render name:");
                            });
                            row.col(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut settings.render_batch_name));
                            });
                        });
                    });
                ui.checkbox(
                    &mut settings.use_next_event_estimation,
                    "Next event estimation",
                );
            });
        });
}

fn central_panel(
    ui: &mut egui::Ui,
    commands: &mut Commands,
    texture_id: TextureId,
    image_id: AssetId<Image>,
    images: &mut Assets<Image>,
    recorder_settings: &camera_recorder::Settings,
    recorder_state: &camera_recorder::State,
    raytracer_settings: &raytracer::Settings,
    raytracer_state: &raytracer::State,
    display_settings: &mut scene_display::Settings,
) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            control_frame(
                ui,
                commands,
                recorder_settings,
                recorder_state,
                raytracer_settings,
                raytracer_state,
            );
            scene_frame(ui, texture_id, image_id, images, display_settings);
        });
}

fn control_frame(
    ui: &mut egui::Ui,
    commands: &mut Commands,
    recorder_settings: &camera_recorder::Settings,
    recorder_state: &camera_recorder::State,
    raytracer_settings: &raytracer::Settings,
    raytracer_state: &raytracer::State,
) {
    let recorder_running = recorder_state.phase == camera_recorder::Phase::Active;
    let raytracer_running = raytracer_state.phase == raytracer::Phase::Active
        || raytracer_state.phase == raytracer::Phase::Stopping;
    let recorder_button_label = if recorder_running {
        "Stop Recording"
    } else {
        "Start Recording"
    };
    let raytracer_button_label = if raytracer_running {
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
                        egui::Button::new(recorder_button_label),
                    )
                    .clicked()
                {
                    if recorder_running {
                        commands.trigger(camera_recorder::Stop {});
                    } else {
                        commands.trigger(camera_recorder::Start {
                            settings: recorder_settings.clone(),
                        });
                    }
                }
                if columns[1]
                    .add_sized(
                        [columns[1].available_width(), 50.0],
                        egui::Button::new(raytracer_button_label),
                    )
                    .clicked()
                {
                    if raytracer_running {
                        commands.trigger(raytracer::Stop {});
                    } else {
                        commands.trigger(raytracer::Start {
                            settings: raytracer_settings.clone(),
                        });
                    }
                }
            });
        });
}

fn scene_frame(
    ui: &mut egui::Ui,
    texture_id: TextureId,
    image_id: AssetId<Image>,
    images: &mut Assets<Image>,
    display_settings: &mut scene_display::Settings,
) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let available = ui.available_rect_before_wrap();
            let mut size = available.size();

            if display_settings.lock_display_ratio {
                let desired_height =
                    size.x / scene_display::Settings::DEFAULT_WIDTH_TO_HEIGHT_RATIO;
                if desired_height > size.y {
                    size.x = size.y * scene_display::Settings::DEFAULT_WIDTH_TO_HEIGHT_RATIO;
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

            if let Some(mut image) = images.get_mut(image_id)
                && image.texture_descriptor.size != new_size
            {
                image.resize(new_size);
            }
            let rect = egui::Rect::from_center_size(available.center(), size);
            let texture = egui::load::SizedTexture::new(texture_id, size);
            ui.put(rect, egui::Image::new(texture));
        });
}
