/// Safely adds plugins to a Bevy app, ensuring they have not already been added previously.
///
/// # Syntax
/// This macro expects a mutable reference to a Bevy `App` followed by the Plugins to add, separated by commas
///
/// # Example
/// ```rust
/// use bevy_utils::add_plugins_checked;
///
/// fn build(&self, app: &mut App) {
///        add_plugin_checked!(app, InputPlugin, TimePlugin);
///  }
/// ```
#[macro_export]
macro_rules! add_plugins_checked {
    ($app:ident, $plugin:ident) => {{
        use bevy::app::App;

        let app: &mut App = $app;

        if !app.is_plugin_added::<$plugin>() {
            app.add_plugins($plugin);
        }
    }};

    ($app:ident, $plugin:ident, $($plugins:ident),+) => {
        add_plugin_checked!($app, $plugin);
        add_plugin_checked!($app, $($plugins),+);
    };
}
