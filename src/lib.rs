use bevy::app::Plugin;
#[doc(hidden)]
pub use pastey;

pub mod components;
pub mod debug;
pub mod events;
pub mod functions;
pub mod macros;
pub mod systems;
pub mod traits;

#[cfg(feature = "debug")]
use crate::debug::DebugPlugin;

#[cfg(feature = "debug")]
use bevy::app::Plugin;

pub struct UtilsPlugin;

impl Plugin for UtilsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((components::Plugin, events::Plugin));

        #[cfg(feature = "debug")]
        app.add_plugins(DebugPlugin);
    }
}
