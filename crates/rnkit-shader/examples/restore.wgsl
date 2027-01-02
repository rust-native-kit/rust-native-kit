// Sprite reconstruction. The game supplies progress and edge width.
// Color input is linear. The background stays transparent outside the mask.
struct Reveal {
    edge: vec4<f32>,
    params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> reveal: Reveal;
@group(1) @binding(0) var sprite_map: texture_2d<f32>;
@group(1) @binding(1) var sprite_filter: sampler;

struct Varying {
    @builtin(position) point: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@vertex
fn sprite_vertex(@location(0) point: vec2<f32>, @location(1) uv: vec2<f32>) -> Varying {
    return Varying(vec4<f32>(point, 0.0, 1.0), uv);
}
@fragment
fn restore(in: Varying) -> @location(0) vec4<f32> {
    let color = textureSample(sprite_map, sprite_filter, in.uv);
    let radius = max(0.0001, reveal.params.y);
    let gap = reveal.params.x - 1.0 + in.uv.y + 0.027 * sin(in.uv.x * 33.0);
    let mask = smoothstep(-radius,radius,gap);
    let rim = 1.0 - smoothstep(0.0,3.5*radius,abs(gap));
    return vec4<f32>(mix(color.rgb,reveal.edge.rgb,rim),color.a * mask);
}
