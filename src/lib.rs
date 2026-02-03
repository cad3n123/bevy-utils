#[doc(hidden)]
pub use pastey;

pub mod debug;
pub mod macros;
pub mod systems;
pub mod traits;
pub mod components;

use bevy::app::Plugin;

#[cfg(feature = "debug")]
use crate::debug::DebugPlugin;

pub struct UtilsPlugin;
impl Plugin for UtilsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        #[cfg(feature = "debug")]
        app.add_plugins(DebugPlugin);
    }
}
