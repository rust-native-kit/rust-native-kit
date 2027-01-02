//! Provides [`Shader`] assets for Bevy.

extern crate alloc;

mod shader;
mod shader_cache;
pub use shader::*;
pub use shader_cache::*;

/// The shader prelude.
///
/// This includes the most common types in this crate, re-exported for your convenience.
pub mod prelude {
    #[doc(hidden)]
    pub use crate::Shader;
}

#[doc(hidden)]
pub mod _macro {
    pub use bevy_asset;
    use bevy_asset::Handle;
    use bevy_ecs::prelude::{Resource, World};

    // RNKit hosts more than one App in a process. Keep imports alive for
    // exactly as long as the App that registered them, including on shutdown.
    #[derive(Default, Resource)]
    struct Libraries(Vec<Handle<crate::Shader>>);

    pub fn retain_library(world: &mut World, handle: Handle<crate::Shader>) {
        world.get_resource_or_init::<Libraries>().0.push(handle);
    }
}

/// Inline a shader as an `embedded_asset` and retain it for the app's lifetime.
///
/// This works around a limitation of the shader loader not properly loading
/// dependencies of shaders.
#[macro_export]
macro_rules! load_shader_library {
    ($asset_server_provider: expr, $path: literal $(, $settings: expr)?) => {
        $crate::_macro::bevy_asset::embedded_asset!($asset_server_provider, $path);
        let handle: $crate::_macro::bevy_asset::prelude::Handle<$crate::prelude::Shader> =
            $crate::_macro::bevy_asset::load_embedded_asset!(
                $asset_server_provider,
                $path
                $(,$settings)?
            );
        $crate::_macro::retain_library($asset_server_provider.world_mut(), handle);
    }
}
