//! Original vertex-painted guardians. Positions in metres, Y up and -Z forward.
use crate::quest::{Fighter, Quest};
use rnkit_game::{
    SceneRunner, Session,
    bevy::{ecs as bevy_ecs, mesh::skinning::SkinnedMeshInverseBindposes, prelude::*},
    host::Stage,
    model::{BindPose, Bone, Geometry, Influence, Rig, Skeleton, Vertex},
};
use std::f32::consts::{PI, TAU};
type State = Session<SceneRunner<Quest>>;

const HIPS: u16 = 0;
const WAIST: u16 = 1;
const CHEST: u16 = 2;
const HEAD: u16 = 3;
const L_ARM: u16 = 4;
const R_ARM: u16 = 7;
const L_THIGH: u16 = 10;
const R_THIGH: u16 = 13;
const HAIR: u16 = 16;
const RIBBON: u16 = 18;
const COUNT: usize = 22;
const BONES: [(&str, Option<usize>, Vec3); COUNT] = [
    ("hips", None, vec3(0., 0.89, 0.)),
    ("waist", Some(0), vec3(0., 1.02, 0.)),
    ("chest", Some(1), vec3(0., 1.23, 0.)),
    ("mask", Some(2), vec3(0., 1.49, 0.)),
    ("left-arm", Some(2), vec3(-0.215, 1.37, 0.)),
    ("left-elbow", Some(4), vec3(-0.275, 1.11, 0.03)),
    ("left-palm", Some(5), vec3(-0.315, 0.89, -0.08)),
    ("right-arm", Some(2), vec3(0.215, 1.37, 0.)),
    ("right-elbow", Some(7), vec3(0.275, 1.11, 0.03)),
    ("right-palm", Some(8), vec3(0.315, 0.89, -0.08)),
    ("left-hip", Some(0), vec3(-0.102, 0.91, 0.)),
    ("left-knee", Some(10), vec3(-0.113, 0.50, -0.03)),
    ("left-ankle", Some(11), vec3(-0.122, 0.12, 0.)),
    ("right-hip", Some(0), vec3(0.102, 0.91, 0.)),
    ("right-knee", Some(13), vec3(0.113, 0.50, -0.03)),
    ("right-ankle", Some(14), vec3(0.122, 0.12, 0.)),
    ("ponytail", Some(3), vec3(0., 1.76, 0.12)),
    ("ponytail-tip", Some(16), vec3(-0.04, 1.65, 0.29)),
    ("ribbon", Some(2), vec3(-0.09, 1.43, 0.14)),
    ("ribbon-1", Some(18), vec3(-0.19, 1.36, 0.36)),
    ("ribbon-2", Some(19), vec3(-0.28, 1.28, 0.61)),
    ("ribbon-3", Some(20), vec3(-0.38, 1.27, 0.83)),
];
fn joint(i: u16) -> Vec3 {
    BONES[i as usize].2
}
fn rest(i: usize) -> Vec3 {
    let (_, parent, p) = BONES[i];
    p - parent.map_or(Vec3::ZERO, |idx| BONES[idx].2)
}
fn skeleton() -> Skeleton {
    Skeleton::new(
        BONES
            .iter()
            .enumerate()
            .map(|(i, &(name, parent, _))| Bone::new(name, parent, rest(i)))
            .collect(),
    )
    .unwrap()
}
fn c(color: u32) -> Color {
    Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8)
}
const INK: u32 = 0x121629;
const LEATHER: u32 = 0x492633;
const GOLD: u32 = 0xe6aa4b;
const LIGHT: u32 = 0xffdf97;
const JADE: u32 = 0x32cecc;
const HAIR_WHITE: u32 = 0xe9dfdf;

#[derive(Default)]
struct Suit {
    surface: Geometry,
    magic: Geometry,
    joint: u16,
}
impl Suit {
    fn set(&mut self, i: u16) {
        self.joint = i;
    }
    fn ball(&mut self, p: Vec3, r: Vec3, color: u32, rot: Quat) {
        self.surface
            .ellipsoid(p, r, rot, 12, c(color), Influence::rigid(self.joint));
    }
    fn piece(&mut self, p: Vec3, size: Vec3, rot: Quat, color: u32) {
        self.surface
            .cuboid(p, size, rot, c(color), Influence::rigid(self.joint));
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, color: u32) {
        self.surface
            .tapered([a, b], [r, s], 10, c(color), Influence::rigid(self.joint));
    }
    fn gem(&mut self, p: Vec3, r: Vec3) {
        self.magic.ellipsoid(
            p,
            r,
            Quat::IDENTITY,
            9,
            Color::WHITE,
            Influence::rigid(self.joint),
        );
    }
    fn trim(&mut self, a: Vec3, b: Vec3, r: f32, color: u32) {
        self.tube(a, b, r, r, color);
    }

    fn armor(&mut self, enemy: bool) {
        let outer = if enemy { 0x4e425d } else { 0x263354 };
        let fabric = if enemy { 0x71294b } else { 0xb52734 };
        let trim = if enemy { 0xb57c4c } else { GOLD };
        let id = Quat::IDENTITY;
        self.set(HIPS);
        self.ball(vec3(0., 0.926, 0.), vec3(0.195, 0.154, 0.142), INK, id);
        self.set(WAIST);
        self.ball(vec3(0., 1.091, 0.), vec3(0.155, 0.212, 0.123), INK, id);
        for i in 0..5 {
            let k = i as f32;
            self.ball(
                vec3(0., 1.075 + k * 0.039, 0.),
                vec3(0.164 + k * 0.009, 0.052, 0.135 + k * 0.005),
                if i == 0 { trim } else { outer },
                id,
            );
        }
        self.set(CHEST);
        self.ball(vec3(0., 1.292, 0.), vec3(0.211, 0.181, 0.145), outer, id);
        self.tube(vec3(0., 1.30, 0.), vec3(0., 1.56, 0.), 0.084, 0.071, INK);
        for side in [-1., 1.] {
            self.trim(
                vec3(0., 1.13, 0.139 * side),
                vec3(0.18, 1.40, 0.078 * side),
                0.025,
                LEATHER,
            );
            self.trim(
                vec3(0., 1.13, 0.153 * side),
                vec3(0.18, 1.40, 0.089 * side),
                0.008,
                trim,
            );
            self.trim(
                vec3(0., 1.13, 0.139 * side),
                vec3(-0.18, 1.40, 0.078 * side),
                0.025,
                LEATHER,
            );
            self.trim(
                vec3(0., 1.13, 0.153 * side),
                vec3(-0.18, 1.40, 0.089 * side),
                0.008,
                trim,
            );
            self.ball(
                vec3(0., 1.281, 0.148 * side),
                vec3(0.081, 0.092, 0.026),
                trim,
                id,
            );
            self.ball(
                vec3(0., 1.281, 0.16 * side),
                vec3(0.066, 0.075, 0.025),
                INK,
                id,
            );
            for i in 0..6 {
                let (sin, cos) = (i as f32 * TAU / 6.).sin_cos();
                let p = vec3(0.037 * cos, 1.281 + 0.043 * sin, 0.183 * side);
                self.ball(
                    p,
                    vec3(0.022, 0.013, 0.01),
                    LIGHT,
                    Quat::from_rotation_z(i as f32 * TAU / 6.),
                );
            }
            self.gem(vec3(0., 1.281, 0.187 * side), Vec3::splat(0.021));
        }
        self.set(HIPS);
        for y in [0.929, 0.976, 1.013] {
            self.ball(
                vec3(0., y, 0.),
                vec3(0.193, 0.051, 0.149),
                if y < 0.94 { trim } else { fabric },
                id,
            );
        }
        for side in [-1., 1.] {
            self.piece(
                vec3(0., 0.975, side * 0.145),
                vec3(0.082, 0.082, 0.031),
                Quat::from_rotation_z(PI / 4.),
                trim,
            );
            self.gem(vec3(0., 0.975, side * 0.168), vec3(0.028, 0.029, 0.011));
        }
        self.set(CHEST);
        for i in 0..3 {
            self.ball(
                vec3(0., 1.422 + 0.027 * i as f32, 0.),
                vec3(0.169, 0.061, 0.148),
                fabric,
                Quat::from_rotation_z(0.124 * i as f32 - 0.14),
            );
        }
    }

    fn limbs(&mut self, enemy: bool) {
        let id = Quat::IDENTITY;
        let armor = if enemy { 0x423444 } else { 0x24344d };
        let trim = if enemy { 0xb9763b } else { GOLD };
        let silk = if enemy { 0x602a49 } else { 0x273451 };
        for (s, arm, leg) in [(-1., L_ARM, L_THIGH), (1., R_ARM, R_THIGH)] {
            let (shoulder, elbow, palm) = (joint(arm), joint(arm + 1), joint(arm + 2));
            self.set(arm);
            self.tube(shoulder, elbow, 0.078, 0.065, INK);
            self.ball(shoulder, vec3(0.113, 0.105, 0.117), trim, id);
            for i in 0..4 {
                let t = i as f32 / 4.;
                let p = shoulder + vec3(s * (0.03 + 0.04 * t), 0.024 - 0.19 * t, 0.);
                let rot = Quat::from_rotation_z(0.28 * s);
                self.ball(
                    p,
                    vec3(0.11, 0.065, 0.138),
                    if i == 0 { trim } else { armor },
                    rot,
                );
                self.ball(p - Vec3::Y * 0.025, vec3(0.113, 0.041, 0.142), trim, rot);
            }
            self.ball(
                shoulder + vec3(s * 0.138, 0.045, 0.),
                vec3(0.021, 0.035, 0.035),
                LIGHT,
                id,
            );
            if enemy {
                let a = shoulder + vec3(0.09 * s, 0.054, 0.);
                self.tube(a, a + vec3(0.095 * s, 0.17, 0.), 0.061, 0.003, trim);
            }
            self.set(arm + 1);
            self.ball(elbow, Vec3::splat(0.07), INK, id);
            self.tube(elbow, palm, 0.078, 0.051, LEATHER);
            for k in 0..5 {
                let t = k as f32 * 0.177;
                let radius = 0.078 - t * 0.023;
                let a = elbow.lerp(palm, t);
                let b = elbow.lerp(palm, t + 0.14);
                self.tube(
                    a,
                    b,
                    radius + 0.004,
                    radius,
                    if k == 0 || k == 4 { trim } else { armor },
                );
            }
            self.set(arm + 2);
            self.ball(palm, vec3(0.062, 0.071, 0.069), INK, id);
            self.ball(
                palm + vec3(s * 0.043, 0.026, 0.),
                vec3(0.022, 0.054, 0.056),
                trim,
                id,
            );
            let (hip, knee, foot) = (joint(leg), joint(leg + 1), joint(leg + 2));
            self.set(leg);
            self.tube(hip, knee, 0.107, 0.078, INK);
            self.ball(hip.lerp(knee, 0.46), vec3(0.121, 0.194, 0.119), silk, id);
            // Layered side guards attached to each thigh.
            for j in 0..5 {
                let k = j as f32;
                let a = hip + vec3(s * (0.08 + k * 0.016), -0.05 * k, -0.003);
                let rot = Quat::from_rotation_z(s * 0.185);
                self.piece(a, vec3(0.048, 0.07, 0.247 + k * 0.019), rot, armor);
                self.piece(
                    a - Vec3::Y * 0.028,
                    vec3(0.051, 0.014, 0.254 + k * 0.019),
                    rot,
                    trim,
                );
            }
            self.set(leg + 1);
            self.tube(knee, foot, 0.087, 0.06, LEATHER);
            self.ball(knee, vec3(0.087, 0.07, 0.09), INK, id);
            self.ball(knee - Vec3::Z * 0.05, Vec3::splat(0.076), trim, id);
            for i in 0..7 {
                let t = i as f32 / 8.;
                self.tube(
                    knee.lerp(foot, t),
                    knee.lerp(foot, t + 0.12),
                    0.094 - t * 0.026,
                    0.091 - t * 0.026,
                    if i % 3 == 0 { trim } else { armor },
                );
            }
            self.set(leg + 2);
            let boot = foot + vec3(0., -0.044, -0.043);
            self.ball(boot, vec3(0.082, 0.077, 0.156), INK, id);
            self.piece(
                boot - Vec3::Y * 0.053,
                vec3(0.142, 0.042, 0.258),
                id,
                LEATHER,
            );
            self.ball(
                boot + vec3(0., 0., -0.106),
                vec3(0.073, 0.061, 0.067),
                trim,
                id,
            );
        }
    }

    fn mask(&mut self, enemy: bool) {
        let id = Quat::IDENTITY;
        self.set(HEAD);
        let p = vec3(0., 1.628, -0.017);
        let mane = if enemy { 0x3c3544 } else { HAIR_WHITE };
        let base = if enemy { 0x352736 } else { 0xffefd5 };
        let stripe = if enemy { GOLD } else { 0xc52837 };
        self.ball(p, vec3(0.14, 0.16, 0.131), base, id);
        self.ball(
            p + vec3(0., 0.056, 0.062),
            vec3(0.158, 0.146, 0.16),
            mane,
            id,
        );
        for i in 0..13 {
            let a = (i as f32 / 12. - 0.5) * PI * 1.37;
            let (s, c) = a.sin_cos();
            let top = vec3(s * 0.124, 1.731, 0.038 + c * 0.125);
            let end = vec3(s * 0.148, 1.486 + (i % 3) as f32 * 0.027, 0.038 + c * 0.146);
            self.tube(
                top,
                end,
                0.049,
                0.003,
                if i % 3 == 0 && !enemy { 0xc4bdcc } else { mane },
            );
        }
        self.ball(p - Vec3::Z * 0.101, vec3(0.128, 0.131, 0.061), base, id);
        self.ball(
            p + vec3(0., -0.051, -0.14),
            vec3(0.056, 0.06, 0.054),
            base,
            id,
        );
        self.ball(
            p + vec3(0., -0.057, -0.192),
            vec3(0.019, 0.011, 0.008),
            INK,
            id,
        );
        for s in [-1., 1.] {
            let rot = Quat::from_rotation_z(s * 0.32);
            self.ball(
                p + vec3(0.06 * s, 0.009, -0.151),
                vec3(0.054, 0.021, 0.014),
                INK,
                rot,
            );
            self.gem(
                p + vec3(0.062 * s, 0.008, -0.164),
                vec3(0.029, 0.009, 0.008),
            );
            for i in 0..2 {
                self.ball(
                    p + vec3(0.08 * s, -0.037 - i as f32 * 0.025, -0.141),
                    vec3(0.034, 0.006, 0.011),
                    stripe,
                    rot,
                );
            }
            let root = p + vec3(s * 0.096, 0.098, -0.071);
            let point = root + vec3(s * 0.07, if enemy { 0.235 } else { 0.124 }, 0.025);
            self.tube(root, point, 0.065, 0.004, if enemy { GOLD } else { base });
            if !enemy {
                self.tube(
                    root - Vec3::Z * 0.038,
                    point - vec3(0., 0.034, 0.028),
                    0.031,
                    0.003,
                    stripe,
                );
            }
            self.trim(
                p + vec3(0., 0.06, -0.159),
                p + vec3(0.094 * s, 0.091, -0.119),
                0.011,
                stripe,
            );
        }
        self.piece(
            p + vec3(0., 0.074, -0.163),
            Vec3::splat(0.044),
            Quat::from_rotation_z(PI / 4.),
            GOLD,
        );
        self.gem(p + vec3(0., 0.074, -0.192), Vec3::splat(0.014));
        if !enemy {
            self.ball(joint(HAIR), Vec3::splat(0.092), 0xb8262d, id);
            self.trim(
                vec3(-0.147, 1.773, 0.119),
                vec3(0.147, 1.773, 0.119),
                0.012,
                GOLD,
            );
            self.set(HAIR);
            let rot = Quat::from_rotation_x(0.19);
            self.ball(vec3(0., 1.772, 0.222), vec3(0.129, 0.122, 0.143), mane, rot);
            for i in 0..9 {
                let (s, c) = (i as f32 * TAU / 9.).sin_cos();
                let a = vec3(0.091 * s, 1.76 + 0.067 * c, 0.219);
                let b = joint(HAIR + 1) + vec3(0.096 * s, 0., 0.061 * c);
                self.set(HAIR);
                self.tube(a, b, 0.044, 0.035, mane);
                self.set(HAIR + 1);
                self.tube(
                    b,
                    b + vec3(-0.063 + 0.03 * s, -0.127 - c * 0.045, 0.082),
                    0.036,
                    0.002,
                    if i % 3 == 0 { 0xfff8e5 } else { mane },
                );
            }
        }
    }
    fn weapon(&mut self, enemy: bool) {
        self.set(R_ARM + 2);
        let start = joint(self.joint);
        let d = if enemy {
            vec3(0.55, 0.12, -0.8)
        } else {
            vec3(0.78, -0.37, 0.67)
        };
        let guard = start + d * 0.19;
        self.trim(start - d * 0.164, guard, 0.026, INK);
        self.trim(start - d * 0.19, start - d * 0.145, 0.036, GOLD);
        self.trim(guard - d * 0.017, guard + d * 0.027, 0.109, GOLD);
        self.gem(guard - d * 0.033, Vec3::splat(0.04));
        for i in 0..10 {
            let t = i as f32 * 0.1;
            let at = |v: f32| guard + d * v + Vec3::Y * (v * v * 0.135);
            let a = at(t);
            let b = at(t + 0.1);
            let r = if enemy { 0.061 } else { 0.035 };
            self.tube(
                a,
                b,
                r,
                if i == 9 { 0.001 } else { r },
                if enemy { 0x955343 } else { JADE },
            );
            let edge = Vec3::Y * r * 0.91;
            self.magic.tapered(
                [a + edge, b + edge],
                [0.014, 0.014],
                5,
                Color::WHITE,
                Influence::rigid(self.joint),
            );
        }
    }

    fn ribbon(&mut self) {
        // The scarf uses continuous weights across the four pivots. Two
        // opposite faces let it twist without disappearing behind the hero.
        for side in [-1., 1.] {
            for i in 0..=20 {
                let n = i / 5;
                let local = (i % 5) as f32 * 0.2;
                let a = RIBBON + n.min(3) as u16;
                let b = (a + 1).min(RIBBON + 3);
                let end = joint(RIBBON + 3) + vec3(-0.15, -0.12, 0.22);
                let p = if i == 20 {
                    end
                } else {
                    joint(a).lerp(if a == b { end } else { joint(b) }, local)
                };
                let skin = Influence::between(a, b, local);
                for j in 0..4 {
                    let f = [-1., -0.86, 0.86, 1.][j];
                    let offset = vec3(0.075 * f, -0.038 * f, 0.019 * f);
                    let normal = side * vec3(0.56, 0.76, 0.33).normalize();
                    let color = if j == 0 || j == 3 { GOLD } else { 0xe22435 };
                    let k = self.surface.vertex(
                        Vertex::new(p + offset + normal * 0.001, normal, c(color)).skin(skin),
                    );
                    if i > 0 && j > 0 {
                        if side > 0. {
                            self.surface.face(k - 5, k - 1, k);
                            self.surface.face(k - 5, k, k - 4);
                        } else {
                            self.surface.face(k - 5, k, k - 1);
                            self.surface.face(k - 5, k - 4, k);
                        }
                    }
                }
            }
        }
    }
    fn build(enemy: bool) -> Self {
        let mut suit = Self::default();
        suit.armor(enemy);
        suit.limbs(enemy);
        suit.mask(enemy);
        suit.weapon(enemy);
        if !enemy {
            suit.ribbon();
        }
        suit
    }
}

use rnkit_game::animation::Spring;
#[derive(Component)]
struct Puppet {
    id: usize,
    rig: Rig,
    scale: f32,
    material: Handle<StandardMaterial>,
    hair: Spring,
    cloth: [Spring; 4],
}
fn spawn(
    mut commands: Commands,
    state: Res<State>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut poses: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let q = &state.game.scene;
    let bind: BindPose = skeleton().upload(&mut poses);
    let skins = [false, true].map(|enemy| {
        let suit = Suit::build(enemy);
        let mesh = meshes.add(suit.surface.bake(Some(COUNT)).expect("character vertices"));
        let fx = meshes.add(suit.magic.bake(Some(COUNT)).expect("equipment vertices"));
        let glow = materials.add(StandardMaterial {
            base_color: if enemy { c(0xff6d16) } else { c(0xb9ffff) },
            emissive: if enemy {
                LinearRgba::rgb(7.5, 0.82, 0.12)
            } else {
                LinearRgba::rgb(0.48, 6., 6.4)
            },
            ..default()
        });
        (mesh, fx, glow)
    });
    for id in 0..=q.enemies.len() {
        let f = q.actor(id);
        let boss = id == q.enemies.len();
        let scale = if boss {
            1.68
        } else if id > 0 {
            1.07
        } else {
            1.
        };
        let material = materials.add(StandardMaterial {
            base_color: if boss { c(0xffb89b) } else { Color::WHITE },
            perceptual_roughness: 0.57,
            metallic: 0.12,
            ..default()
        });
        let rig = bind.spawn(
            &mut commands,
            Transform::from_translation(f.position())
                .with_scale(Vec3::splat(scale))
                .with_rotation(Quat::from_rotation_y(f.yaw)),
        );
        let (body, fx, glow) = &skins[usize::from(id > 0)];
        rig.attach(&mut commands, body.clone(), material.clone());
        rig.attach(&mut commands, fx.clone(), glow.clone());
        commands.entity(rig.root).insert(Puppet {
            id,
            rig,
            scale,
            material,
            hair: Spring::default(),
            cloth: Default::default(),
        });
    }
}

fn pose(f: &Fighter, puppet: &mut Puppet, t: f32, dt: f32) -> [Quat; COUNT] {
    let mut rot = [Quat::IDENTITY; COUNT];
    let rx = Quat::from_rotation_x;
    let ry = Quat::from_rotation_y;
    let rz = Quat::from_rotation_z;
    let enemy = puppet.id > 0;
    let run = (f.speed / if enemy { 2.6 } else { 5.8 }).clamp(0., 1.);
    let breath = (t * 2.62).sin();
    let wave = f.phase.sin() * run;
    let flight = if f.motor.grounded { 0. } else { 1. };
    let roll = if f.dodge > 0 {
        (13 - f.dodge) as f32 / 13.
    } else {
        0.
    };
    let strike = (f.attack as f32 / 22.).min(1.);
    let slash = if strike < 0.25 {
        strike * 4.
    } else {
        (1. - (strike - 0.25) / 0.75).powi(2)
    };
    let sweep = (((strike - 0.15) * 2.6).clamp(0., 1.) * PI).sin();
    let twist = (strike * TAU).sin() * 0.96;
    let hit = f.flash as f32 / 10.;
    let roll_curl = (roll * PI).sin();
    rot[HIPS as usize] = rx(-roll * TAU) * ry(wave * 0.16);
    rot[WAIST as usize] =
        rx(-run * 0.19 - 0.32 * roll_curl + hit * 0.18 - f.charge * 0.22 + breath * 0.028);
    rot[CHEST as usize] = ry(-0.29 * wave - twist + f.charge * 0.62) * rx(-0.18 * sweep);
    rot[HEAD as usize] =
        rx(0.1 * run + 0.07 * flight - 0.025 * breath) * ry(0.19 * wave + 0.4 * twist);
    for (side, leg, arm) in [(-1., L_THIGH, L_ARM), (1., R_THIGH, R_ARM)] {
        let swing = wave * side;
        let knee = (0.36 + 0.30 * (1. - (f.phase + 0.9).sin() * side)) * run;
        rot[leg as usize] =
            rx(swing * 0.86 + 0.44 * knee + flight * (0.69 + 0.45 * side) + roll_curl * 0.96)
                * rz(0.075 * side);
        rot[leg as usize + 1] = rx(-knee * 1.23 - flight * 0.82 - roll_curl * 0.61);
        rot[leg as usize + 2] = rx(knee * 0.28 - 0.18 * swing);
        let armed = side > 0.;
        let lift = if armed {
            slash * 1.35 + sweep * 0.66 + f.charge * 1.16
        } else {
            -slash * 0.42
        };
        rot[arm as usize] = rx(-0.62 * swing + lift + 0.175 * hit)
            * rz(side * (0.095 + 0.06 * breath + flight * 0.30 + slash * 0.65));
        rot[arm as usize + 1] = rx(0.145 + run * 0.79 + sweep * 0.3 + roll_curl * 0.49);
        if armed {
            rot[arm as usize + 2] = ry(if enemy {
                sweep * 1.49
            } else {
                0.28 + 1.83 * sweep
            }) * rz(slash * 0.94);
        }
    }
    let sway = puppet.hair.follow(
        vec3(
            run * 0.78 + 0.24 * flight,
            0.12 * (t * 3.).sin() - twist,
            0.14 * wave,
        ),
        3.4,
        dt,
    );
    rot[HAIR as usize] = rx(-sway.x) * ry(sway.y);
    rot[HAIR as usize + 1] = rx(-0.55 * sway.x) * rz(sway.z);
    for i in 0..4 {
        let k = i as f32;
        let x = 0.13 * (t * 4. - k).sin() + 0.32 * (1. - run) - 0.1 * flight;
        let y = 0.17 * (t * 3.4 - k * 0.9).cos() + 0.22 * twist;
        let v = puppet.cloth[i].follow(vec3(x, y, 0.), 3.6 - k * 0.48, dt);
        rot[RIBBON as usize + i] = rx(v.x) * ry(v.y);
    }
    rot
}

fn animate(
    state: Res<State>,
    time: Res<Time<Real>>,
    mut actors: Query<&mut Puppet>,
    mut transforms: Query<&mut Transform>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let q = &state.game.scene;
    let alpha = crate::stage::alpha(q, state.display_alpha());
    let t = (q.ticks as f32 + alpha) / 60.;
    let dt = if q.pause {
        0.
    } else {
        time.delta_secs().min(0.08)
    };
    for mut actor in &mut actors {
        let f = q.actor(actor.id);
        let visible = (1. - f.down as f32 / 36.).clamp(0.0001, 1.);
        let rots = pose(f, &mut actor, t, dt);
        if let Ok(mut root) = transforms.get_mut(actor.rig.root) {
            root.translation = f.previous.lerp(f.position(), alpha);
            root.rotation = Quat::from_rotation_y(f.old_yaw + (f.yaw - f.old_yaw) * alpha);
            root.scale = Vec3::splat(actor.scale * visible);
            if visible <= 0.0001 {
                root.translation.y -= 20.;
            }
        }
        if visible <= 0.0001 {
            continue;
        }
        let run = (f.speed * 0.2).min(1.);
        for (i, &entity) in actor.rig.joints.iter().enumerate() {
            if let Ok(mut tr) = transforms.get_mut(entity) {
                tr.rotation = rots[i];
                if i == 0 {
                    tr.translation.y =
                        rest(0).y + 0.031 * (f.phase * 2.).sin() * run + 0.006 * (t * 2.62).sin()
                            - 0.12 * f.charge;
                }
            }
        }
        let glow = if f.flash > 0 {
            LinearRgba::rgb(1.8, 0.64, 0.34) * (f.flash as f32 / 9.)
        } else if f.charge > 0. {
            LinearRgba::rgb(1.4, 0.07, 0.012) * f.charge
        } else {
            LinearRgba::BLACK
        };
        if materials
            .get(&actor.material)
            .is_some_and(|m| m.emissive != glow)
            && let Some(mut m) = materials.get_mut(&actor.material)
        {
            m.emissive = glow;
        }
    }
}

pub fn install(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, animate.in_set(Stage::Present));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted_costume_and_weapon_have_complete_skin_data() {
        let bones = skeleton();
        assert_eq!(bones.joint("right-palm"), Some(9));
        for enemy in [true, false] {
            let suit = Suit::build(enemy);
            assert!(suit.surface.triangle_count() > 2500);
            assert!(suit.surface.bake(Some(COUNT)).is_ok());
            assert!(suit.magic.bake(Some(COUNT)).is_ok());
        }
    }
}
