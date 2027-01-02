import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

// UV is the place inside the light, from -1 to 1. The tangent holds the
// direction of the beam, the cosine of its edge and how sharply it fades.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d2 = dot(in.uv, in.uv);
    let fade = max(1.0 - d2, 0.0);
    let aim = dot(in.uv, in.world_tangent.xy) / max(sqrt(d2), 0.0001);
    let beam = smoothstep(0.0, 1.0, (aim - in.world_tangent.z) * in.world_tangent.w);
    // Stored at half strength. See shade.wesl.
    return vec4(in.color.rgb * (0.5 * fade * fade * beam), 0.0);
}
