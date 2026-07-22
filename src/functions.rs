use bevy::{camera::Camera, math::Vec2, transform::components::GlobalTransform, window::Window};

#[must_use]
pub fn get_window_logical_size(window: &Window) -> Vec2 {
    Vec2::new(window.width(), window.height())
}

#[must_use]
pub fn get_mouse_world_2d(window: &Window, camera: (&Camera, &GlobalTransform)) -> Option<Vec2> {
    let (camera, camera_transform) = camera;

    let cursor_pos = window.cursor_position()?;
    camera
        .viewport_to_world_2d(camera_transform, cursor_pos)
        .ok()
}
