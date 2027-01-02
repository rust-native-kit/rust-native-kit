//! A floating sanctuary. Static surfaces batch by material and depth slice.
//! Only distant clouds use a panorama. All playable geometry has real depth.
use crate::{
    quest::Quest,
    world::{ARCHES, Floor, TREES},
};
use rnkit_game::{
    SceneRunner, Session,
    assets::Texture,
    bevy::{
        light::{
            CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster,
            NotShadowReceiver,
        },
        prelude::*,
    },
    model::{Geometry, Influence, Vertex},
    particles::VisualRandom,
};
use std::f32::consts::{PI, TAU};
#[cfg(not(feature = "packaged"))]
macro_rules! art {
    ($name:literal) => {
        Texture::png($name, include_bytes!(concat!("../assets/", $name, ".png")))
    };
}
#[cfg(feature = "packaged")]
macro_rules! art {
    ($name:literal) => {
        Texture::packed_png($name, include_bytes!(concat!("../assets/", $name, ".png")))
    };
}
const SKY: Texture = art!("aether");
const STONE: Texture = art!("flagstone");
const SAKURA: Texture = art!("sakura");

fn c(v: u32) -> Color {
    Color::srgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
const WOOD: u32 = 0x9d2b20;
const VERMILION: u32 = 0xda432a;
const GOLD: u32 = 0xf0b34f;
const TRIM: u32 = 0xffdc83;
const BLACK: u32 = 0x201e2b;
const DARK: u32 = 0x33202a;
const BRONZE: u32 = 0x995333;
const JADE: u32 = 0x25505d;
const BAMBOO: u32 = 0x236a62;
const LIGHT: u32 = 0xffd382;
const NO_SKIN: Influence = Influence::rigid(0);

fn block(g: &mut Geometry, p: Vec3, size: Vec3, col: u32) {
    g.cuboid(p, size, Quat::IDENTITY, c(col), NO_SKIN);
}
fn rod(g: &mut Geometry, a: Vec3, b: Vec3, r: f32, col: u32) {
    g.tapered([a, b], [r, r], 8, c(col), NO_SKIN);
}
fn trunk(g: &mut Geometry, a: Vec3, b: Vec3, r: f32, r2: f32, col: u32) {
    g.tapered([a, b], [r, r2], 8, c(col), NO_SKIN);
}
fn oval(g: &mut Geometry, p: Vec3, r: Vec3, col: u32) {
    g.ellipsoid(p, r, Quat::IDENTITY, 10, c(col), NO_SKIN);
}

#[derive(Default)]
struct Scenery {
    paint: Geometry,
    stone: Geometry,
    glow: Geometry,
    leaves: Geometry,
}
impl Scenery {
    fn floor(&mut self, f: &Floor, rng: &mut VisualRandom) {
        let rot = f.rotation();
        let at = f.at();
        let base = at - rot * Vec3::Y * 0.54;
        self.paint.cuboid(
            base,
            vec3(f.width, 0.91, f.depth),
            rot,
            c(0x354751),
            NO_SKIN,
        );
        let nx = (f.width / 1.38).round().max(1.) as usize;
        let nz = (f.depth / 1.08).round().max(1.) as usize;
        let dx = f.width / nx as f32;
        let dz = f.depth / nz as f32;
        for z in 0..nz {
            for x in 0..nx {
                let local = vec3(
                    (x as f32 + 0.5) * dx - f.width * 0.5,
                    -0.071,
                    (z as f32 + 0.5) * dz - f.depth * 0.5,
                );
                let shade = rng.range(0.88, 1.);
                self.stone.cuboid(
                    at + rot * local,
                    vec3(dx - 0.012, 0.142, dz - 0.012),
                    rot,
                    Color::srgb(shade * 0.99, shade, shade * 0.97),
                    NO_SKIN,
                );
            }
        }
        for side in [-1., 1.] {
            for (x, col, w) in [
                (f.width / 2. - 0.18, 0x36464c, 0.27),
                (f.width / 2. - 0.36, GOLD, 0.041),
                (1.54, 0x273e4b, 0.135),
                (1.61, TRIM, 0.024),
            ] {
                self.paint.cuboid(
                    at + rot * vec3(side * x, 0.005, 0.),
                    vec3(w, 0.012, f.depth),
                    rot,
                    c(col),
                    NO_SKIN,
                );
            }
        }
    }

    fn lantern(&mut self, p: Vec3, k: f32) {
        let g = &mut self.paint;
        let up = Vec3::Y * k;
        for s in [-1., 1.] {
            let end = p + up * 0.325 * s;
            rod(g, end, end + up * 0.079 * s, 0.165 * k, BLACK);
            rod(
                g,
                end + up * 0.029 * s,
                end + up * 0.055 * s,
                0.172 * k,
                GOLD,
            );
        }
        for i in 0..8 {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            let v = vec3(c * 0.261, 0., s * 0.261) * k;
            for j in [-1., 1.] {
                rod(g, p + v, p + up * 0.228 * j + v * 0.793, 0.009 * k, WOOD);
            }
        }
        rod(g, p - 0.39 * up, p - 0.74 * up, 0.018 * k, GOLD);
        trunk(
            g,
            p - 0.51 * up,
            p - 0.84 * up,
            0.027 * k,
            0.061 * k,
            VERMILION,
        );
        self.glow.ellipsoid(
            p,
            vec3(0.261, 0.365, 0.261) * k,
            Quat::IDENTITY,
            16,
            c(LIGHT),
            NO_SKIN,
        );
    }

    fn arch(&mut self, p: Vec3, k: f32) {
        let g = &mut self.paint;
        let point = |x, y, z| p + vec3(x, y, z) * k;
        for s in [-1., 1.] {
            let x = 2.55 * s;
            let from = point(x, 0., 0.);
            let to = point(2.35 * s, 5.17, 0.);
            block(
                g,
                from + Vec3::Y * 0.157 * k,
                vec3(0.93, 0.314, 0.93) * k,
                0x47424a,
            );
            block(
                g,
                from + Vec3::Y * 0.348 * k,
                vec3(0.79, 0.133, 0.79) * k,
                0x97866d,
            );
            trunk(g, from, to, 0.29 * k, 0.247 * k, VERMILION);
            for (v, w, r, col) in [
                (0.07, 0.147, 0.337, BLACK),
                (0.161, 0.012, 0.347, GOLD),
                (0.077, 0.02, 0.378, BRONZE),
                (0.212, 0.017, 0.322, GOLD),
                (0.229, 0.009, 0.336, BRONZE),
                (0.635, 0.015, 0.289, GOLD),
                (0.718, 0.042, 0.31, DARK),
                (0.872, 0.022, 0.286, GOLD),
                (0.925, 0.045, 0.317, BLACK),
                (0.964, 0.019, 0.366, TRIM),
            ] {
                rod(g, from.lerp(to, v), from.lerp(to, v + w), r * k, col);
            }
            // A stepped gold corbel carries the curved ridge.
            for i in 0..4 {
                let t = i as f32;
                block(
                    g,
                    point(2.38 * s, 4.62 + t * 0.104, 0.),
                    vec3(0.62 + t * 0.21, 0.113, 0.44 + t * 0.07) * k,
                    if i % 2 == 0 { WOOD } else { GOLD },
                );
            }
        }
        for (y, w, h, z, col) in [
            (3.82, 6.68, 0.287, 0.24, WOOD),
            (3.952, 6.87, 0.08, 0.345, GOLD),
            (4.02, 6.97, 0.111, 0.41, BLACK),
            (4.988, 6.65, 0.168, 0.53, VERMILION),
        ] {
            block(g, point(0., y, 0.), vec3(w, h, z) * k, col);
        }
        for i in 0..24 {
            let x = i as f32 / 12. - 1.;
            let end = x + 1. / 12.;
            let profile = |u: f32| 0.52 * u.powi(4);
            let a = point(x * 4.1, 5.19 + profile(x), 0.);
            let b = point(end * 4.1, 5.19 + profile(end), 0.);
            let q = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
            for (y, h, d, col) in [
                (-0.1, 0.245, 0.72, WOOD),
                (0.025, 0.065, 0.835, TRIM),
                (0.20, 0.31, 0.99, BLACK),
                (0.385, 0.09, 0.865, JADE),
            ] {
                g.cuboid(
                    (a + b) * 0.5 + Vec3::Y * y * k,
                    vec3(a.distance(b) + 0.026 * k, h * k, d * k),
                    q,
                    c(col),
                    NO_SKIN,
                );
            }
        }
        // A crest, a braided rope and folded paper streamers.
        block(g, point(0., 4.44, 0.), vec3(0.66, 1.28, 0.44) * k, GOLD);
        block(g, point(0., 4.44, 0.), vec3(0.558, 1.19, 0.473) * k, JADE);
        for s in [-1., 1.] {
            let center = point(0., 4.47, 0.256 * s);
            g.cuboid(
                center,
                vec3(0.27, 0.27, 0.073) * k,
                Quat::from_rotation_z(PI * 0.25),
                c(GOLD),
                NO_SKIN,
            );
            oval(
                &mut self.glow,
                center + Vec3::Z * 0.047 * k * s,
                Vec3::splat(0.072 * k),
                LIGHT,
            );
        }
        let rope = |v: f32| point(2.48 * v, 3.09 + 0.51 * v * v, 0.117);
        for i in 0..28 {
            let a = rope((i as f32 - 14.) / 14.);
            let b = rope((i as f32 - 13.) / 14.);
            rod(
                g,
                a,
                b,
                k * 0.078,
                if i % 2 == 0 { 0x965831 } else { 0xd39657 },
            );
            if i % 5 == 4 {
                let q = a - Vec3::Y * 0.165 * k;
                g.cuboid(
                    q,
                    vec3(0.115, 0.286, 0.035) * k,
                    Quat::from_rotation_z(-0.33),
                    c(0xfff2cb),
                    NO_SKIN,
                );
                g.cuboid(
                    q + vec3(0.039, -0.176, 0.) * k,
                    vec3(0.115, 0.197, 0.034) * k,
                    Quat::from_rotation_z(0.31),
                    c(0xfff2cb),
                    NO_SKIN,
                );
            }
        }
        for s in [-1., 1.] {
            rod(
                &mut self.paint,
                point(s * 3.28, 3.76, 0.),
                point(s * 3.28, 3.29, 0.),
                0.019 * k,
                GOLD,
            );
            self.lantern(point(s * 3.28, 2.91, 0.), k);
        }
    }

    fn rail(&mut self, a: Vec3, b: Vec3, n: u32) {
        let g = &mut self.paint;
        let dir = (b - a).normalize();
        for (height, color, r) in [
            (0.36, WOOD, 0.056),
            (0.62, VERMILION, 0.056),
            (0.92, WOOD, 0.087),
            (0.99, GOLD, 0.026),
        ] {
            let delta = Vec3::Y * height;
            rod(g, a + delta - dir * 0.09, b + delta + dir * 0.09, r, color);
        }
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            block(g, p + Vec3::Y * 0.55, vec3(0.157, 1.14, 0.157), VERMILION);
            block(g, p + Vec3::Y * 0.155, vec3(0.204, 0.31, 0.204), BLACK);
            block(g, p + Vec3::Y * 1.109, vec3(0.22, 0.092, 0.22), GOLD);
            block(g, p + Vec3::Y * 1.158, vec3(0.24, 0.04, 0.24), BLACK);
            oval(g, p + Vec3::Y * 1.23, vec3(0.071, 0.103, 0.071), TRIM);
        }
    }

    fn temple(&mut self, p: Vec3, k: f32, count: usize) {
        let g = &mut self.paint;
        let mut at = p;
        let mut scale = k;
        for _ in 0..count {
            let v = |x, y, z| at + vec3(x, y, z) * scale;
            block(g, v(0., 1.27, 0.), vec3(4.8, 2.75, 4.8) * scale, WOOD);
            block(g, v(0., 0.17, 0.), vec3(6.2, 0.35, 6.2) * scale, BLACK);
            for angle in 0..4 {
                let rot = Quat::from_rotation_y(angle as f32 * PI * 0.5);
                let wall = |x, y, z| at + rot * vec3(x, y, z) * scale;
                for j in -2..=2 {
                    let x = j as f32 * 1.04;
                    g.cuboid(
                        wall(x, 1.43, 2.428),
                        vec3(0.87, 1.64, 0.041) * scale,
                        rot,
                        c(0xffb066),
                        NO_SKIN,
                    );
                    for a in [-0.28, 0., 0.28] {
                        g.cuboid(
                            wall(x + a, 1.43, 2.463),
                            vec3(0.055, 1.66, 0.05) * scale,
                            rot,
                            c(DARK),
                            NO_SKIN,
                        );
                    }
                    for y in [0.86, 1.75, 1.993] {
                        g.cuboid(
                            wall(x, y, 2.464),
                            vec3(0.91, 0.057, 0.052) * scale,
                            rot,
                            c(DARK),
                            NO_SKIN,
                        );
                    }
                }
                for x in [-2.62, -1.55, -0.51, 0.51, 1.55, 2.62] {
                    rod(
                        g,
                        wall(x, 0., 2.6),
                        wall(x, 2.66, 2.6),
                        0.11 * scale,
                        VERMILION,
                    );
                }
                for (y, w, h, shade) in [
                    (0.76, 6.34, 0.11, WOOD),
                    (0.91, 6.53, 0.06, GOLD),
                    (2.36, 6.14, 0.28, WOOD),
                    (2.57, 7.46, 0.17, BRONZE),
                    (2.69, 7.82, 0.12, BLACK),
                ] {
                    g.cuboid(
                        wall(0., y, 2.887),
                        vec3(w, h, 0.29) * scale,
                        rot,
                        c(shade),
                        NO_SKIN,
                    );
                }
                // Curved tiled roof. Sweep from the eave to the upper floor.
                let roof = |s: f32, t: f32| {
                    let h = 2.69 + 1.25 * t.powf(1.85) + 0.755 * s.powi(4) * (1. - t).powi(2);
                    let width = 4.44 - 3.61 * t;
                    wall(s * width, h, width)
                };
                for x in 0..14 {
                    let u = x as f32 / 7. - 1.;
                    let w = u + 1. / 7.;
                    for j in 0..5 {
                        let t = j as f32 * 0.2;
                        let points = [roof(u, t), roof(w, t), roof(w, t + 0.2), roof(u, t + 0.2)];
                        g.quad(points, c(if x % 2 == 0 { JADE } else { 0x244151 }), NO_SKIN);
                        if x == 0 {
                            rod(g, points[0], points[3], 0.061 * scale, GOLD);
                        }
                        if j == 0 {
                            rod(g, points[0], points[1], 0.066 * scale, TRIM);
                        }
                    }
                }
            }
            at += Vec3::Y * 3.36 * scale;
            scale *= 0.82;
        }
        rod(g, at, at + Vec3::Y * scale * 3.7, scale * 0.087, BLACK);
        for j in 0..5 {
            let r = (0.55 - 0.08 * j as f32) * scale;
            oval(
                g,
                at + Vec3::Y * (0.88 + 0.52 * j as f32) * scale,
                vec3(r, 0.169 * scale, r),
                GOLD,
            );
        }
    }

    fn cherry(&mut self, p: Vec3, k: f32, rng: &mut VisualRandom, density: usize) {
        let color = 0x442233;
        let g = &mut self.paint;
        let inward = Vec3::X * (-p.x.signum());
        let root = p + Vec3::Y * 2.17 * k + inward * 0.35 * k;
        let top = root + (Vec3::Y * 1.5 - inward * 0.48) * k;
        trunk(g, p - Vec3::Y * 0.24, root, 0.55 * k, 0.29 * k, color);
        trunk(g, root, top, 0.32 * k, 0.21 * k, color);
        for i in 0..7 {
            let a = TAU * i as f32 / 7.;
            let dir = vec3(a.cos(), 0., a.sin());
            trunk(
                g,
                p + Vec3::Y * 0.57 * k,
                p + dir * 1.09 * k,
                0.23 * k,
                0.05 * k,
                color,
            );
        }
        for i in 0..11 {
            let a = (i as f32 * 2.4) + rng.range(-0.12, 0.17);
            let dir = vec3(a.cos(), 0., a.sin());
            let pivot = if i % 3 == 0 { root } else { top };
            let branch =
                pivot + (dir * rng.range(1.09, 1.87) + Vec3::Y * rng.range(0.68, 1.41)) * k;
            let tip = branch + (dir * rng.range(0.68, 1.61) + Vec3::Y * rng.range(0.1, 0.91)) * k;
            trunk(g, pivot, branch, 0.167 * k, 0.098 * k, color);
            trunk(g, branch, tip, 0.106 * k, 0.022 * k, color);
            for j in 0..density {
                let a = rng.range(0., TAU);
                let at = branch.lerp(tip, rng.unit())
                    + vec3(a.sin() * 0.62, rng.range(-0.32, 0.62), a.cos() * 0.6) * k;
                let q = Quat::from_rotation_y(a)
                    * Quat::from_rotation_x(rng.range(-1.2, 1.22))
                    * Quat::from_rotation_z(rng.range(-1., 1.));
                let r = k * (if j == 0 { 1.15 } else { rng.range(0.61, 1.22) });
                let right = q * Vec3::X * r;
                let up = q * Vec3::Y * r;
                let tint = if j % 4 == 0 {
                    0xffbfc1
                } else if i % 3 == 0 {
                    0xff95b4
                } else {
                    0xffe7ed
                };
                let corners = [
                    (at - right + up, Vec2::ZERO),
                    (at + right + up, Vec2::X),
                    (at + right - up, Vec2::ONE),
                    (at - right - up, Vec2::Y),
                ];
                let [a, b, c0, e] = corners.map(|(pos, uv)| {
                    self.leaves
                        .vertex(Vertex::new(pos, Vec3::Y, c(tint)).uv(uv))
                });
                self.leaves.face(a, c0, b);
                self.leaves.face(a, e, c0);
            }
        }
        for _ in 0..80 {
            let q = p
                + rng.direction2().x * Vec3::X * k * 2.8
                + Vec3::Z * rng.range(-1.8, 1.8)
                + Vec3::Y * 0.01;
            let a = rng.unit() * TAU;
            let n = vec3(a.sin(), 0., a.cos());
            let v = n.cross(Vec3::Y);
            let w = rng.range(0.02, 0.064);
            g.quad(
                [q - n * w, q + v * w * 0.5, q + n * w, q - v * w * 0.5],
                c(0xff8eaa),
                NO_SKIN,
            );
        }
    }

    fn island(&mut self, p: Vec3, r: f32, height: f32, rng: &mut VisualRandom) {
        let g = &mut self.paint;
        for j in 0..20 {
            let (s, c) = (TAU * j as f32 / 20.).sin_cos();
            let offset = vec3(s, 0., c) * rng.range(0.35, 0.86) * r;
            let high = p + offset - Vec3::Y * rng.range(0.1, 0.96);
            let low = p + offset * 0.6 - Vec3::Y * height * rng.range(0.55, 1.18);
            let w = rng.range(0.17, 0.46) * r;
            trunk(
                g,
                low,
                high,
                0.18 * w,
                w,
                [0x344251, 0x3f525a, 0x484858, 0x51606a][j % 4],
            );
            trunk(g, high, high + Vec3::Y * 0.21, w, w * 0.94, 0x407066);
        }
        trunk(g, p - Vec3::Y * 3., p, r * 0.78, r * 0.89, BAMBOO);
    }

    fn upload(self, commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &Paints) {
        for (batch, material) in [
            (self.paint, &materials.paint),
            (self.stone, &materials.stone),
            (self.glow, &materials.glow),
            (self.leaves, &materials.leaves),
        ] {
            if batch.is_empty() {
                continue;
            }
            let mesh = meshes.add(batch.bake(None).expect("environment mesh validation"));
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material.clone())));
        }
    }
}
struct Paints {
    paint: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    leaves: Handle<StandardMaterial>,
}

fn sky_mesh() -> Mesh {
    let mut g = Geometry::default();
    // Repeated half domes avoid severe horizontal stretching at the horizon.
    for j in 0..2 {
        for row in 0..=32 {
            let v = row as f32 / 32.;
            let pitch = (0.5 - v) * PI;
            for col in 0..=80 {
                let u = col as f32 / 80.;
                let a = (u - 0.5 + j as f32) * PI;
                let point = vec3(pitch.cos() * a.sin(), pitch.sin(), -a.cos() * pitch.cos());
                let k = g.vertex(
                    Vertex::new(point * 172., -point.normalize(), Color::WHITE)
                        .uv(vec2(u, (0.515 - pitch / 1.18).clamp(0.002, 0.998))),
                );
                if col > 0 && row > 0 {
                    g.face(k - 82, k - 81, k);
                    g.face(k - 82, k, k - 1);
                }
            }
        }
    }
    g.bake(None).expect("sky sphere")
}
pub fn setup(
    mut commands: Commands,
    session: Res<Session<SceneRunner<Quest>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    bank: Option<Res<rnkit_game::assets::ImageBank>>,
) {
    let q = &session.game.scene;
    let budget = q.tier.budget();
    let mut load = |tex: Texture| {
        if let Some(item) = bank.as_ref().and_then(|b| b.get(tex.key)) {
            return item.handle().clone();
        }
        images.add(tex.decode(true).expect("embedded art"))
    };
    let sky = materials.add(StandardMaterial {
        base_color_texture: Some(load(SKY)),
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(sky_mesh())),
        MeshMaterial3d(sky),
        NotShadowCaster,
        NotShadowReceiver,
    ));
    let paint = Paints {
        paint: materials.add(StandardMaterial {
            perceptual_roughness: 0.78,
            metallic: 0.038,
            ..default()
        }),
        stone: materials.add(StandardMaterial {
            base_color_texture: Some(load(STONE)),
            perceptual_roughness: 0.68,
            reflectance: 0.41,
            ..default()
        }),
        glow: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(7.7, 2.18, 0.33),
            ..default()
        }),
        leaves: materials.add(StandardMaterial {
            base_color_texture: Some(load(SAKURA)),
            alpha_mode: AlphaMode::Mask(0.46),
            perceptual_roughness: 0.96,
            cull_mode: None,
            double_sided: false,
            ..default()
        }),
    };
    let mut rng = VisualRandom::new(2871);
    for floor in &q.court.floors {
        let mut chunk = Scenery::default();
        chunk.floor(floor, &mut rng);
        chunk.upload(&mut commands, &mut meshes, &paint);
    }
    for (z, y, k) in ARCHES {
        let mut chunk = Scenery::default();
        chunk.arch(vec3(0., y, z), k);
        chunk.upload(&mut commands, &mut meshes, &paint);
    }
    for (x, y, z, k) in TREES {
        let mut chunk = Scenery::default();
        let density = if budget.cascades > 1 { 14 } else { 8 };
        chunk.cherry(vec3(x, y, z), k, &mut rng, density);
        chunk.upload(&mut commands, &mut meshes, &paint);
    }
    for sign in [-1., 1.] {
        let mut posts = Scenery::default();
        for (x, z0, z1, y0, y1, n) in [
            (3.17, 10., 5., 0., 0., 4),
            (3.52, -5., -12., 0., 2., 6),
            (4.03, -14., -18., 2.15, 3.75, 4),
            (8.99, 18.8, 10., 0., 0., 6),
            (9.88, 5., -5., 0., 0., 7),
            (9.9, -18., -32., 3.6, 3.6, 9),
        ] {
            posts.rail(vec3(x * sign, y0, z0), vec3(x * sign, y1, z1), n);
        }
        for (x, z, y) in [
            (3.16, 8., 0.),
            (3.16, 5., 0.),
            (3.5, -11., 1.71),
            (4., -15., 2.6),
            (6.2, -24., 3.6),
        ] {
            let p = vec3(x * sign, y, z);
            rod(&mut posts.paint, p, p + Vec3::Y * 1.59, 0.081, BLACK);
            posts.lantern(p + Vec3::Y * 1.91, 0.86);
        }
        posts.upload(&mut commands, &mut meshes, &paint);
    }

    // Distant landmarks share the stone and timber palettes of the playable court.
    for (p, k, n) in [
        (vec3(0., 4., -42.), 2., 4),
        (vec3(-22., 0., -13.), 1.25, 4),
        (vec3(20., 2., -6.), 1.02, 3),
        (vec3(21., -1., -27.), 1., 3),
        (vec3(-20., -2., 15.), 1.1, 3),
        (vec3(0., -3., 35.), 1.9, 4),
    ] {
        let mut chunk = Scenery::default();
        chunk.island(p, 5.6 * k, 20., &mut rng);
        chunk.temple(p, k, n);
        chunk.upload(&mut commands, &mut meshes, &paint);
    }
    for (p, r) in [
        (vec3(0., -1.1, 14.), 6.5),
        (vec3(0., -1.05, 0.), 7.4),
        (vec3(0., 2.57, -25.), 8.1),
    ] {
        let mut chunk = Scenery::default();
        chunk.island(p, r, 27., &mut rng);
        chunk.upload(&mut commands, &mut meshes, &paint);
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.87, 0.94, 1.),
        brightness: 425.,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap {
        size: budget.shadow_map.max(1) as usize,
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 13_000.,
            color: c(0xffebca),
            shadow_maps_enabled: budget.shadow_map != 0,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: budget.cascades.max(1) as usize,
            first_cascade_far_bound: 9.,
            maximum_distance: 40.,
            ..default()
        }
        .build(),
        Transform::from_xyz(13., 18., -7.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn pools(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut water: ResMut<Assets<rnkit_game::model::Water>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let surface = water.add(rnkit_game::model::Water::default());
    let stone = materials.add(StandardMaterial {
        perceptual_roughness: 0.82,
        ..default()
    });
    let mut rng = VisualRandom::new(6802);
    for (z, d, w, inner) in [(7.5, 5.08, 9., 3.09), (-8.5, 7.09, 8., 3.28)] {
        let channel = meshes.add(Plane3d::default().mesh().size(w - inner, d));
        for sign in [-1., 1.] {
            let center = vec3(sign * (inner + w) * 0.5, -0.23, z);
            commands.spawn((
                Mesh3d(channel.clone()),
                MeshMaterial3d(surface.clone()),
                NotShadowCaster,
                NotShadowReceiver,
                Transform::from_translation(center),
            ));
            let mut edges = Geometry::default();
            let rim = vec3(sign * w, -0.25, z);
            block(
                &mut edges,
                rim - Vec3::Y * 0.21,
                vec3(0.41, 0.72, d),
                0x344851,
            );
            block(
                &mut edges,
                rim + Vec3::Y * 0.18,
                vec3(0.52, 0.21, d),
                0x9b9e89,
            );
            block(
                &mut edges,
                center - Vec3::Y * 0.39,
                vec3(w - inner, 0.29, d),
                0x273847,
            );
            for i in 0..19 {
                let p = rim - Vec3::X * (0.5 + rng.unit()) * sign
                    + Vec3::Z * rng.range(-0.44 * d, 0.44 * d);
                let r = rng.range(0.097, 0.379);
                oval(
                    &mut edges,
                    p,
                    vec3(r, r * 0.67, r * 1.26),
                    [0x34424c, 0x43624c, 0x943e39, 0x567261][i % 4],
                );
                for _ in 0..6 {
                    let stalk = p + Vec3::Y * r * 0.44 + rng.direction3() * 0.12;
                    trunk(
                        &mut edges,
                        stalk,
                        stalk + Vec3::Y * rng.range(0.18, 0.58) + rng.direction3() * 0.17,
                        0.017,
                        0.001,
                        0x92af52,
                    );
                }
            }
            for i in 0..16 {
                let p = center
                    + vec3(
                        rng.range(-1.63, 1.63),
                        0.017,
                        rng.range(-d * 0.36, d * 0.36),
                    );
                let r = rng.range(0.098, 0.327);
                oval(&mut edges, p, vec3(r, 0.017, 0.89 * r), 0x347d58);
                if i % 3 == 0 {
                    for a in 0..7 {
                        let (s, c) = (TAU * a as f32 / 7.).sin_cos();
                        let dir = vec3(c, 0.92, s);
                        edges.ellipsoid(
                            p + dir * 0.072,
                            vec3(0.058, 0.11, 0.051),
                            Quat::from_rotation_arc(Vec3::Y, dir.normalize()),
                            7,
                            Color::srgb(1., 0.56, 0.72),
                            NO_SKIN,
                        );
                    }
                    oval(&mut edges, p + Vec3::Y * 0.13, Vec3::splat(0.061), TRIM);
                }
            }
            commands.spawn((
                Mesh3d(meshes.add(edges.bake(None).unwrap())),
                MeshMaterial3d(stone.clone()),
            ));
        }
    }
}
