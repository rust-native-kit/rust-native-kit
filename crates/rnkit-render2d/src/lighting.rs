//! Light for a flat scene. All lights are added into a small off-screen
//! picture, and one quad multiplies what was drawn before it. The cost follows
//! the area of the lights, not their number times the size of the screen.
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState,
        RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureFormat,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};
use std::f32::consts::{PI, TAU};

/// A light in view points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub center: Vec2,
    /// Where it has faded out completely.
    pub radius: f32,
    /// One is the full color of the picture, two the brightest possible.
    pub color: LinearRgba,
    /// Direction of the beam. Its length does not matter.
    pub aim: Vec2,
    /// Full opening angle in radians. A full turn shines everywhere.
    pub cone: f32,
    /// Share of the cone that fades towards its edge, from 0 to 1.
    pub softness: f32,
}

/// Everything that lights one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Illumination {
    ambient: LinearRgba,
    positions: Vec<[f32; 3]>,
    local: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    beams: Vec<[f32; 4]>,
    indices: Vec<u32>,
    outline: Vec<Vec2>,
    count: usize,
    pub(crate) before: usize,
    size: Vec2,
}
impl Illumination {
    pub(crate) fn begin(&mut self, size: Vec2, ambient: LinearRgba, before: usize) {
        self.ambient = ambient;
        self.size = size;
        self.before = before;
        self.positions.clear();
        self.local.clear();
        self.colors.clear();
        self.beams.clear();
        self.indices.clear();
        self.outline.clear();
        self.count = 0;
    }
    /// Add a light. `walls` are segments in view points that stop it. Only
    /// pass those near the light.
    pub fn add(&mut self, glow: Glow, walls: &[[Vec2; 2]]) {
        let Glow {
            center,
            radius,
            color,
            ..
        } = glow;
        if !center.is_finite()
            || !(radius.is_finite() && radius > 0.)
            || glow.cone.is_nan()
            || glow.cone <= 0.
        {
            return;
        }
        let lowest = center - radius;
        if (center + radius).cmple(Vec2::ZERO).any() || lowest.cmpge(self.size).any() {
            return;
        }
        // Compare cosines in the shader. At a full turn nothing is cut off.
        let (outer, slope) = if glow.cone >= TAU - 1e-3 {
            (-2., 1.)
        } else {
            let half = glow.cone * 0.5;
            let inner = (half * (1. - glow.softness.clamp(0., 1.))).cos();
            let outer = half.cos();
            (outer, 1. / (inner - outer).max(0.002))
        };
        let aim = glow.aim.normalize_or(Vec2::X);
        // Y points up in the mesh.
        let beam = [aim.x, -aim.y, outer, slope];
        let color = [color.red, color.green, color.blue, 1.];
        let half = self.size * 0.5;
        let base = self.positions.len() as u32;
        self.outline.clear();
        reach(center, radius, walls, &mut self.outline);
        for p in std::iter::once(center).chain(self.outline.iter().copied()) {
            self.positions.push([p.x - half.x, half.y - p.y, 0.]);
            let v = (p - center) / radius;
            self.local.push([v.x, -v.y]);
            self.colors.push(color);
            self.beams.push(beam);
        }
        self.count += 1;
        let n = self.outline.len() as u32;
        for i in 0..n {
            // Clockwise in view points is counterclockwise with Y up.
            self.indices
                .extend([base, base + 1 + (i + 1) % n, base + 1 + i]);
        }
    }
    pub fn lights(&self) -> usize {
        self.count
    }
    /// Corners of all outlines. More shadows need more.
    pub fn outline_points(&self) -> usize {
        self.positions.len() - self.count
    }
    fn mesh(&self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.local.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.beams.clone())
        .with_inserted_indices(Indices::U32(self.indices.clone()))
    }
}

/// The outline of what a light reaches, in order around it.
fn reach(center: Vec2, radius: f32, walls: &[[Vec2; 2]], out: &mut Vec<Vec2>) {
    const SIDES: usize = 16;
    const SECTORS: usize = 64;
    // The straight sides must not cut into the round light.
    let far = radius / (PI / SIDES as f32).cos();
    let even = (0..SIDES).map(|i| (i as f32 + 0.37) / SIDES as f32 * TAU - PI);
    let near: Vec<[Vec2; 2]> = walls
        .iter()
        .map(|[a, b]| [*a - center, *b - center])
        .filter(|[a, b]| {
            let edge = *b - *a;
            let t = (-a.dot(edge) / edge.length_squared()).clamp(0., 1.);
            let distance = (*a + edge * t).length();
            // Seen exactly from its end, a wall hides nothing.
            distance < far && distance > 1e-4 && a.perp_dot(*b).abs() > 1e-4
        })
        .collect();
    if near.is_empty() {
        out.extend(even.map(|a| center + Vec2::from_angle(a) * far));
        return;
    }
    // Only test the walls in the direction of a ray.
    let mut sectors: [Vec<u32>; SECTORS] = std::array::from_fn(|_| Vec::new());
    let sector = |angle: f32| ((angle + PI) / TAU * SECTORS as f32).floor() as i32;
    let mut angles: Vec<f32> = even.collect();
    for (i, [a, b]) in near.iter().enumerate() {
        let (start, span) = (a.to_angle(), a.angle_to(*b));
        let (lo, hi) = (start.min(start + span), start.max(start + span));
        for s in sector(lo - 0.002)..=sector(hi + 0.002) {
            sectors[s.rem_euclid(SECTORS as i32) as usize].push(i as u32);
        }
        // Where the wall leaves the light. The outline bends there too.
        let edge = *b - *a;
        let (qa, qb, qc) = (
            edge.length_squared(),
            a.dot(edge),
            a.length_squared() - far * far,
        );
        let root = (qb * qb - qa * qc).max(0.).sqrt();
        for t in [(-qb - root) / qa, (-qb + root) / qa] {
            if t > 0. && t < 1. {
                angles.push((*a + edge * t).to_angle());
            }
        }
        for p in [a, b] {
            let angle = p.to_angle();
            // Just before and after a corner, never exactly at it.
            for angle in [angle - 1e-4, angle + 1e-4] {
                angles.push(if angle < -PI {
                    angle + TAU
                } else if angle >= PI {
                    angle - TAU
                } else {
                    angle
                });
            }
        }
    }
    // Where two walls cross, the nearer one changes without a corner.
    for list in &sectors {
        for (n, &i) in list.iter().enumerate() {
            for &j in &list[n + 1..] {
                let ([a, b], [c, d]) = (near[i as usize], near[j as usize]);
                let (u, v) = (b - a, d - c);
                let cross = u.perp_dot(v);
                let s = (c - a).perp_dot(v) / cross;
                let t = (c - a).perp_dot(u) / cross;
                if s > 0. && s < 1. && t > 0. && t < 1. {
                    angles.push((a + u * s).to_angle());
                }
            }
        }
    }
    angles.sort_unstable_by(f32::total_cmp);
    for angle in angles {
        let ray = Vec2::from_angle(angle);
        let list = &sectors[sector(angle).rem_euclid(SECTORS as i32) as usize];
        let nearest = list
            .iter()
            .filter_map(|&i| {
                let [a, b] = near[i as usize];
                let edge = b - a;
                let cross = ray.perp_dot(edge);
                let along = a.perp_dot(ray) / cross;
                let distance = a.perp_dot(edge) / cross;
                ((-1e-6..=1.000001).contains(&along) && distance > 0.).then_some(distance)
            })
            .fold(far, f32::min);
        out.push(center + ray * nearest);
    }
}

/// Adds lights to the light picture.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
struct GlowMaterial {}
/// Multiplies the scene with the light picture.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct ShadeMaterial {
    #[texture(0)]
    #[sampler(1)]
    light: Handle<Image>,
}
fn blend(descriptor: &mut RenderPipelineDescriptor, src: BlendFactor, dst: BlendFactor) {
    let keep = BlendComponent {
        src_factor: BlendFactor::Zero,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    };
    for target in descriptor
        .fragment
        .iter_mut()
        .flat_map(|f| f.targets.iter_mut().flatten())
    {
        target.blend = Some(BlendState {
            color: BlendComponent {
                src_factor: src,
                dst_factor: dst,
                operation: BlendOperation::Add,
            },
            alpha: keep,
        });
    }
}
impl Material2d for GlowMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_render2d/glow.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        blend(descriptor, BlendFactor::One, BlendFactor::One);
        Ok(())
    }
}
impl Material2d for ShadeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_render2d/shade.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Twice the product, so that light can also brighten.
        blend(descriptor, BlendFactor::Dst, BlendFactor::Src);
        Ok(())
    }
}

/// The camera of the light picture. Filter it out when looking for the game's.
#[derive(Component)]
pub struct LightCamera;

/// Owns the light picture. Nothing exists until a scene first uses light.
#[derive(Resource, Default)]
pub struct Lighting {
    next: Option<Illumination>,
    pending: bool,
    last: Option<Illumination>,
    stage: Option<Stage>,
}
struct Stage {
    camera: Entity,
    glows: Entity,
    shade: Entity,
    size: UVec2,
}
impl Lighting {
    /// Hand over the light of the frame just drawn, or none.
    pub fn submit(&mut self, light: Option<&Illumination>) {
        if self.last.as_ref() == light {
            return;
        }
        self.next = light.cloned();
        self.pending = true;
    }
}

/// Light is soft. One texel per point is enough and hides hard shadow edges.
fn resolution(size: Vec2) -> UVec2 {
    let scale = (1024. / size.max_element()).min(1.);
    (size * scale).ceil().as_uvec2().max(UVec2::ONE)
}

fn show(
    mut lighting: ResMut<Lighting>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
    mut shades: ResMut<Assets<ShadeMaterial>>,
) {
    if !lighting.pending {
        return;
    }
    let lighting = &mut *lighting;
    lighting.pending = false;
    let next = lighting.next.take();
    let Some(frame) = &next else {
        if let Some(stage) = lighting.stage.take() {
            for entity in [stage.camera, stage.glows, stage.shade] {
                commands.entity(entity).despawn();
            }
        }
        lighting.last = None;
        return;
    };
    let old = lighting.last.as_ref();
    let size = resolution(frame.size);
    if lighting.stage.as_ref().is_some_and(|s| s.size != size) {
        let stage = lighting.stage.take().unwrap();
        for entity in [stage.camera, stage.glows, stage.shade] {
            commands.entity(entity).despawn();
        }
    }
    let fresh = lighting.stage.is_none();
    let layer = RenderLayers::layer(LAYER);
    let stage = lighting.stage.get_or_insert_with(|| {
        let picture = images.add(Image::new_target_texture(
            size.x,
            size.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        Stage {
            size,
            camera: commands
                .spawn((
                    LightCamera,
                    Camera2d,
                    RenderTarget::Image(picture.clone().into()),
                    Msaa::Sample4,
                    layer.clone(),
                ))
                .id(),
            glows: commands
                .spawn((
                    MeshMaterial2d(glows.add(GlowMaterial {})),
                    bevy::camera::visibility::NoFrustumCulling,
                    layer.clone(),
                ))
                .id(),
            shade: commands
                .spawn((
                    MeshMaterial2d(shades.add(ShadeMaterial { light: picture })),
                    Mesh2d(meshes.add(Rectangle::from_size(Vec2::ONE))),
                    bevy::camera::visibility::NoFrustumCulling,
                ))
                .id(),
        }
    });
    if fresh || old.is_none_or(|o| o.ambient != frame.ambient || o.size != frame.size) {
        let c = frame.ambient;
        commands.entity(stage.camera).insert((
            Camera {
                order: -8,
                clear_color: ClearColorConfig::Custom(Color::linear_rgb(
                    c.red * 0.5,
                    c.green * 0.5,
                    c.blue * 0.5,
                )),
                ..default()
            },
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: frame.size.x,
                    height: frame.size.y,
                },
                ..OrthographicProjection::default_2d()
            }),
        ));
    }
    if fresh || old.is_none_or(|o| o.before != frame.before || o.size != frame.size) {
        // Between the drawings before and after it, like DrawingLayer.
        let z = (frame.before as f32 - 0.5) / 65536.;
        commands
            .entity(stage.shade)
            .insert(Transform::from_xyz(0., 0., z).with_scale(frame.size.extend(1.)));
    }
    if frame.indices.is_empty() {
        commands.entity(stage.glows).remove::<Mesh2d>();
    } else {
        commands
            .entity(stage.glows)
            .insert(Mesh2d(meshes.add(frame.mesh())));
    }
    lighting.last = next;
}

/// Free for games and overlays: Bevy's default is 0.
const LAYER: usize = 29;

/// When [`Lighting`] must be filled and is turned into GPU work.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LightingSystems;

pub struct LightingPlugin;
impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glow.wesl");
        embedded_asset!(app, "shade.wesl");
        app.add_plugins((
            Material2dPlugin::<GlowMaterial>::default(),
            Material2dPlugin::<ShadeMaterial>::default(),
        ))
        .init_resource::<Lighting>()
        .add_systems(Update, show.in_set(LightingSystems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a point is inside the outline around the light.
    fn lit(center: Vec2, outline: &[Vec2], p: Vec2) -> bool {
        (0..outline.len()).any(|i| {
            let [a, b, c] = [center, outline[i], outline[(i + 1) % outline.len()]];
            let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
            let s = [side(a, b), side(b, c), side(c, a)];
            s.iter().all(|v| *v >= -1e-3) || s.iter().all(|v| *v <= 1e-3)
        })
    }

    #[test]
    fn shadows_match_a_ray_to_every_point() {
        let mut seed = 7u32;
        let mut random = |lo: f32, hi: f32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            lo + (hi - lo) * (seed >> 8) as f32 / (1 << 24) as f32
        };
        let (mut dark, mut total) = (0, 0);
        for _ in 0..60 {
            let center = vec2(random(80., 220.), random(80., 220.));
            let walls: Vec<_> = (0..24)
                .map(|_| {
                    let a = vec2(random(0., 300.), random(0., 300.));
                    [a, a + vec2(random(-60., 60.), random(-60., 60.))]
                })
                .collect();
            let mut outline = Vec::new();
            reach(center, 120., &walls, &mut outline);
            for _ in 0..200 {
                let p = center + Vec2::from_angle(random(0., TAU)) * random(1., 119.);
                // How far the straight line passes from each wall's ends.
                let mut blocked = false;
                let mut close = false;
                for [a, b] in &walls {
                    let (ray, edge) = (p - center, *b - *a);
                    let cross = ray.perp_dot(edge);
                    let t = (*a - center).perp_dot(edge) / cross;
                    let s = (*a - center).perp_dot(ray) / cross;
                    blocked |= (0. ..=1.).contains(&t) && (0. ..=1.).contains(&s);
                    // Too close to the edge of a shadow to call.
                    let near = |q: Vec2| ray.angle_to(q - center).abs() < 4e-4;
                    close |= (t - 1.).abs() < 0.01 || near(*a) || near(*b);
                }
                if !close {
                    assert_eq!(lit(center, &outline, p), !blocked, "{center} {p}");
                    total += 1;
                    dark += usize::from(blocked);
                }
            }
        }
        assert!(total > 6000 && dark > 1000, "{dark} of {total}");
    }

    #[test]
    fn a_closed_room_does_not_leak_and_odd_input_is_ignored() {
        let corners = [vec2(0., 0.), vec2(80., 0.), vec2(80., 60.), vec2(0., 60.)];
        let walls: Vec<_> = (0..4).map(|i| [corners[i], corners[(i + 1) % 4]]).collect();
        for center in [vec2(40., 30.), vec2(1., 1.), vec2(79.5, 30.)] {
            let mut outline = Vec::new();
            reach(center, 500., &walls, &mut outline);
            for p in outline {
                assert!(p.cmpge(Vec2::splat(-0.05)).all() && p.cmple(vec2(80.05, 60.05)).all());
            }
        }
        let glow = Glow {
            center: vec2(50., 50.),
            radius: 20.,
            color: LinearRgba::WHITE,
            aim: Vec2::ZERO,
            cone: TAU,
            softness: 0.,
        };
        let mut light = Illumination::default();
        light.begin(Vec2::splat(100.), LinearRgba::BLACK, 0);
        let point = [vec2(50., 50.); 2];
        light.add(glow, &[point, [Vec2::NAN; 2]]);
        assert_eq!(light.lights(), 1);
        assert!(light.positions.iter().flatten().all(|v| v.is_finite()));
        for bad in [
            Glow { radius: 0., ..glow },
            Glow {
                radius: f32::NAN,
                ..glow
            },
            Glow { cone: 0., ..glow },
            Glow {
                center: vec2(-30., 0.),
                ..glow
            },
        ] {
            light.add(bad, &[]);
        }
        assert_eq!(light.lights(), 1);
        assert_eq!(resolution(vec2(390., 844.)), uvec2(390, 844));
        assert_eq!(resolution(vec2(2048., 512.)), uvec2(1024, 256));
    }
}
