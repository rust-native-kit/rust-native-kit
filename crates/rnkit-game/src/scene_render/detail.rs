//! Round shapes get as many segments as their size on the screen needs. The
//! outline stays within half a pixel of the true curve, so that near ones are
//! smooth and thousands of far ones stay cheap.
use super::{surfaces::Wrap, *};

/// Segments around, from far to near.
const SEGMENTS: [u32; 4] = [12, 24, 48, 96];
/// Used until the size on the screen is known.
const MIDDLE: usize = 2;
/// Only go coarser well below a limit, or an object there would flicker.
const KEEP: f32 = 0.8;

#[derive(Resource, Default)]
pub(super) struct Shapes(HashMap<(Shape, usize, Option<Wrap>), Handle<Mesh>>);

/// The shape and level a drawn round object has.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Round {
    shape: Shape,
    level: usize,
    wrap: Option<Wrap>,
}

fn round(shape: Shape) -> bool {
    matches!(shape, Shape::Sphere | Shape::Cylinder | Shape::Disc)
}
/// Largest diameter in pixels that a level can show.
fn limit(level: usize) -> f32 {
    // Distance between the middle of a segment and the circle, for radius 1.
    let gap = 1. - (std::f32::consts::PI / SEGMENTS[level] as f32).cos();
    2. * 0.5 / gap
}
fn choose(pixels: f32, now: usize) -> usize {
    let fits = |level: usize| {
        let keep = if level < now { KEEP } else { 1. };
        pixels <= limit(level) * keep
    };
    (0..SEGMENTS.len())
        .find(|&level| fits(level))
        .unwrap_or(SEGMENTS.len() - 1)
}

fn mesh(shape: Shape, level: usize) -> Mesh {
    let n = SEGMENTS[level];
    match shape {
        Shape::Box => Cuboid::new(1., 1., 1.).into(),
        Shape::Rectangle => Rectangle::new(1., 1.).into(),
        Shape::Sphere => Sphere::new(0.5).mesh().uv(n, n / 2),
        Shape::Cylinder => Cylinder::new(0.5, 1.).mesh().resolution(n).into(),
        Shape::Disc => Circle::new(0.5).mesh().resolution(n).into(),
    }
}

impl Shapes {
    fn get(
        &mut self,
        shape: Shape,
        level: usize,
        wrap: Option<Wrap>,
        meshes: &mut Assets<Mesh>,
    ) -> Handle<Mesh> {
        self.0
            .entry((shape, level, wrap))
            .or_insert_with(|| {
                let mut mesh = mesh(shape, level);
                if let Some(wrap) = wrap {
                    wrap.apply(shape, &mut mesh);
                }
                meshes.add(mesh)
            })
            .clone()
    }
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
    /// Drop geometry made for the size of objects that are gone.
    pub(super) fn tidy(&mut self) {
        self.0.retain(|(_, _, wrap), mesh| {
            wrap.is_none()
                || !matches!(mesh, Handle::Strong(shared) if std::sync::Arc::strong_count(shared) == 1)
        });
    }
    /// Geometry of a new object, and what to remember if it is round.
    pub(super) fn start(
        &mut self,
        shape: Shape,
        wrap: Option<Wrap>,
        meshes: &mut Assets<Mesh>,
    ) -> (Handle<Mesh>, Option<Round>) {
        let level = if round(shape) { MIDDLE } else { 0 };
        let handle = self.get(shape, level, wrap, meshes);
        (handle, round(shape).then_some(Round { shape, level, wrap }))
    }
}

/// Diameter in pixels of the sphere around the object.
fn pixels(world: &Mat4, eye: Vec3, scale: f32) -> f32 {
    let size = [world.x_axis, world.y_axis, world.z_axis]
        .map(|v| v.truncate().length_squared())
        .into_iter()
        .fold(0., f32::max)
        .sqrt();
    let distance = eye.distance(world.w_axis.truncate()) - size * 0.5;
    if distance <= 0.03 {
        f32::INFINITY
    } else {
        size * scale / distance
    }
}

type Object<'a> = (Ref<'a, ModelMatrix>, &'a mut Mesh3d, &'a mut Round);
pub(super) fn choose_detail(
    cameras: Query<(&Camera, &Projection, &Transform), With<SceneEye>>,
    mut last: Local<Option<(Vec3, f32)>>,
    mut shapes: ResMut<Shapes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut objects: Query<Object>,
) {
    let Ok((camera, Projection::Perspective(lens), view)) = cameras.single() else {
        return;
    };
    let Some(size) = camera.physical_viewport_size().filter(|_| camera.is_active) else {
        // Objects that change now are looked at again with the next picture.
        *last = None;
        return;
    };
    // Pixels per unit of size at distance one.
    let now = (
        view.translation,
        size.y as f32 * 0.5 / (lens.fov * 0.5).tan(),
    );
    let all = *last != Some(now);
    *last = Some(now);
    for (matrix, mut mesh, mut round) in &mut objects {
        if !all && !matrix.is_changed() {
            continue;
        }
        let level = choose(pixels(&matrix.0, now.0, now.1), round.level);
        if level != round.level {
            round.level = level;
            mesh.0 = shapes.get(round.shape, level, round.wrap, &mut meshes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_stay_within_half_a_pixel_without_flicker() {
        for d in 1..1800 {
            let d = d as f32;
            for now in 0..SEGMENTS.len() {
                let level = choose(d, now);
                let angle = std::f32::consts::PI / SEGMENTS[level] as f32;
                assert!(
                    d * 0.5 * (1. - angle.cos()) <= 0.501,
                    "{d} px, level {level}"
                );
                // A chosen level stays when the size trembles a little.
                assert_eq!(choose(d, level), level);
                assert!(choose(d * 0.95, level) == level || choose(d, 0) != level || d < 30.);
            }
        }
        assert_eq!((choose(20., 3), choose(f32::INFINITY, 0)), (0, 3));
        let edge = limit(1);
        assert_eq!(choose(edge * 1.01, 1), 2);
        assert_eq!(choose(edge * 0.99, 2), 2, "back only well below the limit");
        assert_eq!(choose(edge * 0.75, 2), 1);
    }

    #[test]
    fn objects_change_their_mesh_with_the_distance() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let mut app = App::new();
        app.init_resource::<Shapes>()
            .init_resource::<Assets<Mesh>>()
            .add_systems(Update, choose_detail);
        let camera = Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(800, 600),
                    scale_factor: 1.,
                }),
                ..default()
            },
            ..default()
        };
        let lens = Projection::Perspective(PerspectiveProjection::default());
        let world = app.world_mut();
        let eye = world
            .spawn((SceneEye, camera, lens, Transform::default()))
            .id();
        let at = |z: f32| ModelMatrix(Mat4::from_translation(Vec3::NEG_Z * z));
        let (mesh, round) = world.resource_scope(|world, mut shapes: Mut<Shapes>| {
            shapes.start(
                Shape::Sphere,
                None,
                &mut world.resource_mut::<Assets<Mesh>>(),
            )
        });
        let ball = world.spawn((Mesh3d(mesh), round.unwrap(), at(200.))).id();
        let level = |app: &mut App| {
            app.update();
            app.world().get::<Round>(ball).unwrap().level
        };
        assert_eq!(level(&mut app), 0);
        app.world_mut().entity_mut(ball).insert(at(0.8));
        assert_eq!(level(&mut app), 3, "the object moved");
        app.world_mut()
            .get_mut::<Transform>(eye)
            .unwrap()
            .translation
            .z = 100.;
        assert_eq!(level(&mut app), 0, "the camera moved");
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 3);
    }

    #[test]
    fn size_follows_distance_and_the_largest_side() {
        let at = |scale: Vec3, z: f32| {
            let world = Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, Vec3::Z * z);
            pixels(&world, Vec3::ZERO, 1000.)
        };
        assert!((at(Vec3::ONE, 10.5) - 100.).abs() < 0.01);
        assert!((at(vec3(0.1, 2., 0.1), 11.) - 200.).abs() < 0.01);
        assert_eq!(at(Vec3::ONE, 0.2), f32::INFINITY, "inside");
    }
}
