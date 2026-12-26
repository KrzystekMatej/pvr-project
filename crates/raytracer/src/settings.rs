use glam::UVec2;

#[derive(Clone, Copy)]
pub struct PixelGrid {
    pub size: UVec2,
    pub spp_axis: u32,
}

impl PixelGrid {
    pub fn spp(&self) -> u32 {
        self.spp_axis * self.spp_axis
    }

    pub fn samples_per_frame(&self) -> u64 {
        u64::from(self.size.x) * u64::from(self.size.y) * u64::from(self.spp())
    }
}

pub struct Settings {
    grid: PixelGrid,
    path_depth_limit: u32,
    use_next_event_estimation: bool,
}

impl Settings {
    pub const MIN_WIDTH: u32 = 1;
    pub const MAX_WIDTH: u32 = 7680;

    pub const MIN_HEIGHT: u32 = 1;
    pub const MAX_HEIGHT: u32 = 4320;

    pub const MIN_SPP: u32 = 1;
    pub const MAX_SPP: u32 = 10_000_000;

    pub const MIN_PATH_DEPTH: u32 = 1;
    pub const MAX_PATH_DEPTH: u32 = 100;

    pub fn grid(&self) -> &PixelGrid {
        &self.grid
    }

    pub fn path_depth_limit(&self) -> u32 {
        self.path_depth_limit
    }

    pub fn use_next_event_estimation(&self) -> bool {
        self.use_next_event_estimation
    }
}

pub struct SettingsRequest {
    pub grid_size: UVec2,
    pub spp: u32,
    pub path_depth_limit: u32,
    pub use_next_event_estimation: bool,
}

impl SettingsRequest {
    pub fn new(
        grid_size: UVec2,
        spp: u32,
        path_depth_limit: u32,
        use_next_event_estimation: bool,
    ) -> Self {
        Self {
            grid_size,
            spp,
            path_depth_limit,
            use_next_event_estimation,
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
pub struct SettingsAdjustment {
    pub requested: u32,
    pub applied: u32,
    pub kind: SettingsAdjustmentKind,
}

#[derive(PartialEq, Eq, Debug)]
pub enum SettingsAdjustmentKind {
    WidthClamped,
    HeightClamped,
    SppClamped,
    SppRoundedToSquare,
    PathDepthClamped,
}

impl std::fmt::Display for SettingsAdjustment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let description = match self.kind {
            SettingsAdjustmentKind::WidthClamped => "Raytracer render width clamped",
            SettingsAdjustmentKind::HeightClamped => "Raytracer render height clamped",
            SettingsAdjustmentKind::SppClamped => "Samples per pixel clamped",
            SettingsAdjustmentKind::SppRoundedToSquare => {
                "Samples per pixel rounded down to fit a square grid"
            }
            SettingsAdjustmentKind::PathDepthClamped => "Path depth limit clamped",
        };

        write!(f, "{description} ({} → {})", self.requested, self.applied)
    }
}
pub struct PreparedSettings {
    pub settings: Settings,
    pub adjustments: Vec<SettingsAdjustment>,
}

impl Settings {
    pub fn prepare(request: SettingsRequest) -> PreparedSettings {
        let mut adjustments = Vec::new();

        let width = request.grid_size.x.clamp(Self::MIN_WIDTH, Self::MAX_WIDTH);
        if width != request.grid_size.x {
            adjustments.push(SettingsAdjustment {
                requested: request.grid_size.x,
                applied: width,
                kind: SettingsAdjustmentKind::WidthClamped,
            });
        }

        let height = request
            .grid_size
            .y
            .clamp(Self::MIN_HEIGHT, Self::MAX_HEIGHT);
        if height != request.grid_size.y {
            adjustments.push(SettingsAdjustment {
                requested: request.grid_size.y,
                applied: height,
                kind: SettingsAdjustmentKind::HeightClamped,
            });
        }

        let clamped_spp = request.spp.clamp(Self::MIN_SPP, Self::MAX_SPP);
        if clamped_spp != request.spp {
            adjustments.push(SettingsAdjustment {
                requested: request.spp,
                applied: clamped_spp,
                kind: SettingsAdjustmentKind::SppClamped,
            });
        }

        let spp_axis = clamped_spp.isqrt();
        let rounded_spp = spp_axis * spp_axis;
        if rounded_spp != clamped_spp {
            adjustments.push(SettingsAdjustment {
                requested: clamped_spp,
                applied: rounded_spp,
                kind: SettingsAdjustmentKind::SppRoundedToSquare,
            });
        }

        let path_depth_limit = request
            .path_depth_limit
            .clamp(Self::MIN_PATH_DEPTH, Self::MAX_PATH_DEPTH);
        if path_depth_limit != request.path_depth_limit {
            adjustments.push(SettingsAdjustment {
                requested: request.path_depth_limit,
                applied: path_depth_limit,
                kind: SettingsAdjustmentKind::PathDepthClamped,
            });
        }

        PreparedSettings {
            settings: Settings {
                grid: PixelGrid {
                    size: UVec2 {
                        x: width,
                        y: height,
                    },
                    spp_axis,
                },
                path_depth_limit,
                use_next_event_estimation: request.use_next_event_estimation,
            },
            adjustments,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_settings_with_no_needed_adjustments() {
        let grid_size = UVec2::new(1280, 720);
        for use_next_event_estimation in [false, true] {
            let prepared = Settings::prepare(SettingsRequest::new(
                grid_size,
                64,
                10,
                use_next_event_estimation,
            ));

            assert!(prepared.adjustments.is_empty());
            assert_eq!(prepared.settings.grid().size, grid_size);
            assert_eq!(prepared.settings.grid().spp(), 64);
            assert_eq!(prepared.settings.path_depth_limit(), 10);
            assert_eq!(
                prepared.settings.use_next_event_estimation(),
                use_next_event_estimation
            );
        }
    }

    #[test]
    fn request_settings_with_out_of_bounds_width() {
        for (requested, applied) in [
            (0, Settings::MIN_WIDTH),
            (Settings::MAX_WIDTH + 1, Settings::MAX_WIDTH),
        ] {
            let prepared = Settings::prepare(SettingsRequest::new(
                UVec2::new(requested, 720),
                64,
                10,
                true,
            ));

            assert_eq!(prepared.settings.grid().size, UVec2::new(applied, 720));
            assert_eq!(
                prepared.adjustments,
                [SettingsAdjustment {
                    requested,
                    applied,
                    kind: SettingsAdjustmentKind::WidthClamped,
                }]
            );
        }
    }

    #[test]
    fn request_settings_with_out_of_bounds_height() {
        for (requested, applied) in [
            (0, Settings::MIN_HEIGHT),
            (Settings::MAX_HEIGHT + 1, Settings::MAX_HEIGHT),
        ] {
            let prepared = Settings::prepare(SettingsRequest::new(
                UVec2::new(1280, requested),
                64,
                10,
                true,
            ));

            assert_eq!(prepared.settings.grid().size, UVec2::new(1280, applied));
            assert_eq!(
                prepared.adjustments,
                [SettingsAdjustment {
                    requested,
                    applied,
                    kind: SettingsAdjustmentKind::HeightClamped,
                }]
            );
        }
    }

    #[test]
    fn request_settings_with_out_of_bounds_spp() {
        let grid_size = UVec2::new(1280, 720);
        let requested = Settings::MAX_SPP + 1;
        let rounded_spp = Settings::MAX_SPP.isqrt().pow(2);
        let prepared = Settings::prepare(SettingsRequest::new(grid_size, requested, 10, true));

        assert_eq!(prepared.settings.grid().spp(), rounded_spp);
        assert_eq!(
            prepared.adjustments,
            [
                SettingsAdjustment {
                    requested,
                    applied: Settings::MAX_SPP,
                    kind: SettingsAdjustmentKind::SppClamped,
                },
                SettingsAdjustment {
                    requested: Settings::MAX_SPP,
                    applied: rounded_spp,
                    kind: SettingsAdjustmentKind::SppRoundedToSquare,
                },
            ]
        );

        let prepared = Settings::prepare(SettingsRequest::new(grid_size, 0, 10, true));

        assert_eq!(prepared.settings.grid().spp(), Settings::MIN_SPP);
        assert_eq!(
            prepared.adjustments,
            [SettingsAdjustment {
                requested: 0,
                applied: Settings::MIN_SPP,
                kind: SettingsAdjustmentKind::SppClamped,
            }]
        );
    }

    #[test]
    fn request_settings_with_non_square_spp() {
        let prepared = Settings::prepare(SettingsRequest::new(UVec2::new(1280, 720), 32, 10, true));

        assert_eq!(prepared.settings.grid().spp(), 25);
        assert_eq!(
            prepared.adjustments,
            [SettingsAdjustment {
                requested: 32,
                applied: 25,
                kind: SettingsAdjustmentKind::SppRoundedToSquare,
            }]
        );
    }

    #[test]
    fn request_settings_with_out_of_bounds_path_depth_limit() {
        for (requested, applied) in [
            (0, Settings::MIN_PATH_DEPTH),
            (Settings::MAX_PATH_DEPTH + 1, Settings::MAX_PATH_DEPTH),
        ] {
            let prepared = Settings::prepare(SettingsRequest::new(
                UVec2::new(1280, 720),
                64,
                requested,
                true,
            ));

            assert_eq!(prepared.settings.path_depth_limit(), applied);
            assert_eq!(
                prepared.adjustments,
                [SettingsAdjustment {
                    requested,
                    applied,
                    kind: SettingsAdjustmentKind::PathDepthClamped,
                }]
            );
        }
    }
}
