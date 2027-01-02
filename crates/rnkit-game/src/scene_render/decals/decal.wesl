import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::{frag_coord_to_ndc, position_ndc_to_world},
};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;
@if(DEPTH_PREPASS && NORMAL_PREPASS)
import bevy_pbr::prepass::utils::prepass_normal;

struct Values {
    // Whether there is a color image and a bump image, and the cosine of the
    // steepest slope.
    settings: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> values: Values;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var smooth_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var color_image: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var bump_image: texture_2d<f32>;

struct Output {
    @location(0) color: vec4<f32>,
    // The place of the surface, so that water above it stays in front.
    @builtin(frag_depth) depth: f32,
}

// The surface behind this pixel gets the picture if it is inside the box.
@fragment
fn fragment(vertex: VertexOutput, @builtin(front_facing) is_front: bool) -> Output {
    var in = vertex;
@if(DEPTH_PREPASS)
    let depth = prepass_depth(in.position, 0u);
@else
    let depth = 0.0;
    let place = position_ndc_to_world(
        frag_coord_to_ndc(vec4(in.position.xy, max(depth, 1e-7), 1.0)),
    );
    let box = get_world_from_local(in.instance_index);
    let x = box[0].xyz;
    let y = box[1].xyz;
    let z = box[2].xyz;
    let away = place - box[3].xyz;
    let volume = dot(x, cross(y, z));
    let local = vec3(
        dot(away, cross(y, z)),
        dot(away, cross(z, x)),
        dot(away, cross(x, y)),
    ) / volume;

    let dx = dpdx(place);
    let dy = dpdy(place);
    var normal = normalize(cross(dy, dx));
    let eye = normalize(view.world_position - place);
    normal = select(-normal, normal, dot(normal, eye) >= 0.0);
@if(DEPTH_PREPASS && NORMAL_PREPASS)
    normal = prepass_normal(in.position, 0u);

    // At the edge of an object the next pixel is far behind it. Its distance
    // says nothing about the size of the picture here.
    let across = distance(place, view.world_position) * 0.02;
    let size = vec2(length(x), length(z));
    let step_x = clamp(vec2(dot(dx, x), dot(dx, z)) / (size * size), -across / size, across / size);
    let step_y = clamp(vec2(dot(dy, x), dot(dy, z)) / (size * size), -across / size, across / size);
    let uv = local.xz + 0.5;
    let picture = textureSampleGrad(color_image, smooth_sampler, uv, step_x, step_y);
    let bump = textureSampleGrad(bump_image, smooth_sampler, uv, step_x, step_y).rg * 2.0 - 1.0;

    let up = normalize(y);
    let facing = dot(normal, up);
    let limit = values.settings.z;
    var alpha = smoothstep(limit, min(limit + 0.12, 1.0), facing);
    // Softly gone at the top and the bottom of the box.
    alpha *= 1.0 - smoothstep(0.4, 0.5, abs(local.y));
    if depth <= 0.0 || any(abs(local) > vec3(0.5)) || alpha <= 0.002 {
        discard;
    }
    in.world_position = vec4(place, 1.0);
    in.world_normal = normal;
    in.position.z = depth;
    var pbr = pbr_input_from_standard_material(in, true);
    if values.settings.x > 0.5 {
        pbr.material.base_color *= picture;
    } else {
        // A soft round spot.
        alpha *= 1.0 - smoothstep(0.2, 0.5, length(local.xz));
    }
    pbr.material.base_color.a *= alpha;
    pbr.material.emissive = vec4(
        pbr.material.emissive.rgb * select(vec3(1.0), picture.rgb, values.settings.x > 0.5),
        pbr.material.emissive.a,
    );
    if values.settings.y > 0.5 {
        pbr.N = normalize(normal + normalize(x) * bump.x - normalize(z) * bump.y);
    } else {
        pbr.N = normal;
    }
    var out: Output;
    out.depth = depth * 1.000001;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
