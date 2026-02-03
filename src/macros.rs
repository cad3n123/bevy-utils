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
    ($app:ident, $plugin:path) => {{
        use bevy::app::App;

        let app: &mut App = $app;

        if !app.is_plugin_added::<$plugin>() {
            app.add_plugins($plugin);
        }
    }};

    ($app:ident, $plugin:path, $($plugins:path),+ $(,)?) => {
        add_plugins_checked!($app, $plugin);
        add_plugins_checked!($app, $($plugins),+);
    };
}

/// Returns early from a function if the value is None or an Error. Otherwise, returns the unwrapped value.
#[macro_export]
macro_rules! unwrap_or_return {
    ($e:expr) => {
        match $crate::traits::Guardable::into_option($e) {
            Some(x) => x,
            None => return,
        }
    };

    ($e:expr, $val:expr) => {
        match $crate::traits::Guardable::into_option($e) {
            Some(x) => x,
            None => return $val,
        }
    };
}
/// Continues early in a loop if the value is None or an Error. Otherwise, returns the unwrapped value.
#[macro_export]
macro_rules! unwrap_or_continue {
    ($e:expr) => {
        match $crate::traits::Guardable::into_option($e) {
            Some(x) => x,
            None => continue,
        }
    };
}

#[macro_export]
macro_rules! setup_states {
    // ========================================================================
    // 1. ENTRY POINT
    // ========================================================================
    ($vis:vis $name:ident { $($input:tt)* }) => {
        $crate::setup_states!(@parsing
            vis: [$vis]
            name: [$name]
            // Accumulators
            enum_out: []
            struct_out: []
            cleanup_out: []
            curr_e_attrs: []
            curr_s_attrs: []
            // Input
            input: [$($input)*]
        );
    };

    // ========================================================================
    // 2. ATTRIBUTE MUNCHING
    // ========================================================================

    // Case A: #[default] -> Enum Only (Skip Struct)
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ #[default] $($rest:tt)* ]
    ) => {
        $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*] enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            curr_e_attrs:[$($ea)* #[default]]
            curr_s_attrs:[$($sa)*]
            input: [$($rest)*]
        );
    };

    // Case B: Other Attributes -> Both Enum and Struct
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ #[$meta:meta] $($rest:tt)* ]
    ) => {
        $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*] enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            curr_e_attrs:[$($ea)* #[$meta]]
            curr_s_attrs:[$($sa)* #[$meta]]
            input: [$($rest)*]
        );
    };

    // ========================================================================
    // 3. VARIANT PARSING
    // ========================================================================

    // --- STRUCT VARIANT { ... } ---

    // 1a. With Comma
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident { $($fields:tt)* } , $($rest:tt)* ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>] { $($fields)* }
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: [$($rest)*]
            );
        }
    };

    // 1b. No Comma (End)
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident { $($fields:tt)* } ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>] { $($fields)* }
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: []
            );
        }
    };

    // --- TUPLE VARIANT ( ... ) ---

    // 2a. With Comma
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident ( $($fields:tt)* ) , $($rest:tt)* ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>] ( $($fields)* );
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: [$($rest)*]
            );
        }
    };

    // 2b. No Comma (End)
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident ( $($fields:tt)* ) ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>] ( $($fields)* );
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: []
            );
        }
    };

    // --- UNIT VARIANT ---

    // 3a. With Comma
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident , $($rest:tt)* ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>];
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: [$($rest)*]
            );
        }
    };

    // 3b. No Comma (End)
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: [ $variant:ident ]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing vis:[$($v)*] name:[$($n)*]
                enum_out: [ $($eo)* $($ea)* $variant, ]
                struct_out: [ $($so)* $($sa)* #[derive(bevy::ecs::component::Component, Clone)]
                    pub struct [<$variant Entity>];
                ]
                cleanup_out: [ $($co)* .add_systems(bevy::prelude::OnExit(Self::$variant), $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>) ]
                curr_e_attrs: [] curr_s_attrs: []
                input: []
            );
        }
    };

    // ========================================================================
    // 4. OUTPUT GENERATION
    // ========================================================================
    (@parsing vis:[$($v:tt)*] name:[$($n:tt)*] enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     curr_e_attrs:[$($ea:tt)*] curr_s_attrs:[$($sa:tt)*]
     input: []
    ) => {
        #[derive(Debug, Clone, Eq, PartialEq, Hash, Default, bevy::state::state::States)]
        $($v)* enum $($n)* { // <--- Fixed: Used $($n)* instead of $name
            $($eo)*
        }

        $($so)*

        impl $($n)* { // <--- Fixed: Used $($n)* instead of $name
            pub fn hook_cleanup(app: &mut bevy::app::App) {
                app $($co)* ;
            }
        }

        $crate::pastey::paste! {
            pub struct [< $($n)* CleanupPlugin >]; // <--- Fixed: Used $($n)*
            impl bevy::app::Plugin for [< $($n)* CleanupPlugin >] {
                fn build(&self, app: &mut bevy::app::App) {
                    $($n)* ::hook_cleanup(app);
                }
            }
        }
    };
}
