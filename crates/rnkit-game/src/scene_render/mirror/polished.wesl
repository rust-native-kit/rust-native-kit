import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals, view_transmission_texture, view_transmission_sampler},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_ndc_to_world,
};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct Values {
    // Steps to look for what is mirrored.
    settings: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> mirror: Values;

// The finished picture of everything that is not polished itself.
fn seen_at(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(view_transmission_texture, view_transmission_sampler, uv, 0.0).rgb;
}

@if(DEPTH_PREPASS)
// Follow a mirrored ray over the picture until it passes behind something.
// Returns its color and how certain it is.
fn mirrored_scene(start: vec3<f32>, way: vec3<f32>, noise: f32) -> vec4<f32> {
    let steps = i32(mirror.settings.x);
    var length = 0.25;
    var before = 0.0;
    for (var i = 0; i < steps; i++) {
        let far = before + length * (0.6 + 0.8 * noise);
        let place = start + way * far;
        let clip = view.clip_from_world * vec4(place, 1.0);
        if clip.w <= 0.0 {
            break;
        }
        let ndc = clip.xyz / clip.w;
        if any(abs(ndc.xy) > vec2(1.0)) {
            break;
        }
        let uv = ndc.xy * vec2(0.5, -0.5) + 0.5;
        let depth = prepass_depth(vec4(uv * view.viewport.zw, 0.0, 1.0), 0u);
        if depth > ndc.z {
            // Between the last two steps. Halve until it is exact.
            var low = before;
            var high = far;
            for (var j = 0; j < 5; j++) {
                let middle = (low + high) * 0.5;
                let c = view.clip_from_world * vec4(start + way * middle, 1.0);
                let n = c.xyz / c.w;
                let d = prepass_depth(
                    vec4((n.xy * vec2(0.5, -0.5) + 0.5) * view.viewport.zw, 0.0, 1.0), 0u,
                );
                if d > n.z {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            let c = view.clip_from_world * vec4(start + way * high, 1.0);
            let n = c.xyz / c.w;
            let at = n.xy * vec2(0.5, -0.5) + 0.5;
            let found = prepass_depth(vec4(at * view.viewport.zw, 0.0, 1.0), 0u);
            let hit = position_ndc_to_world(vec3(n.xy, found));
            // A ray that passes far behind an object did not meet it.
            let gap = distance(hit, start + way * high);
            let real = 1.0 - smoothstep(0.3, 1.0, gap / (0.4 + length));
            // Nothing is known beyond the edge of the picture.
            let edge = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y));
            let sure = real * smoothstep(0.0, 0.12, edge);
            return vec4(seen_at(at), sure);
        }
        before = far;
        length *= 1.28;
    }
    return vec4(0.0);
}

fn noise(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Opaque. It is only drawn late to know the picture around it.
    pbr.material.specular_transmission = 0.0;
    pbr.material.base_color = alpha_discard(
        pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color,
    );
    let rough = pbr.material.perceptual_roughness;
    var found = vec4(0.0);
@if(DEPTH_PREPASS)
    if mirror.settings.x > 0.5 && rough < 0.5 {
        let turn = f32(globals.frame_count % 64u) * 5.588238;
        let a = noise(in.position.xy + turn);
        let b = noise(in.position.yx + turn * 1.7 + 31.4);
        // Rough surfaces spread the mirror. Smoothing over pictures blends it.
        let spread = rough * rough * 0.9;
        let angle = a * 6.2831853;
        let side = normalize(cross(pbr.N, select(vec3(0.0, 1.0, 0.0), vec3(1.0, 0.0, 0.0), abs(pbr.N.y) > 0.9)));
        let other = cross(pbr.N, side);
        let n = normalize(pbr.N + (side * cos(angle) + other * sin(angle)) * sqrt(b) * spread);
        var ray = reflect(-pbr.V, n);
        // Never into the surface itself.
        let into = dot(ray, pbr.world_normal);
        ray = normalize(ray + pbr.world_normal * max(0.02 - into, 0.0));
        let start = in.world_position.xyz + pbr.world_normal * 0.02;
        found = mirrored_scene(start, ray, a);
        found.a *= 1.0 - smoothstep(0.35, 0.5, rough);
    }
    pbr.specular_occlusion *= 1.0 - found.a;
    // How much light this material mirrors at this angle.
    let metal = pbr.material.metallic;
    let base = mix(
        0.16 * pbr.material.reflectance * pbr.material.reflectance, pbr.material.base_color.rgb, metal,
    );
    let facing = saturate(dot(pbr.N, pbr.V));
    let share = base + (max(vec3(1.0 - rough), base) - base) * pow(1.0 - facing, 5.0);
    var out: FragmentOutput;
    var lit = apply_pbr_lighting(pbr).rgb + found.rgb * found.a * share;
    out.color = main_pass_post_lighting_processing(pbr, vec4(lit, 1.0));
    return out;
}
