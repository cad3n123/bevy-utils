use std::{
    ops::Deref,
    path::{Path, PathBuf},
    sync::Arc,
};

use bevy::{
    app,
    asset::{AssetPath, AssetServer, Handle},
    ecs::{
        entity::Entity,
        event::Event,
        observer::On,
        query::With,
        system::{Commands, Res, Single},
    },
    image::Image,
    window::{CursorIcon, CustomCursor, CustomCursorImage, Window},
};

pub(super) struct Plugin;
impl app::Plugin for Plugin {
    fn build(&self, app: &mut app::App) {
        app.add_observer(SetMouseIcon::trigger);
    }
}

/**
Requires the `UtilsPlugin` to work
*/
#[derive(Event)]
pub struct SetMouseIcon(pub Option<AssetPath<'static>>);

impl Deref for SetMouseIcon {
    type Target = Option<AssetPath<'static>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SetMouseIcon {
    fn trigger(
        event: On<Self>,
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        window: Single<Entity, With<Window>>,
    ) {
        let cursor_icon = event.as_ref().map_or(CursorIcon::default(), |asset_path| {
            let cursor_handle: Handle<Image> = asset_server.load(asset_path);
            let custom_cursor = CustomCursor::Image(CustomCursorImage {
                handle: cursor_handle,
                ..Default::default()
            });
            CursorIcon::Custom(custom_cursor)
        });

        commands.entity(*window).insert(cursor_icon);
    }
}
