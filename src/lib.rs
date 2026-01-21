pub mod debug;
pub mod macros;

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
