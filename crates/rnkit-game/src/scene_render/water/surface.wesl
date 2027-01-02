import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{
        view, globals, view_transmission_texture, view_transmission_sampler,
    },
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::{frag_coord_to_ndc, position_ndc_to_world},
};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct Values {
    // Colors, and in w how clear it is and the width of the foam.
    shallow: vec4<f32>,
    deep: vec4<f32>,
    // Direction of the flow, waves per meter, and their steepness.
    flow: vec4<f32>,
    // Speed of the flow, and steps to look for what is mirrored.
    motion: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: Values;

fn hash(p: vec2<f32>) -> vec2<f32> {
    let q = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)));
    return fract(sin(q) * 43758.547) * 2.0 - 1.0;
}
// Noise with its slope, so that ripples need a single evaluation.
fn ripple(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let ga = hash(i);
    let gb = hash(i + vec2(1.0, 0.0));
    let gc = hash(i + vec2(0.0, 1.0));
    let gd = hash(i + vec2(1.0, 1.0));
    let a = dot(ga, f);
    let b = dot(gb, f - vec2(1.0, 0.0));
    let c = dot(gc, f - vec2(0.0, 1.0));
    let d = dot(gd, f - vec2(1.0, 1.0));
    let k = a - b - c + d;
    let slope = ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd)
        + du * (u.yx * k + vec2(b, c) - a);
    return vec3(a + u.x * (b - a) + u.y * (c - a) + u.x * u.y * k, slope);
}
// Several sizes of ripples that travel in slightly different directions.
fn waves(place: vec2<f32>, blur: f32) -> vec3<f32> {
    let along = water.flow.xy;
    let time = globals.time * water.motion.x;
    var size = water.flow.z;
    var strength = 1.0;
    var turn = 0.0;
    var sum = vec3(0.0);
    for (var i = 0; i < 5; i++) {
        // Ripples smaller than a pixel would only flicker.
        let visible = 1.0 - smoothstep(0.25, 0.9, blur * size);
        if visible <= 0.0 {
            break;
        }
        let c = cos(turn);
        let s = sin(turn);
        let way = vec2(along.x * c - along.y * s, along.x * s + along.y * c);
        let wave = ripple(place * size - way * time * sqrt(size) * 0.55 + f32(i) * 13.7);
        sum += vec3(wave.x, wave.yz) * strength * visible;
        size *= 1.93;
        strength *= 0.7;
        turn = -turn * 1.3 + 0.55;
    }
    return sum;
}

// The finished picture of everything that is not water.
fn seen_at(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(view_transmission_texture, view_transmission_sampler, uv, 0.0).rgb;
}
fn uv_of(coord: vec2<f32>) -> vec2<f32> {
    return coord / view.viewport.zw;
}

@if(DEPTH_PREPASS)
// Follow a mirrored ray over the picture until it passes behind something.
// Returns its color and how certain it is.
fn mirrored_scene(start: vec3<f32>, way: vec3<f32>, noise: f32) -> vec4<f32> {
    let steps = i32(water.motion.y);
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
            let sure = real * smoothstep(0.0, 0.12, edge) * step(start.y, hit.y + 0.02);
            return vec4(seen_at(at), sure);
        }
        before = far;
        length *= 1.28;
    }
    return vec4(0.0);
}

@fragment
fn fragment(vertex: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex;
    let place = in.world_position.xyz;
    let blur = max(length(dpdx(place.xz)), length(dpdy(place.xz)));
    let wave = waves(place.xz, blur);
    let steep = water.flow.w;
    var pbr = pbr_input_from_standard_material(in, is_front);
    // The picture below is drawn here, not by the standard material.
    pbr.material.specular_transmission = 0.0;
    let up = select(-1.0, 1.0, is_front);
    pbr.N = normalize(vec3(-wave.y * steep, 1.0, -wave.z * steep)) * up;

    let eye = view.world_position - place;
    let away = length(eye);
    let toward = eye / away;
    // A ripple that mirrors what is below the horizon would in truth mirror
    // the next ripple, and that one the sky.
    if is_front {
        var mirrored = reflect(-toward, pbr.N);
        if mirrored.y < 0.12 {
            mirrored.y = 0.12 + (0.12 - mirrored.y) * 0.35;
            pbr.N = normalize(toward + normalize(mirrored));
        }
    }
    let coord = in.position;
    var under = seen_at(uv_of(coord.xy));
    // Without the depth it is as if it were a few meters deep everywhere.
    var way = 4.0;
    var below = 1000.0;
    var mirror_color = vec4(0.0);
@if(DEPTH_PREPASS) {
    let straight = prepass_depth(coord, 0u);
    let ground = position_ndc_to_world(
        frag_coord_to_ndc(vec4(coord.xy, max(straight, 1e-7), 1.0)),
    );
    way = distance(ground, place);
    below = max(place.y - ground.y, 0.0);
    // Ripples bend what is below, more the deeper it is.
    let bend = -wave.yz * steep * 60.0 / max(away, 1.0)
        * saturate(below) * saturate(1.0 - blur * 4.0);
    let limit = view.viewport.zw - 1.0;
    let other = clamp(coord.xy + bend * view.viewport.w / 900.0, vec2(0.0), limit);
    let bent = prepass_depth(vec4(other, coord.zw), 0u);
    // Something in front of the water is not below it.
    if bent < coord.z {
        let seen = position_ndc_to_world(frag_coord_to_ndc(vec4(other, max(bent, 1e-7), 1.0)));
        way = distance(seen, place);
        under = seen_at(uv_of(other));
    }
    if straight <= 0.0 {
        way = 1000.0;
        below = 1000.0;
    }
    if is_front && water.motion.y > 0.5 {
        // Smoother than the light on it, or far reflections would be torn.
        let calm = normalize(vec3(-wave.y * steep * 0.35, 1.0, -wave.z * steep * 0.35));
        var ray = reflect(-toward, calm);
        ray.y = max(ray.y, 0.01);
        let noise = fract(52.9829189 * fract(dot(coord.xy, vec2(0.06711056, 0.00583715))));
        mirror_color = mirrored_scene(place, normalize(ray), noise);
    }
}
    // Light fades along its way through the water.
    let murky = 1.0 - exp(-3.0 * way * water.shallow.w);
    let color = mix(water.shallow.rgb, water.deep.rgb, saturate(murky * 1.15));
    var solid = mix(0.06, 1.0, murky);

    // Foam washes in and out where the ground comes up.
    pbr.material.base_color = vec4(color, 1.0);
    let foam = water.deep.w;
    var bubbles = 0.0;
    if foam > 0.0 {
        let breath = 0.5 + 0.5 * sin(globals.time * water.motion.x * 0.9 + wave.x * 5.0);
        let grain = ripple(place.xz * 5.0 + wave.yz * 0.7).x * 0.5 + 0.5;
        // A steep wall gets a thin seam, a flat beach a wide wash.
        let shore = max(below, way * 0.35);
        let line = 1.0 - smoothstep(0.0, 1.0, shore / (foam * (0.6 + 0.6 * breath)));
        bubbles = smoothstep(0.52, 0.8, grain * 0.62 + line * 0.5) * smoothstep(0.0, 0.35, line);
        pbr.material.base_color = vec4(mix(color, vec3(0.92, 0.96, 0.97), bubbles), 1.0);
        solid = max(solid, bubbles * 0.95);
    }
    // Calm water far away averages ripples that are too small to see.
    pbr.material.perceptual_roughness = clamp(
        mix(pbr.material.perceptual_roughness, 0.8, bubbles)
            + saturate(blur * 1.5) * steep * 0.5,
        0.045, 1.0,
    );
    let facing = saturate(dot(pbr.N, toward));
    let mirror = (0.02 + 0.98 * pow(1.0 - facing, 5.0)) * (1.0 - bubbles);
    // What stands beside the water covers the sky in the mirror.
    pbr.specular_occlusion = 1.0 - mirror_color.a;

    var out: FragmentOutput;
    var lit = apply_pbr_lighting(pbr).rgb;
    lit += mirror_color.rgb * mirror_color.a * mirror;
    lit = main_pass_post_lighting_processing(pbr, vec4(lit, 1.0)).rgb;
    // The mirror stays, also where the water itself is clear, and the edge of
    // the plane touches the ground without a hard line.
    let cover = max(solid, mirror) * smoothstep(0.0, 0.05, below);
    out.color = vec4(mix(under, lit, saturate(cover)), 1.0);
    return out;
}
