import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Ground {
    // Color, and in w the repeats per meter.
    colors: array<vec4<f32>, 4>,
    // Roughness, whether there is a color image, and a bump image.
    details: array<vec4<f32>, 4>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: Ground;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var smooth_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var color_0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var color_1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var color_2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var color_3: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var bump_0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var bump_1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var bump_2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var bump_3: texture_2d<f32>;

// The compiler wants a fixed texture for each read.
fn color_of(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    switch layer {
        case 0: { return textureSampleGrad(color_0, smooth_sampler, uv, dx, dy).rgb; }
        case 1: { return textureSampleGrad(color_1, smooth_sampler, uv, dx, dy).rgb; }
        case 2: { return textureSampleGrad(color_2, smooth_sampler, uv, dx, dy).rgb; }
        default: { return textureSampleGrad(color_3, smooth_sampler, uv, dx, dy).rgb; }
    }
}
fn bump_of(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec2<f32> {
    var c = vec2(0.5);
    switch layer {
        case 0: { c = textureSampleGrad(bump_0, smooth_sampler, uv, dx, dy).rg; }
        case 1: { c = textureSampleGrad(bump_1, smooth_sampler, uv, dx, dy).rg; }
        case 2: { c = textureSampleGrad(bump_2, smooth_sampler, uv, dx, dy).rg; }
        default: { c = textureSampleGrad(bump_3, smooth_sampler, uv, dx, dy).rg; }
    }
    return c * 2.0 - 1.0;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

@fragment
fn fragment(vertex: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex;
    var share = max(in.color, vec4(0.0));
    in.color = vec4(1.0);
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let normal = normalize(in.world_normal);
    // Each side of a cliff gets the image from that side, not stretched.
    var side = pow(abs(normal), vec3(6.0));
    side /= side.x + side.y + side.z;
    share /= max(share.x + share.y + share.z + share.w, 0.001);

    // Large, faint patches break up the repetition.
    let broad = noise(p.xz * 0.11) * 0.6 + noise(p.xz * 0.43 + 17.0) * 0.4;
    let far = length(dx) + length(dy);
    let fine = mix(noise(p.xz * 5.3 + p.y * 3.1), 0.5, saturate(far * 6.0));

    var color = vec3(0.0);
    var bump = vec3(0.0);
    var rough = 0.0;
    for (var i = 0; i < 4; i++) {
        let weight = share[i];
        if weight < 0.004 {
            continue;
        }
        let scale = ground.colors[i].w;
        let detail = ground.details[i];
        var own = vec3(1.0);
        if detail.y > 0.5 {
            own = vec3(0.0);
            if side.y > 0.02 {
                own += side.y * color_of(i, p.xz * scale, dx.xz * scale, dy.xz * scale);
            }
            if side.x > 0.02 {
                let turn = vec2(1.0, -1.0) * scale;
                own += side.x * color_of(i, p.zy * turn, dx.zy * turn, dy.zy * turn);
            }
            if side.z > 0.02 {
                let turn = vec2(1.0, -1.0) * scale;
                own += side.z * color_of(i, p.xy * turn, dx.xy * turn, dy.xy * turn);
            }
        } else {
            // A plain color looks like a material with some grain.
            own *= 0.86 + 0.28 * fine;
        }
        if detail.z > 0.5 {
            if side.y > 0.02 {
                let b = bump_of(i, p.xz * scale, dx.xz * scale, dy.xz * scale);
                bump += weight * side.y * vec3(b.x, 0.0, -b.y);
            }
            if side.x > 0.02 {
                let turn = vec2(1.0, -1.0) * scale;
                let b = bump_of(i, p.zy * turn, dx.zy * turn, dy.zy * turn);
                bump += weight * side.x * vec3(0.0, b.y, b.x);
            }
            if side.z > 0.02 {
                let turn = vec2(1.0, -1.0) * scale;
                let b = bump_of(i, p.xy * turn, dx.xy * turn, dy.xy * turn);
                bump += weight * side.z * vec3(b.x, b.y, 0.0);
            }
        }
        color += weight * own * ground.colors[i].rgb;
        rough += weight * detail.x;
    }
    color *= 0.86 + 0.28 * broad;
    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.perceptual_roughness = clamp(rough, 0.089, 1.0);
    pbr.N = normalize(normal + bump);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
