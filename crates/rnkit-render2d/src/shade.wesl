import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var light: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var light_sampler: sampler;

// The blend stage doubles this and multiplies it with the picture below.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var half_light = textureSample(light, light_sampler, in.uv).rgb;
@if(SRGB_OUTPUT)
    half_light = 0.5 * linear_to_srgb(2.0 * half_light);
    return vec4(half_light, 1.0);
}
