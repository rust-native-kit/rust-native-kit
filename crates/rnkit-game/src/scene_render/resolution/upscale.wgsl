// Rebuilds a full picture from smaller ones. Each frame samples other places
// inside its pixels, so that a few of them together know the fine detail.
struct Frame {
    small: vec2<f32>,
    full: vec2<f32>,
    // Where in its pixel this frame looked.
    jitter: vec2<f32>,
    // 0 forgets earlier frames.
    keep: f32,
    // Frames to remember where nothing moves.
    memory: f32,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;
@group(0) @binding(3) var history: texture_2d<f32>;
@group(0) @binding(4) var motion: texture_2d<f32>;
@group(0) @binding(5) var depth: texture_depth_2d;

struct Output {
    @location(0) shown: vec4<f32>,
    @location(1) history: vec4<f32>,
}

// Square roots are close to how bright a color looks. Averages stay natural.
fn load(at: vec2<i32>) -> vec3<f32> {
    let last = vec2<i32>(frame.small) - 1;
    return sqrt(max(textureLoad(picture, clamp(at, vec2(0), last), 0).rgb, vec3(0.0)));
}
fn to_ycocg(c: vec3<f32>) -> vec3<f32> {
    return vec3(dot(c, vec3(0.25, 0.5, 0.25)), 0.5 * (c.r - c.b), dot(c, vec3(-0.25, 0.5, -0.25)));
}
fn to_rgb(c: vec3<f32>) -> vec3<f32> {
    return vec3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z);
}

// Catmull-Rom without its corners, in five reads.
fn remembered(uv: vec2<f32>) -> vec3<f32> {
    let position = uv * frame.full;
    let center = floor(position - 0.5) + 0.5;
    let f = position - center;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let p0 = (center - 1.0) / frame.full;
    let p3 = (center + 2.0) / frame.full;
    let p12 = (center + w2 / w12) / frame.full;
    var sum = vec4(0.0);
    sum += vec4(textureSampleLevel(history, smooth_sampler, vec2(p12.x, p0.y), 0.0).rgb, 1.0) * w12.x * w0.y;
    sum += vec4(textureSampleLevel(history, smooth_sampler, vec2(p0.x, p12.y), 0.0).rgb, 1.0) * w0.x * w12.y;
    sum += vec4(textureSampleLevel(history, smooth_sampler, p12, 0.0).rgb, 1.0) * w12.x * w12.y;
    sum += vec4(textureSampleLevel(history, smooth_sampler, vec2(p3.x, p12.y), 0.0).rgb, 1.0) * w3.x * w12.y;
    sum += vec4(textureSampleLevel(history, smooth_sampler, vec2(p12.x, p3.y), 0.0).rgb, 1.0) * w12.x * w3.y;
    return max(sum.rgb / sum.a, vec3(0.0));
}

@fragment
fn steady(@location(0) uv: vec2<f32>) -> Output {
    // This place in the small picture, whose content is moved by the jitter.
    let place = uv * frame.small - frame.jitter;
    let base = vec2<i32>(floor(place));
    let last = vec2<i32>(frame.small) - 1;
    var sum = vec3(0.0);
    var weights = 0.0;
    var best = 0.0;
    var mean = vec3(0.0);
    var squares = vec3(0.0);
    var nearest = base;
    var closest = -1.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let at = base + vec2(x, y);
            let color = to_ycocg(load(at));
            let away = vec2<f32>(at) + 0.5 - place;
            let weight = exp(-2.2 * dot(away, away));
            sum += color * weight;
            weights += weight;
            best = max(best, weight);
            mean += color;
            squares += color * color;
            // Edges move with the object in front.
            let inside = clamp(at, vec2(0), last);
            let near = textureLoad(depth, inside, 0);
            if near > closest {
                closest = near;
                nearest = inside;
            }
        }
    }
    let now = sum / weights;
    mean /= 9.0;
    let spread = sqrt(max(squares / 9.0 - mean * mean, vec3(0.0)));

    let moved = textureLoad(motion, nearest, 0).rg;
    let before = uv - moved;
    let pixels = length(moved * frame.full);
    let still = 1.0 - saturate(pixels * 2.0);
    var known = textureSampleLevel(history, smooth_sampler, before, 0.0).a * frame.keep;
    if any(before != saturate(before)) {
        known = 0.0;
    }
    // Colors that this neighborhood cannot have are from something else.
    var past = to_ycocg(remembered(before));
    let reach = spread * mix(1.0, 1.6, still) + 0.002;
    let offset = (past - mean) / reach;
    let excess = max(abs(offset.x), max(abs(offset.y), abs(offset.z)));
    if excess > 1.0 {
        past = mean + (past - mean) / excess;
        known *= mix(0.6, 0.95, still);
    }
    // An average over all frames so far, then a slowly moving one.
    let gain = max(best, 0.02);
    let count = min(known + gain, mix(frame.memory * 0.5, frame.memory, still));
    let result = max(to_rgb(mix(past, now, saturate(gain / count))), vec3(0.0));
    var out: Output;
    out.shown = vec4(result * result, 1.0);
    out.history = vec4(result, count);
    return out;
}

// Without memory, for cheap or switched off smoothing.
@fragment
fn plain(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return vec4(textureSampleLevel(picture, smooth_sampler, uv, 0.0).rgb, 1.0);
}
