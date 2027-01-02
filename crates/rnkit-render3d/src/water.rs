//! A lightweight opaque stylized water material for a pool or river mesh.
//! Position and normal are world-space. UV0 borders are the foam line.
//! Uses the host clock and camera uniforms without rebuilding a material on
//! every frame. It needs no color or depth copy, or reflection camera.
use bevy::{
    asset::embedded_asset, prelude::*, reflect::TypePath, render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Water {
    #[uniform(0)]
    pub deep: LinearRgba,
    #[uniform(0)]
    pub shallow: LinearRgba,
    #[uniform(0)]
    pub sky: LinearRgba,
    /// Frequency per metre, animation speed, wave slope and foam width in UV space.
    #[uniform(0)]
    pub surface: Vec4,
}
impl Default for Water {
    fn default() -> Self {
        Self {
            deep: LinearRgba::rgb(0.009, 0.117, 0.18),
            shallow: LinearRgba::rgb(0.047, 0.55, 0.5),
            sky: LinearRgba::rgb(0.45, 0.91, 1.25),
            surface: Vec4::new(1.13, 1.0, 0.26, 0.051),
        }
    }
}
impl Material for Water {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_render3d/water.wesl".into()
    }
}
pub struct WaterPlugin;
impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "water.wesl");
        app.add_plugins(MaterialPlugin::<Water>::default());
    }
}
