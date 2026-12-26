use glam::{Quat, Vec3};

pub struct CameraProjection {
    fov_y: f32,
    near: f32,
    far: f32,
}

impl CameraProjection {
    pub fn new(fov_y: f32, near: f32, far: f32) -> Self {
        assert!(
            fov_y > 0.0 && fov_y < std::f32::consts::PI,
            "Vertical FOV must be between 0 and pi radians"
        );
        assert!(near.is_finite() && near >= 0.0);
        assert!(far > near);

        Self { fov_y, near, far }
    }

    pub fn fov_y(&self) -> f32 {
        self.fov_y
    }

    pub fn near(&self) -> f32 {
        self.near
    }

    pub fn far(&self) -> f32 {
        self.far
    }
}

pub struct CameraPose {
    pub translation: Vec3,
    pub rotation: Quat,
}
