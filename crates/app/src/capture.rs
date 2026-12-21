pub(crate) mod camera_recorder;
pub(crate) use self::motion_recorder::MotionState;
mod motion_recorder;

#[cfg(test)]
pub(crate) use self::motion_recorder::MotionRecorder;

#[cfg(test)]
mod tests;
