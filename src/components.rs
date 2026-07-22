use std::marker::PhantomData;

use bevy::{
    app::{self, Update},
    camera::Camera,
    color::Color,
    ecs::{
        component::Component,
        entity::Entity,
        event::EntityEvent,
        lifecycle::{Add, Insert, Remove},
        message::MessageReader,
        observer::On,
        query::{Has, With},
        system::{Populated, Query, Single},
    },
    input::mouse::MouseMotion,
    math::IVec2,
    picking::hover::Hovered,
    reflect::Is,
    transform::components::{GlobalTransform, Transform},
    ui::{BackgroundColor, Pressed},
    window::Window,
};

use crate::{functions::get_mouse_world_2d, unwrap_or_return};

pub(super) struct Plugin;

impl app::Plugin for Plugin {
    fn build(&self, app: &mut app::App) {
        app.add_systems(Update, FollowMouse::system);

        app.add_observer(ButtonReactiveBackground::recolor::<Insert, Hovered>)
            .add_observer(ButtonReactiveBackground::recolor::<Add, Pressed>)
            .add_observer(ButtonReactiveBackground::recolor::<Remove, Pressed>);
    }
}

#[derive(Component, Clone)]
#[relationship(relationship_target = ContainerEntities<C>)]
pub struct Container<C: Send + Sync + 'static> {
    #[relationship]
    container: Entity,
    _phantom: PhantomData<C>,
}

#[derive(Component, Default, Debug)]
#[relationship_target(relationship = Container<C>, linked_spawn)]
pub struct ContainerEntities<C: Send + Sync + 'static> {
    #[relationship]
    entities: Vec<Entity>,
    _phantom: PhantomData<C>,
}

/**
Requires the `UtilsPlugin` to work
*/
#[derive(Component, Clone, Debug)]
#[require(Hovered)]
pub struct ButtonReactiveBackground {
    normal: BackgroundColor,
    hovered: BackgroundColor,
    pressed: BackgroundColor,
}
impl Default for ButtonReactiveBackground {
    fn default() -> Self {
        Self::from_linear_rgb_scaled(1., 1., 1., 1., 0.9, 0.8)
    }
}

#[derive(Component, Default, Clone)]
pub struct FollowMouse;

#[derive(Component, Default, Clone)]
#[require(FollowMouse)]
pub struct GridLocked(pub f32);

impl ButtonReactiveBackground {
    #[must_use]
    pub fn from_linear_rgba_scaled(
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
        normal_scale: f32,
        hovered_scale: f32,
        pressed_scale: f32,
    ) -> Self {
        Self {
            normal: BackgroundColor(Color::linear_rgba(
                normal_scale * red,
                normal_scale * green,
                normal_scale * blue,
                alpha,
            )),
            hovered: BackgroundColor(Color::linear_rgba(
                hovered_scale * red,
                hovered_scale * green,
                hovered_scale * blue,
                alpha,
            )),
            pressed: BackgroundColor(Color::linear_rgba(
                pressed_scale * red,
                pressed_scale * green,
                pressed_scale * blue,
                alpha,
            )),
        }
    }
    #[must_use]
    pub fn from_linear_rgb_scaled(
        red: f32,
        green: f32,
        blue: f32,
        normal_scale: f32,
        hovered_scale: f32,
        pressed_scale: f32,
    ) -> Self {
        Self::from_linear_rgba_scaled(
            red,
            green,
            blue,
            1.,
            normal_scale,
            hovered_scale,
            pressed_scale,
        )
    }

    fn recolor<E: EntityEvent, C: Component>(
        event: On<E, C>,
        mut slots: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor, &Self)>,
    ) {
        let Ok((hovered, pressed, mut background_color, background_colors)) =
            slots.get_mut(event.event_target())
        else {
            return;
        };

        // `Remove` fires *before* the component is actually gone, so it still shows
        // up in `Has<Pressed>`. Correct for that here.
        let pressed = pressed && !(E::is::<Remove>() && C::is::<Pressed>());
        *background_color = match (pressed, hovered.get()) {
            (true, _) => background_colors.pressed,
            (false, true) => background_colors.hovered,
            (false, false) => background_colors.normal,
        };
    }
}

impl FollowMouse {
    fn system(
        mut messages: MessageReader<MouseMotion>,
        window: Single<&Window>,
        camera: Single<(&Camera, &GlobalTransform)>,
        transforms_q: Populated<(&mut Transform, Option<&GridLocked>), With<Self>>,
    ) {
        if messages.read().len() == 0 {
            return;
        }

        let mouse_pos = unwrap_or_return!(get_mouse_world_2d(*window, *camera));
        for (mut transform, grid_locked) in transforms_q {
            let mouse_pos = if let Some(grid_locked) = grid_locked {
                grid_locked.0 * ((mouse_pos / grid_locked.0).floor() + 0.5)
            } else {
                mouse_pos
            };
            transform.translation = mouse_pos.extend(transform.translation.z);
        }
    }
}
