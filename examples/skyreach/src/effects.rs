//! Combat telegraphs and petals. Effects read the simulation, never advance it.
use crate::{
    quest::{Goal, Quest},
    stage::alpha,
    world::GATE,
};
use rnkit_game::{
    SceneRunner, Session,
    bevy::{
        ecs as bevy_ecs,
        light::{NotShadowCaster, NotShadowReceiver},
        prelude::*,
    },
    host::Stage,
    model::{Geometry, InstancePool, PoolMember, PoolQuery, Vertex},
    particles::VisualRandom,
};
use std::f32::consts::{PI, TAU};

type State = Session<SceneRunner<Quest>>;
#[derive(Resource)]
struct Ribbons {
    shards: InstancePool,
    tints: [Handle<StandardMaterial>; 5],
    petals: Vec<Petal>,
}
struct Petal {
    home: Vec3,
    phase: f32,
    period: f32,
    size: f32,
}
impl Petal {
    fn sample(&self, time: f32) -> Transform {
        let cycle = (time / self.period + self.phase).fract();
        let theta = cycle * TAU;
        let a = self.phase * 37. + time;
        let position = self.home
            + vec3(
                1.8 * theta.sin() + 0.52 * a.cos(),
                (1. - cycle) * 6.1,
                1.6 * theta.cos() + 0.4 * (1.5 * a).sin(),
            );
        let size = self.size * (cycle.min(1. - cycle) * 10.).clamp(0.001, 1.);
        Transform::from_translation(position)
            .with_rotation(Quat::from_euler(EulerRot::YXZ, a, 1.3 * a, theta))
            .with_scale(vec3(0.91, 0.24, 1.65) * size)
    }
}

#[derive(Component)]
enum Mark {
    Slash(usize),
    Warning(usize),
    Focus,
    Portal,
    Seal(u32),
}
type Marks<'w, 's> = Query<
    'w,
    's,
    (
        &'static Mark,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<PoolMember>,
>;

/// Sweep a tapered band in the XZ plane about -Z. Gradient widths and vertex
/// colors are baked once. Changing timing only changes the entity transform.
fn band(r0: f32, span: f32, tip: bool) -> Mesh {
    let mut g = Geometry::default();
    let segments = 68;
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let (s, c) = ((0.5 - t) * span).sin_cos();
        let offset = vec3(s, 0., -c);
        let width = if tip { (PI * t).sin().max(0.) } else { 1. };
        for (f, a) in [(1., 0.), (0.18, 0.48), (0.078, 1.), (0., 0.11)] {
            let color = Color::linear_rgba(1., 1., 1., a * width);
            let radius = 1. - (1. - r0) * width * f;
            let k = g.vertex(Vertex::new(offset * radius, Vec3::Y, color));
            if i != 0 && f < 1. {
                g.face(k - 5, k - 1, k);
                g.face(k - 5, k, k - 4);
            }
        }
    }
    g.bake(None).expect("indexed arc")
}
fn setup(
    mut commands: Commands,
    state: Res<State>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let q = &state.game.scene;
    let cap = q.tier.budget().particles.min(600);
    let mut rng = VisualRandom::new(512);
    let petals = (0..(cap / 3).min(175))
        .map(|_| {
            let z = rng.range(-31., 18.);
            let y = if z < -18. {
                3.6
            } else if z < -12. {
                2.
            } else if z < -5. {
                (-z - 5.) * 0.286
            } else {
                0.
            };
            Petal {
                home: vec3(rng.range(-8., 8.), y + 0.06, z),
                phase: rng.unit(),
                period: rng.range(4., 8.),
                size: rng.range(0.016, 0.043),
            }
        })
        .collect();
    let tints = [
        (0.32, 5.91, 7.2),
        (0.5, 5.2, 1.37),
        (11., 3.51, 0.28),
        (9., 0.63, 0.05),
        (1.98, 0.51, 0.67),
    ]
    .map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            unlit: true,
            ..default()
        })
    });
    let gem = meshes.add(Sphere::new(1.).mesh().ico(0).unwrap());
    let shards = InstancePool::new(
        &mut commands,
        cap.min(q.fx.capacity() + 175),
        gem,
        tints[0].clone(),
        false,
    );
    commands.insert_resource(Ribbons {
        shards,
        tints,
        petals,
    });

    let mut material = |r, g, b, a| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(r, g, b, a),
            unlit: true,
            cull_mode: None,
            alpha_mode: AlphaMode::Add,
            depth_bias: 0.22,
            ..default()
        })
    };
    let blue = material(0.23, 5.4, 8.1, 0.94);
    let red = material(8.4, 0.75, 0.19, 0.93);
    let orange = material(4., 0.09, 0.015, 0.71);
    let gold = material(5.62, 1.97, 0.44, 0.9);
    let slash = meshes.add(band(0.54, PI * 1.13, true));
    let area = meshes.add(band(0., 2. * 0.26_f32.acos(), false));
    let ring = meshes.add(band(0.84, TAU, false));
    let mut make = |kind, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>| {
        commands.spawn((
            kind,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            NotShadowReceiver,
            Visibility::Hidden,
        ));
    };
    make(Mark::Slash(0), &slash, &blue);
    for i in 1..=q.enemies.len() {
        make(Mark::Warning(i), &area, &orange);
        make(Mark::Slash(i), &slash, &red);
    }
    make(Mark::Focus, &ring, &blue);
    make(Mark::Portal, &ring, &gold);
    for i in 0..3 {
        make(Mark::Seal(i), &ring, &blue);
    }
}

fn present(state: Res<State>, mut fx: ResMut<Ribbons>, mut instances: PoolQuery, mut marks: Marks) {
    let q = &state.game.scene;
    let a = alpha(q, state.display_alpha());
    let time = (q.ticks as f32 + a) / 60.;
    let Ribbons {
        shards,
        tints,
        petals,
    } = fx.as_mut();
    let eye = q.pose.eye;
    let front = (q.pose.target - eye).normalize_or_zero();
    let sparks = q.fx.iter().map(|p| {
        let size = p.size * (1. - p.progress().powi(2));
        let dir = p.velocity.try_normalize().unwrap_or(Vec3::Y);
        let tr = Transform::from_translation(p.at(a))
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
            .with_scale(vec3(0.68, 1.3 + p.velocity.length() * 0.82, 0.68) * size);
        (tr, &tints[(p.kind as usize).min(3)])
    });
    let leaves = petals
        .iter()
        .filter(|p| {
            let delta = p.home - eye;
            delta.length_squared() < 18. * 18. && front.dot(delta) > -2.5
        })
        .map(|p| (p.sample(time), &tints[4]));
    shards.show(&mut instances, sparks.chain(leaves));
    for (mark, mut tr, mut visible) in &mut marks {
        let show;
        match *mark {
            Mark::Slash(id) => {
                let f = q.actor(id);
                let swing = f.attack as f32 + a;
                show = (4.0..16.).contains(&swing) && f.hp.alive();
                if show {
                    let k = (swing - 4.) / 12.;
                    let radius = if id == 0 && q.power {
                        4.65
                    } else if id == q.enemies.len() {
                        3.1
                    } else {
                        2.22
                    };
                    let tilt = if id == 0 && q.combo == 2 { -0.37 } else { 0.28 };
                    let size = (k * PI).sin().sqrt() * radius;
                    tr.translation = f.previous.lerp(f.position(), a)
                        + Vec3::Y * (if id == q.enemies.len() { 1.68 } else { 1.04 });
                    tr.rotation = Quat::from_rotation_y(f.yaw)
                        * Quat::from_rotation_z(tilt)
                        * Quat::from_rotation_y((k - 0.5) * 2.4);
                    tr.scale = Vec3::splat(size.max(0.001));
                }
            }
            Mark::Warning(id) => {
                let f = q.actor(id);
                show = f.hp.alive() && f.charge > 0.;
                if show {
                    let radius = if id == q.enemies.len() { 3.1 } else { 2.38 };
                    tr.translation = f.previous.lerp(f.position(), a) + Vec3::Y * 0.046;
                    tr.rotation = Quat::from_rotation_y(f.yaw);
                    tr.scale = Vec3::splat(radius);
                }
            }
            Mark::Focus => {
                show = q.heal_time > 0 || q.hero.dodge != 0 || q.power && q.hero.attack < 24;
                if show {
                    let k = if q.heal_time > 0 {
                        1. - q.heal_time as f32 / 45.
                    } else if q.hero.dodge > 0 {
                        1. - q.hero.dodge as f32 / 13.
                    } else {
                        q.hero.attack as f32 / 24.
                    };
                    tr.translation =
                        q.hero.previous.lerp(q.hero.position(), a) + Vec3::Y * (0.16 + 1.45 * k);
                    tr.scale =
                        Vec3::splat((PI * k).sin().max(0.01) * if q.power { 2.56 } else { 0.85 });
                }
            }
            Mark::Portal => {
                show = matches!(q.goal, Goal::Gate | Goal::Complete);
                if show {
                    tr.translation = GATE + Vec3::Y * 1.82;
                    tr.rotation = Quat::from_rotation_x(PI * 0.5);
                    tr.scale = Vec3::splat(2.01 + 0.04 * (3. * time).sin());
                }
            }
            Mark::Seal(i) => {
                show = i < q.seals;
                if show {
                    let angle = i as f32 * TAU / 3. + time;
                    tr.translation = GATE + vec3(2.29 * angle.cos(), 1.82 + angle.sin() * 2.29, 0.);
                    tr.rotation = Quat::from_rotation_x(PI * 0.5);
                    tr.scale = Vec3::splat(0.24);
                }
            }
        }
        visible.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
pub fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, present.in_set(Stage::Present));
}
