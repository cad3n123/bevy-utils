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
            // Context
            vis: [$vis]
            name: [$name]
            // Accumulators
            enum_out: []
            struct_out: []
            cleanup_out: []
            // Attribute Buffers
            shared_attrs: []     // Goes to Enum AND Struct (e.g. docs, cfg)
            enum_only_attrs: []  // Goes to Enum ONLY (e.g. #[default])
            struct_only_attrs: [] // Goes to Struct ONLY (e.g. #[derive(...)])
            // Input Stream
            input: [$($input)*]
        );
    };

    // ========================================================================
    // 2. ATTRIBUTE MUNCHING
    // ========================================================================

    // Case: Catch #[derive(...)] -> Save to struct_only_attrs
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ #[derive($($traits:tt)*)] $($rest:tt)* ]
    ) => {
        $crate::setup_states!(@parsing
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)*]
            enum_only_attrs:[$($ea)*]
            struct_only_attrs:[$($soa)* #[derive($($traits)*)]]
            input: [$($rest)*]
        );
    };

    // Case: Catch #[default] -> Save to enum_only_attrs
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ #[default] $($rest:tt)* ]
    ) => {
        $crate::setup_states!(@parsing
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)*]
            enum_only_attrs:[$($ea)* #[default]]
            struct_only_attrs:[$($soa)*]
            input: [$($rest)*]
        );
    };

    // Case: Catch other attributes -> Save to shared_attrs
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ #[$meta:meta] $($rest:tt)* ]
    ) => {
        $crate::setup_states!(@parsing
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)* #[$meta]]
            enum_only_attrs:[$($ea)*]
            struct_only_attrs:[$($soa)*]
            input: [$($rest)*]
        );
    };

    // ========================================================================
    // 3. VARIANT PARSING
    // ========================================================================

    // Case: Struct Variant { ... }
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ $variant:ident { $($fields:tt)* } $(, $($rest:tt)*)? ]
    ) => {
        $crate::setup_states!(@add_state
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)*] enum_only_attrs:[$($ea)*] struct_only_attrs:[$($soa)*]
            variant: [$variant]
            struct_def: [ { $($fields)* } ]
            next: [ $($($rest)*)? ]
        );
    };

    // Case: Tuple Variant ( ... )
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ $variant:ident ( $($fields:tt)* ) $(, $($rest:tt)*)? ]
    ) => {
        $crate::setup_states!(@add_state
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)*] enum_only_attrs:[$($ea)*] struct_only_attrs:[$($soa)*]
            variant: [$variant]
            struct_def: [ ( $($fields)* ); ]
            next: [ $($($rest)*)? ]
        );
    };

    // Case: Unit Variant
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     input: [ $variant:ident $(, $($rest:tt)*)? ]
    ) => {
        $crate::setup_states!(@add_state
            vis:[$($v)*] name:[$($n)*]
            enum_out:[$($eo)*] struct_out:[$($so)*] cleanup_out:[$($co)*]
            shared_attrs:[$($sa)*] enum_only_attrs:[$($ea)*] struct_only_attrs:[$($soa)*]
            variant: [$variant]
            struct_def: [ ; ]
            next: [ $($($rest)*)? ]
        );
    };

    // ========================================================================
    // 4. LOGIC CONSOLIDATION
    // ========================================================================

    (@add_state
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[$($sa:tt)*] enum_only_attrs:[$($ea:tt)*] struct_only_attrs:[$($soa:tt)*]
     variant: [$variant:ident]
     struct_def: [$($s_def:tt)*]
     next: [$($rest:tt)*]
    ) => {
        $crate::pastey::paste! {
            $crate::setup_states!(@parsing
                vis:[$($v)*] name:[$($n)*]
                // 1. Enum gets SHARED + ENUM_ONLY attributes (e.g. docs + #[default])
                enum_out: [ $($eo)* $($sa)* $($ea)* $variant, ]

                // 2. Struct gets SHARED + STRUCT_ONLY attributes
                // We purposefully exclude $($ea)* (#[default]) here to fix the error
                struct_out: [ $($so)* #[derive(bevy::ecs::component::Component, Clone)]
                    $($sa)* $($soa)* pub struct [<$variant Entity>] $($s_def)* ]

                // 3. Cleanup system
                cleanup_out: [ $($co)* .add_systems(
                        bevy::prelude::OnExit(Self::$variant),
                        $crate::systems::cleanup_system::<bevy::prelude::With<[<$variant Entity>]>>
                    )
                ]

                // Reset attribute buffers
                shared_attrs: []
                enum_only_attrs: []
                struct_only_attrs: []
                input: [$($rest)*]
            );
        }
    };

    // ========================================================================
    // 5. OUTPUT GENERATION
    // ========================================================================
    (@parsing
     vis:[$($v:tt)*] name:[$($n:tt)*]
     enum_out:[$($eo:tt)*] struct_out:[$($so:tt)*] cleanup_out:[$($co:tt)*]
     shared_attrs:[] enum_only_attrs:[] struct_only_attrs:[]
     input: []
    ) => {
        // We must derive Default here for #[default] to work on the variants
        #[derive(Debug, Clone, Eq, PartialEq, Hash, Default, bevy::state::state::States)]
        $($v)* enum $($n)* {
            $($eo)*
        }

        $($so)*

        impl $($n)* {
            pub fn hook_cleanup(app: &mut bevy::app::App) {
                app $($co)* ;
            }
        }

        $crate::pastey::paste! {
            pub struct [< $($n)* CleanupPlugin >];
            impl bevy::app::Plugin for [< $($n)* CleanupPlugin >] {
                fn build(&self, app: &mut bevy::app::App) {
                    $($n)* ::hook_cleanup(app);
                }
            }
        }
    };
}
