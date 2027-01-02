import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
};

struct Water {
    deep: vec4<f32>,
    shallow: vec4<f32>,
    sky: vec4<f32>,
    surface: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> water: Water;

// A sum of four directional waves. Use the analytical gradient for the
// normal. The wave function does not need vertex texture fetch support.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let flow = water.surface.x * vec2(p.x + p.y, p.z + p.y);
    let t = globals.time * water.surface.y;
    let kx = vec4(1.37, 0.62, 4.27, -2.88);
    let ky = vec4(1.12, -3.37, 1.22, -6.79);
    let amplitude = vec4(0.41, 0.23, 0.12, 0.046);
    let phases = kx * flow.x + ky * flow.y + vec4(1.59, -1.18, -2.33, 3.78)*t;
    let crests = sin(phases);
    let gradients = cos(phases) * amplitude;
    let slope = vec2(dot(gradients, kx), dot(gradients, ky));
    let n = normalize(in.world_normal + water.surface.z*vec3(-slope.x, 0.0, -slope.y));
    let eye = normalize(view.world_position - p);
    let rim = pow(1.0 - clamp(dot(n,eye),0.0,1.0), 4.0);
    let sun = normalize(vec3(0.61, 0.72, -0.34));
    let glint = pow(max(0., dot(reflect(-eye,n),sun)), 80.);
    let wave = dot(crests,amplitude);
    let edge = min(in.uv, vec2(1.) - in.uv);
    let shore = min(edge.x,edge.y) + 0.014*wave;
    let shallow = smoothstep(-0.36, 0.69, wave+0.37-2.7*shore);
    let body = mix(water.deep.rgb, water.shallow.rgb, shallow);
    let bright = 1.0-smoothstep(0.016, 0.15, abs(dot(crests,vec4(0.45,0.35,-0.51,-0.24))));
    let foam = 1.0-smoothstep(0., max(0.001,water.surface.w), shore);
    let color = mix(body,water.sky.rgb,0.09 + 0.68*rim) +
        vec3(0.46,0.92,1.) * (foam*foam+bright*0.15*shallow) + vec3(4.,3.55,2.03)*glint;
    return vec4(color,1.);
}
