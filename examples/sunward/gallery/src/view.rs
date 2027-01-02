//! Render static scenery once. Moving actors reuse their meshes and materials.
use crate::{
    Studio,
    layout::{Layout, ZOOM, cell_center},
    model::*,
    strip,
};
use rnkit_game::level::Level;
use rnkit_game::model::{BlockBatch, Model};
use rnkit_game::sprites::{Clip, RectLayer};
use rnkit_game::{
    Frames, Session,
    bevy::{camera::ScalingMode, core_pipeline::tonemapping::Tonemapping, prelude::*},
    host::Controls,
};
use std::collections::HashMap;
pub fn load_player(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let path = format!("embedded://{}/pip.gltf", env!("CARGO_CRATE_NAME"));
    let clip = assets.load(GltfAssetLabel::Animation(0).from_asset(path.clone()));
    commands.insert_resource(Model::load(&assets, path, 0).with_loop(&mut graphs, clip));
}

const INK: u32 = 0x102036;
const GOLD: u32 = 0xffdb67;
const CREAM: u32 = 0xfff5d6;
const MINT: u32 = 0x79f4c0;
fn rgb(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
#[derive(Component)]
pub struct Scenery;
#[derive(Component)]
pub enum Actor {
    Player,
    Rival,
    Enemy(usize),
    Platform(usize),
    Obstacle(Vec2),
    Swing(u8),
    Gem(usize),
    Spark(usize),
    Cursor,
    Brush,
}
#[derive(Component, PartialEq, Eq, Clone, Copy)]
pub enum Label {
    Score,
    Message,
    Help,
    Settings,
    Stats,
}
fn flat(p: Vec2) -> Vec3 {
    Vec3::new((p.x - 7.) * 56., (4. - p.y) * 48. - 8., 0.)
}
fn deep(p: Vec2) -> Vec3 {
    Vec3::new(p.x - 7., 0., p.y - 4.)
}
fn rect(c: &mut Commands, x: f32, y: f32, z: f32, w: f32, h: f32, color: u32) -> Entity {
    c.spawn((
        Scenery,
        Sprite::from_color(rgb(color), vec2(w, h)),
        Transform::from_xyz(x, y, z),
    ))
    .id()
}
#[derive(Resource, Default)]
pub struct Palette {
    sky: Handle<Mesh>,
    ledges: Option<(Level, Option<Handle<Mesh>>)>,
    white: Handle<ColorMaterial>,
    fox: Sprite,
    terrain: Option<(Level, Handle<Mesh>)>,
    wall: Handle<Mesh>,
    tree: Handle<Mesh>,
    painted: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    gem: Handle<Mesh>,
    colors: HashMap<u32, Handle<StandardMaterial>>,
}
pub fn palette(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut flat: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut p = Palette {
        sky: meshes.add(sunset()),
        white: flat.add(ColorMaterial::default()),
        fox: fox(
            strip::decode(include_bytes!("../art/player.png")).expect("validated player art"),
            &mut images,
            &mut layouts,
        ),
        wall: meshes.add(obstacle(false)),
        tree: meshes.add(obstacle(true)),
        painted: materials.add(StandardMaterial {
            perceptual_roughness: 0.86,
            ..default()
        }),
        cube: meshes.add(Cuboid::default()),
        gem: meshes.add(Sphere::new(0.5).mesh().ico(0).unwrap()),
        ..default()
    };
    for col in [
        0x102036, 0x5cab85, 0x559e7a, 0x457b72, 0x255761, 0x2b5368, 0x284860, 0x57ae7b, 0x347b69,
        0x234654, 0x172e4d, 0xff674e, 0xff9a45, CREAM, GOLD, MINT,
    ] {
        p.colors.insert(
            col,
            materials.add(StandardMaterial {
                base_color: rgb(col),
                perceptual_roughness: 0.86,
                ..default()
            }),
        );
    }
    c.insert_resource(p);
}
impl Palette {
    fn block(&self, c: &mut Commands, pos: Vec3, size: Vec3, color: u32) -> Entity {
        c.spawn((
            Scenery,
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(self.colors[&color].clone()),
            Transform::from_translation(pos).with_scale(size),
        ))
        .id()
    }
}
fn sunset() -> Mesh {
    // Author with z coordinates. Sort once, then upload as one mesh.
    let mut layers = Vec::new();
    let c = &mut layers;
    let rect = |dest: &mut Vec<_>, x: f32, y: f32, z: f32, w: f32, h: f32, col: u32| {
        dest.push((z, vec2(x, y), vec2(w, h), rgb(col)));
    };
    // A stepped sunset, layered headlands, signal tower and sea reflections.
    rect(c, 0., 0., -99., 4096., 4096., 0x252449);
    for j in 0..72 {
        let t = j as f32 / 71.;
        let lerp = |a: f32, b: f32| (a + (b - a) * t) as u32;
        let color = lerp(47., 255.) * 65536 + lerp(43., 138.) * 256 + lerp(92., 102.);
        rect(c, 0., 260. - j as f32 * 5., -90., 2200., 5.1, color);
    }
    for j in -17..=17 {
        let y = j as f32 * 4.;
        rect(
            c,
            165.,
            10. + y,
            -86.,
            2. * (4900. - y * y).sqrt(),
            4.1,
            if j % 5 == 0 && j < 0 {
                0xffb67a
            } else {
                0xffe299
            },
        );
    }
    for i in 0..53 {
        let x = ((i * 241 + 17) % 1000) as f32 - 500.;
        let y = ((i * 179 + 51) % 154) as f32 + 82.;
        rect(c, x, y, -84., 2., 2., 0xffcead);
    }
    for i in 0..115 {
        let x = i as f32 * 10. - 570.;
        let h =
            22. + (x * 0.016).cos() * 19. + (x * 0.032).sin() * 13. + (x * 0.007).sin().abs() * 75.;
        rect(c, x, -98. + h * 0.5, -82., 10.1, h, 0x97537c);
        let h = 15. + (x * 0.021).sin().abs() * 52.;
        rect(c, x, -104. + h * 0.5, -80., 10.1, h, 0x664370);
    }
    rect(c, -300., -24., -76., 24., 126., 0xffbb8e);
    for y in [-55., -10., 35.] {
        rect(c, -300., y, -74., 24., 18., 0xb44358);
    }
    rect(c, -300., 50., -74., 35., 8., 0x482d55);
    rect(c, -300., 64., -75., 22., 23., 0xffe297);
    rect(c, -300., 78., -74., 33., 7., 0x482d55);
    rect(c, 0., -193., -70., 2200., 210., 0x363864);
    for i in 0..64 {
        let y = -93. - i as f32 * 2.6;
        let x = (i * 157 % 116) as f32 + 110.;
        rect(
            c,
            x,
            y,
            -68.,
            (i * 47 % 76 + 12) as f32,
            2.,
            if i < 20 { 0xe76e78 } else { 0x81517b },
        );
        rect(c, (i * 113 % 970) as f32 - 484., y, -67., 29., 2., 0x565082);
    }
    layers.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut layer = RectLayer::default();
    for (_, pos, size, color) in layers {
        layer.push(pos, size, color);
    }
    layer.into_mesh()
}
fn ledges(level: &Level) -> Option<Mesh> {
    let mut layer = None;
    for (x, y, tile) in level.cells() {
        if tile != b'#' {
            continue;
        }
        let layer = layer.get_or_insert_with(RectLayer::default);
        let p = flat(vec2(x as f32, y as f32)).truncate();
        layer.push(p, vec2(56.1, 48.), rgb(0x171f3c));
        layer.push(p + vec2(0., 13.), vec2(56.1, 12.), rgb(0x21506a));
        layer.push(p + vec2(0., 21.), vec2(56.1, 6.), rgb(MINT));
        layer.push(p + vec2(-15., 5.), vec2(8., 7.), rgb(0x21506a));
        layer.push(p + vec2(12., -10.), vec2(16., 5.), rgb(0x253151));
    }
    layer.map(RectLayer::into_mesh)
}
fn harbor(c: &mut Commands, b: &Board, p: &Palette) {
    c.spawn((
        Scenery,
        Mesh2d(p.sky.clone()),
        MeshMaterial2d(p.white.clone()),
        Transform::from_xyz(0., 0., -20.),
    ));
    if let Some((_, Some(mesh))) = &p.ledges {
        c.spawn((
            Scenery,
            Mesh2d(mesh.clone()),
            MeshMaterial2d(p.white.clone()),
        ));
    }
    for (i, lift) in b.platforms.iter().enumerate() {
        let id = rect(
            c,
            0.,
            0.,
            4.,
            60.,
            8.,
            if lift.spring { GOLD } else { MINT },
        );
        c.entity(id).insert(Actor::Platform(i)).with_children(|r| {
            for x in [-20., 0., 20.] {
                r.spawn((
                    Sprite::from_color(
                        rgb(if lift.spring { 0xff674e } else { 0x21506a }),
                        vec2(12., 6.),
                    ),
                    Transform::from_xyz(x, -7., 1.),
                ));
            }
        });
    }
    for (i, _) in b.pickups.iter().enumerate() {
        let e = rect(c, 0., 0., 10., 17., 17., GOLD);
        c.entity(e).insert(Actor::Gem(i)).with_children(|p| {
            p.spawn((
                Sprite::from_color(rgb(CREAM), Vec2::splat(7.)),
                Transform::from_xyz(-2., 2., 1.),
            ));
        });
    }
    for (i, _) in b.enemies.iter().enumerate() {
        let e = rect(c, 0., 0., 10., 34., 25., 0xe83c65);
        c.entity(e).insert(Actor::Enemy(i)).with_children(|p| {
            for x in [-8., 8.] {
                p.spawn((
                    Sprite::from_color(rgb(INK), vec2(5., 9.)),
                    Transform::from_xyz(x, 1., 1.),
                ));
            }
        });
    }
    c.spawn((Scenery, Actor::Player, p.fox.clone()));
    for i in 0..96 {
        let e = rect(c, 0., 0., 20., 5., 5., GOLD);
        c.entity(e).insert(Actor::Spark(i));
    }
}
fn obstacle(tree: bool) -> Mesh {
    let mut mesh = BlockBatch::default();
    let mut add = |y, size, color| mesh.push(Vec3::Y * y, size, Quat::IDENTITY, rgb(color));
    add(0.54, vec3(0.94, 0.72, 0.94), 0x347b69);
    add(0.98, vec3(0.98, 0.27, 0.98), 0x57ae7b);
    if tree {
        add(1.25, vec3(0.18, 0.45, 0.18), 0x234654);
        for (j, col) in [0x255761, 0x347b69, 0x57ae7b].into_iter().enumerate() {
            let r = 0.82 - j as f32 * 0.18;
            add(1.51 + j as f32 * 0.25, vec3(r, 0.35, r), col);
        }
    }
    mesh.into_mesh()
}
fn terrain(level: &Level) -> Mesh {
    let mut mesh = BlockBatch::default();
    let unit = Quat::IDENTITY;
    mesh.push(vec3(0., -0.79, 0.), vec3(15., 1., 9.), unit, rgb(0x234654));
    for (x, y, tile) in level.cells() {
        let base = deep(vec2(x as f32, y as f32));
        let grass = if (x + y) % 2 == 0 { 0x5cab85 } else { 0x559e7a };
        mesh.push(
            base - Vec3::Y * 0.17,
            vec3(0.99, 0.34, 0.99),
            unit,
            rgb(grass),
        );
        match tile {
            b'/' => {
                let angle = 0.45_f32.atan();
                mesh.push(
                    base + Vec3::Y * 0.185,
                    vec3(1. / angle.cos(), 0.08, 0.99),
                    Quat::from_rotation_z(angle),
                    rgb(0x57ae7b),
                );
            }
            b'=' => {
                for step in 0..3 {
                    let h = (3 - step) as f32 * 0.15;
                    let x = (step as f32 - 1.) / 3.;
                    mesh.push(
                        base + vec3(x, h / 2., 0.),
                        vec3(0.33, h, 0.99),
                        unit,
                        rgb(0x457b72),
                    );
                }
            }
            b'#' => {
                // Keep the collision footprint visible when a canopy fades.
                mesh.push(
                    base + vec3(0.09, 0.012, 0.16),
                    vec3(1.08, 0.02, 1.07),
                    unit,
                    rgb(0x457b72),
                );
                mesh.push(
                    base + Vec3::Y * 0.09,
                    vec3(0.94, 0.18, 0.94),
                    unit,
                    rgb(0x347b69),
                );
            }
            b'*' => mesh.push(
                base + Vec3::Y * 0.025,
                vec3(0.48, 0.05, 0.48),
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_4),
                rgb(0x457b72),
            ),
            _ => (),
        }
        if tile != b'#' && (x * 31 + y * 67) % 5 == 0 {
            mesh.push(
                base + vec3(-0.2, 0.05, 0.24),
                vec3(0.11, 0.14, 0.1),
                unit,
                rgb(0x57ae7b),
            );
        }
    }
    for i in 0..31 {
        let x = (i * 47 % 250) as f32 / 10. - 12.;
        let z = if i % 2 == 0 { -6.3 } else { 6.3 };
        mesh.push(
            vec3(x, -0.25, z),
            vec3(0.65, 0.08, 0.09),
            unit,
            rgb(0x2b5368),
        );
    }
    mesh.into_mesh()
}
fn grove(c: &mut Commands, b: &Board, p: &Palette, player: &Model) {
    c.spawn((
        Scenery,
        DirectionalLight {
            illuminance: 5100.,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-4., 8., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let (_, floor) = p.terrain.as_ref().expect("terrain prepared before spawn");
    c.spawn((
        Scenery,
        Mesh3d(floor.clone()),
        MeshMaterial3d(p.painted.clone()),
    ));
    for (x, y, tile) in b.level.cells() {
        if tile == b'#' {
            let cell = vec2(x as f32, y as f32);
            let mesh = if (x + y) % 2 == 0 { &p.tree } else { &p.wall };
            c.spawn((
                Scenery,
                Actor::Obstacle(cell),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(p.painted.clone()),
                Transform::from_translation(deep(cell)),
            ));
        }
    }
    for i in 0..b.pickups.len() {
        c.spawn((
            Scenery,
            Actor::Gem(i),
            Mesh3d(p.gem.clone()),
            MeshMaterial3d(p.colors[&GOLD].clone()),
            Transform::from_scale(vec3(0.57, 0.86, 0.57)),
        ));
    }
    for (i, _) in b.enemies.iter().enumerate() {
        let e = p.block(c, Vec3::ZERO, vec3(0.78, 0.68, 0.78), 0xff674e);
        c.entity(e).insert(Actor::Enemy(i)).with_children(|root| {
            root.spawn((
                Mesh3d(p.cube.clone()),
                MeshMaterial3d(p.colors[&INK].clone()),
                Transform::from_xyz(0., 0.2, 0.47).with_scale(vec3(0.71, 0.29, 0.2)),
            ));
        });
    }
    let id = player.spawn(c, Transform::default());
    c.entity(id).insert((Scenery, Actor::Player));
    for i in 0..16 {
        let id = p.block(c, Vec3::ZERO, vec3(0.31, 0.085, 0.095), MINT);
        c.entity(id).insert(Actor::Swing(i));
    }
    for i in 0..96 {
        let e = p.block(c, Vec3::ZERO, Vec3::splat(0.09), GOLD);
        c.entity(e).insert(Actor::Spark(i));
    }
}
/// Overlay elements have a different lifetime from meshes and animated actors.
/// Resizing a host shouldn't unload a glTF scene or interrupt its animation.
#[derive(Component)]
pub struct Overlay;

#[derive(Component)]
pub struct TextSlot {
    extent: Vec2,
    max_px: f32,
    scale: f32,
}

const FONT_SIZE: f32 = 24.;
pub fn fit_labels(mut labels: Query<(&Text2d, &TextSlot, &mut Transform), Changed<Text2d>>) {
    // Reuse one atlas when resizing a window or zooming the editor.
    for (text, slot, mut transform) in &mut labels {
        let (count, cols) = text.lines().fold((0usize, 1usize), |(n, w), s| {
            (n + 1, w.max(s.chars().count()))
        });
        let px = slot
            .max_px
            .min(slot.extent.x / (cols as f32 * 0.63))
            .min(slot.extent.y / (count.max(1) as f32 * 1.25));
        let scale = px / (slot.scale * FONT_SIZE);
        transform.scale = vec3(scale, scale, 1.);
    }
}

struct Painter<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    layout: &'a Layout,
}
impl Painter<'_, '_, '_> {
    fn panel(&mut self, r: Rect, depth: f32, color: u32) -> Entity {
        let v = self.layout.scene;
        let p = v.screen_to_world(r.center());
        let size = r.size() / v.scale();
        let id = rect(self.c, p.x, -p.y, depth, size.x, size.y, color);
        self.c.entity(id).insert(Overlay);
        id
    }
    fn text(&mut self, text: &str, r: Rect, max_px: f32, color: u32) -> Entity {
        let v = self.layout.scene;
        let p = v.screen_to_world(r.center());
        self.c
            .spawn((
                Scenery,
                Overlay,
                Text2d::new(text),
                TextColor(rgb(color)),
                TextFont {
                    font_size: FontSize::Px(FONT_SIZE),
                    ..default()
                },
                TextLayout::justify(Justify::Center),
                Transform::from_xyz(p.x, -p.y, 120.),
                TextSlot {
                    extent: (r.size() - vec2(6., 2.)).max(Vec2::ONE),
                    max_px,
                    scale: v.scale(),
                },
            ))
            .id()
    }
}

fn inset(r: Rect, x: f32, y: f32) -> Rect {
    Rect::from_center_size(r.center(), (r.size() - vec2(x, y) * 2.).max(Vec2::ONE))
}

fn overlay(c: &mut Commands, b: &Board, studio: &Studio) {
    let layout = &studio.layout;
    let mut ui = Painter { c, layout };
    let flat = b.mode == Mode::Harbor;
    let bounds = layout.scene.bounds();
    let size = layout.size;
    let (first, last) = if layout.rails {
        (vec2(bounds.min.x, size.y), vec2(bounds.max.x, 0.))
    } else {
        (vec2(size.x, bounds.min.y), vec2(0., bounds.max.y))
    };
    ui.panel(Rect::from_corners(Vec2::ZERO, first), 100., INK);
    ui.panel(Rect::from_corners(last, size), 100., INK);
    if let Some(title) = layout.title {
        let accent = if flat { GOLD } else { MINT };
        let h = title.height().min(42.);
        ui.panel(
            Rect::from_center_size(vec2(title.min.x + 8., title.center().y), vec2(4., h * 0.48)),
            101.,
            accent,
        );
        let name = Rect::from_corners(title.min + vec2(13., 0.), title.max);
        ui.text(b.mode.name(), name, 19., CREAM);
    }
    let actions = [
        if studio.editing { "PLAY" } else { "EDIT" },
        if studio.online {
            "RACE"
        } else if flat {
            "3D >"
        } else {
            "2D >"
        },
        if studio.editing { "LOAD" } else { "RESET" },
        if studio.editing { "TUNE" } else { "II" },
    ];
    for (i, name) in actions.iter().enumerate() {
        if studio.online && (i == 0 || i == 3) {
            continue;
        }
        let r = layout.actions[i];
        let color = if i < 2 { MINT } else { CREAM };
        let back = if i == 0 && studio.editing {
            0x176557
        } else {
            0x1b334e
        };
        ui.panel(inset(r, 2., (r.height() * 0.13).min(7.)), 102., back);
        ui.text(name, r, 16., color);
    }
    let id = ui.text("", layout.score, 16., GOLD);
    ui.c.entity(id).insert(Label::Score);
    if studio.editing {
        for (i, title) in crate::editor::tools(b.mode).iter().enumerate() {
            let r = layout.tools[i];
            let short = layout.rails || r.width() < 78. || studio.embedded || crate::MOBILE;
            let name = if i == ZOOM {
                if layout.focus.is_some() {
                    "Fit"
                } else if short {
                    "2x"
                } else {
                    "X Zoom"
                }
            } else if short {
                title.split_once(' ').unwrap().1
            } else {
                *title
            };
            ui.panel(
                inset(r, 1.5, 3.),
                102.,
                if i == 9 { 0x1e6e60 } else { 0x203850 },
            );
            ui.text(
                name,
                r,
                if short { 14. } else { 15. },
                if i >= 9 { MINT } else { CREAM },
            );
        }
        let r = layout.tools[0];
        let bar = Rect::from_center_size(r.center(), vec2((r.width() - 5.).max(1.), 2.5));
        let id = ui.panel(bar, 106., GOLD);
        ui.c.entity(id).insert(Actor::Brush);
    } else {
        let id = ui.text("", layout.info, 16., MINT);
        ui.c.entity(id).insert(Label::Message);
    }
    let header = bounds.height().min(440.) * 0.06;
    let (caption, use_heading) = layout.caption(studio.inspector.is_some());
    for (kind, offset, color) in [(Label::Help, 0., CREAM), (Label::Stats, 23., GOLD)] {
        if use_heading {
            break;
        }
        let y = bounds.min.y + header.max(10.) + offset;
        let r = Rect::from_center_size(
            vec2(caption.center().x, y),
            vec2(caption.width().min(950.), 24.),
        );
        let id = ui.text("", r, if layout.rails { 13. } else { 16. }, color);
        ui.c.entity(id).insert((
            kind,
            bevy::sprite::Text2dShadow {
                color: Color::BLACK.with_alpha(0.82),
                offset: vec2(1.5, -1.5),
            },
        ));
    }
    if let Some(active) = studio.inspector.filter(|_| studio.editing) {
        ui.panel(layout.panel, 112., INK);
        let close = layout.field(0, 0);
        let head = Rect::from_corners(layout.panel.min, vec2(close.min.x, close.max.y));
        let heading = ui.text("LEVEL SETTINGS", head, 17., MINT);
        if use_heading {
            ui.c.entity(heading).insert(Label::Settings);
        }
        ui.text("X", close, 18., CREAM);
        for (i, prop) in PROPERTIES.iter().enumerate() {
            let row = layout.row(i + 1);
            ui.panel(
                inset(row, 2., 1.),
                113.,
                if active == i { 0x265367 } else { 0x1b334e },
            );
            let end = layout.field(i + 1, 1).min.x;
            let split = row.min.x + 0.66 * (end - row.min.x);
            let name = Rect::from_corners(row.min, vec2(split, row.max.y));
            let value = Rect::new(split, row.min.y, end, row.max.y);
            ui.text(prop.label, name, 16., CREAM);
            ui.text(&prop.value(&b.level).to_string(), value, 17., GOLD);
            for (col, glyph) in [(1, "-"), (0, "+")] {
                let cell = layout.field(i + 1, col);
                ui.panel(inset(cell, 3., 3.), 114., 0x1e6e60);
                ui.text(glyph, cell, 20., CREAM);
            }
        }
    } else if studio.editing {
        ui.c.spawn((
            Scenery,
            Overlay,
            Actor::Cursor,
            Sprite::from_color(
                rgb(GOLD).with_alpha(0.6),
                vec2(54., if flat { 46. } else { 43. }),
            ),
            Transform::from_xyz(0., 0., 99.),
        ));
    }
}

fn cameras(c: &mut Commands, layout: &Layout, is_flat: bool) {
    let size = layout.size / layout.scene.scale();
    let origin = layout.screen_center();
    let scaling = |scale: f32| ScalingMode::Fixed {
        width: size.x * scale,
        height: size.y * scale,
    };
    c.spawn((
        Scenery,
        Overlay,
        Camera2d,
        Camera {
            order: 1,
            clear_color: if is_flat {
                ClearColorConfig::Default
            } else {
                ClearColorConfig::None
            },
            ..default()
        },
        Msaa::Off,
        Projection::from(OrthographicProjection {
            scaling_mode: scaling(1.),
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(origin.x, -origin.y, 0.),
    ));
    if !is_flat {
        let target = vec3(origin.x * 17.2 / 960., 0., origin.y * 17.2 / 768.);
        c.spawn((
            Scenery,
            Overlay,
            Camera3d::default(),
            // The 2D HUD camera shares the color attachment and presents it
            // at order 1. Avoid a redundant copy to the same window.
            Camera {
                output_mode: bevy::camera::CameraOutputMode::Skip,
                ..default()
            },
            // This small arena has few draws after batching. Direct draws on
            // Android keep GPU mesh preparation but skip indirect culling.
            #[cfg(target_os = "android")]
            bevy::render::view::NoIndirectDrawing,
            Tonemapping::Linear,
            Msaa::Off,
            Projection::from(OrthographicProjection {
                scaling_mode: scaling(17.2 / 960.),
                ..OrthographicProjection::default_3d()
            }),
            Transform::from_translation(target + vec3(0., 16., 12.)).looking_at(target, Vec3::Y),
        ));
    }
}

pub fn rebuild(
    mut c: Commands,
    session: Res<Session<Board>>,
    mut studio: ResMut<Studio>,
    old: Query<(Entity, Option<&Overlay>), With<Scenery>>,
    mut palette: ResMut<Palette>,
    player: Res<Model>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !studio.dirty && !studio.redraw {
        return;
    }
    let rebuild_world = studio.dirty;
    studio.dirty = false;
    studio.redraw = false;
    for (e, overlay) in &old {
        if rebuild_world || overlay.is_some() {
            c.entity(e).despawn();
        }
    }
    let b = &session.game;
    let is_flat = b.mode == Mode::Harbor;
    cameras(&mut c, &studio.layout, is_flat);
    overlay(&mut c, b, &studio);
    if !rebuild_world {
        return;
    }
    if is_flat {
        if palette
            .ledges
            .as_ref()
            .is_none_or(|(level, _)| *level != b.level)
        {
            palette.ledges = Some((
                b.level.clone(),
                ledges(&b.level).map(|mesh| meshes.add(mesh)),
            ));
        }
        harbor(&mut c, b, &palette);
    } else {
        if palette
            .terrain
            .as_ref()
            .is_none_or(|(level, _)| *level != b.level)
        {
            palette.terrain = Some((b.level.clone(), meshes.add(terrain(&b.level))));
        }
        grove(&mut c, b, &palette, &player);
    }
    if studio.online {
        let e = palette.block(&mut c, Vec3::ZERO, vec3(0.64, 0.84, 0.64), MINT);
        c.entity(e).insert(Actor::Rival);
    }
}

pub fn animate(
    session: Res<Session<Board>>,
    studio: Res<Studio>,
    time: Res<Time>,
    race: Option<Res<crate::online::Race>>,
    mut actors: Query<(&Actor, &mut Transform, &mut Visibility, Option<&mut Sprite>)>,
) {
    let b = &session.game;
    let fixed = studio.profile.is_some_and(|p| p.fixed);
    let t = if fixed {
        session.ticks as f32 * rnkit_game::DT
    } else {
        time.elapsed_secs()
    };
    let is_flat = b.mode == Mode::Harbor;
    let location = |p: Vec2, height: f32, z: f32| {
        if is_flat {
            flat(p) + vec3(0., height * 48., z)
        } else {
            deep(p) + Vec3::Y * (height + b.height(p))
        }
    };
    for (a, mut tr, mut visibility, sprite) in &mut actors {
        let visible = match *a {
            Actor::Rival => {
                if let Some((pos, _)) = race.as_ref().and_then(|r| r.snapshot).and_then(|s| s.rival)
                {
                    tr.translation = location(pos, 0.42, 0.);
                    true
                } else {
                    false
                }
            }
            Actor::Player => {
                let pos = if !fixed && b.phase == Phase::Running && !session.paused() {
                    b.previous.lerp(b.player, session.alpha())
                } else {
                    b.player
                };
                let bob = if b.velocity.x.abs() > 0.1 {
                    0.05 * (t * 15.).sin().abs()
                } else {
                    0.
                };
                tr.translation = location(pos, bob, 14.);
                if is_flat {
                    if let Some(mut sprite) = sprite {
                        const RUN: Clip = Clip::new(1, 4, 5);
                        let index = if b.velocity.y.abs() > 0.5 {
                            5
                        } else if b.velocity.x.abs() > 0.1 {
                            RUN.looping(b.tick_count as u64)
                        } else {
                            0
                        };
                        if sprite.flip_x != (b.facing < 0.)
                            || sprite
                                .texture_atlas
                                .as_ref()
                                .is_some_and(|atlas| atlas.index != index)
                        {
                            sprite.flip_x = b.facing < 0.;
                            if let Some(atlas) = &mut sprite.texture_atlas {
                                atlas.index = index;
                            }
                        }
                    }
                } else {
                    tr.rotation = Quat::from_rotation_y(0.28 * b.facing);
                }
                // Keep the silhouette and landing position readable during a dash.
                tr.scale = if b.invincible == 0 {
                    Vec3::ONE
                } else {
                    let phase = f32::from(b.invincible % 16) / 16.;
                    Vec3::splat(1. + 0.09 * (phase * std::f32::consts::PI).sin())
                };
                true
            }
            Actor::Platform(i) => {
                let lift = b.platforms[i];
                let pos = if studio.editing {
                    lift.base
                } else {
                    lift.position(b.tick_count)
                };
                tr.translation = flat(pos) + vec3(0., -4., 4.);
                true
            }
            Actor::Obstacle(pos) => {
                // Orthographic camera looks from +Z. Hide the canopy while it
                // is between the camera and either player.
                let behind =
                    |p: Vec2| (p.x - pos.x).abs() < 0.8 && (0.4..2.05).contains(&(pos.y - p.y));
                !behind(b.player)
                    && !b.enemies.iter().any(|e| behind(e.pos))
                    && !race
                        .as_ref()
                        .and_then(|r| r.snapshot)
                        .and_then(|s| s.rival)
                        .is_some_and(|(p, _)| behind(p))
            }
            Actor::Swing(i) => {
                if b.strike > 30 {
                    let frac = (42 - b.strike.min(42)) as f32 / 12.;
                    let angle = i as f32 * std::f32::consts::TAU / 16. + frac * 0.5;
                    let point = b.player + Vec2::from_angle(angle) * (0.35 + frac * 1.25);
                    tr.translation = location(point, 0.45, 0.);
                    tr.rotation = Quat::from_rotation_y(-angle + std::f32::consts::FRAC_PI_2);
                    true
                } else {
                    false
                }
            }
            Actor::Enemy(i) => {
                tr.translation = location(
                    b.enemies[i].pos,
                    if is_flat {
                        0.
                    } else {
                        0.45 + 0.06 * (t * 4.).sin()
                    },
                    10.,
                );
                b.enemies[i].stunned == 0 || b.enemies[i].stunned % 10 < 6
            }
            Actor::Gem(i) => {
                let g = &b.pickups[i];
                tr.translation = location(
                    g.pos,
                    if is_flat { 0. } else { 0.6 } + 0.07 * (t * 3. + i as f32).sin(),
                    9.,
                );
                tr.rotation = if is_flat {
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_4 + 0.15 * (t * 3.).sin())
                } else {
                    Quat::from_rotation_y(t * 2.)
                };
                !g.taken
            }
            Actor::Spark(i) => {
                if let Some(s) = b.particles.get(i) {
                    tr.translation = location(s.pos, if is_flat { 0. } else { 0.7 }, 18.);
                    true
                } else {
                    false
                }
            }
            Actor::Brush => {
                if let Some(i) = studio.brush {
                    let r = studio.layout.tools[i];
                    let p = studio
                        .layout
                        .scene
                        .screen_to_world(vec2(r.center().x, r.max.y - 3.));
                    tr.translation = vec3(p.x, -p.y, 106.);
                    true
                } else {
                    false
                }
            }
            Actor::Cursor => {
                let (x, y) = studio.cursor;
                let p = cell_center(b.mode, x, y);
                tr.translation = vec3(p.x, -p.y, 99.);
                true
            }
        };
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub fn hud(
    session: Res<Session<Board>>,
    studio: Res<Studio>,
    ctrl: Res<Controls>,
    frames: Res<Frames>,
    race: Option<Res<crate::online::Race>>,
    mut labels: Query<(&Label, &mut Text2d)>,
    mut cache: Local<HudCache>,
) {
    let b = &session.game;
    let score = (b.score, b.hearts, b.cooldown == 0);
    let refresh = cache.score != Some(score);
    cache.score = Some(score);
    let touch = studio.embedded || cfg!(any(target_os = "ios", target_os = "android"));
    let help = if !studio.pipelines_ready {
        "Preparing graphics..."
    } else if studio.editing && studio.status.is_empty() && studio.unsaved(b.mode) {
        if touch {
            "Unsaved changes    /    Tap Save"
        } else {
            "Unsaved changes    /    S to save"
        }
    } else if studio.editing {
        studio.status.as_str()
    } else if ctrl.paused {
        if touch {
            "PAUSED    /    Tap II to resume"
        } else {
            "PAUSED    /    P or II to resume"
        }
    } else {
        match b.phase {
            Phase::Ready => {
                if b.mode == Mode::Grove {
                    ""
                } else {
                    "Collect all the sun shards"
                }
            }
            Phase::Lost if touch => "Signal lost    /    Tap RESET to try again",
            Phase::Lost => "Signal lost    /    Press Enter to try again",
            Phase::Won if touch => "All shards recovered!    /    Tap RESET to replay",
            Phase::Won => "All shards recovered!    /    Enter to replay",
            Phase::Running => "",
        }
    };
    let message = if let Some(net) = race.as_ref() {
        match net.snapshot {
            None => "LOCAL RACE   /   Waiting for the server",
            Some(s) if s.rival.is_none() => "LOCAL RACE   /   Waiting for player two",
            Some(s) => [
                "RIVAL   0 / 7",
                "RIVAL   1 / 7",
                "RIVAL   2 / 7",
                "RIVAL   3 / 7",
                "RIVAL   4 / 7",
                "RIVAL   5 / 7",
                "RIVAL   6 / 7",
                "RIVAL   7 / 7",
            ][s.rival.unwrap().1.min(7) as usize],
        }
    } else if studio.editing {
        ""
    } else if studio.layout.rails {
        if b.mode == Mode::Harbor {
            "DRAG LEFT\nMove\n\nTAP RIGHT\nJump\n\nLOWER RIGHT\nDash"
        } else {
            "DRAG LEFT\nMove\n\nTAP RIGHT\nDash\n\nLOWER RIGHT\nStrike"
        }
    } else if studio.layout.info.width() < 615. {
        if b.mode == Mode::Harbor {
            "Left: move    Right: jump / dash"
        } else {
            "Left: move    Right: dash / strike"
        }
    } else if touch {
        if b.mode == Mode::Harbor {
            "Drag left to move    /    Tap right to jump    /    Lower right to dash"
        } else {
            "Drag left to move    /    Tap right to dash    /    Lower right to strike"
        }
    } else if b.mode == Mode::Harbor {
        "A D  MOVE    SPACE  DOUBLE JUMP    J  DASH    TAB  GAME    F2  STUDIO    F5  REPLAY"
    } else {
        "W A S D  MOVE    SPACE  DASH    J  STRIKE    TAB  GAME    F2  STUDIO    F5  REPLAY"
    };
    // Replace the control hints during play, so even a short phone screen
    // keeps the entire level visible. Preserve online and editor messages.
    let footer_stats = !studio.editing && !studio.online;
    let stats = if footer_stats {
        Label::Message
    } else {
        Label::Stats
    };
    if !ctrl.diagnostics {
        cache.last_stats = None;
    }
    for (kind, mut text) in &mut labels {
        let value = match kind {
            Label::Score if studio.editing => {
                let (x, y) = studio.cursor;
                let glyph = b.level.at(x, y).unwrap_or(b'.') as char;
                let selection = (x, y, glyph);
                if !text.is_empty() && cache.selection == Some(selection) {
                    continue;
                }
                cache.selection = Some(selection);
                let line = if studio.layout.rails {
                    format!("{x:02},{y:02}")
                } else if studio.layout.score.width() < 220. {
                    format!("{x:02},{y:02}   {glyph}")
                } else {
                    format!("CELL  {x:02}  {y:02}     TILE  {glyph}")
                };
                if text.0 != line {
                    text.0 = line;
                }
                continue;
            }
            Label::Score => {
                if refresh || text.is_empty() {
                    text.0 = if studio.layout.score.width() < 255. {
                        format!("{}/{}  HP {}", b.score, b.pickups.len(), b.hearts)
                    } else {
                        format!(
                            "SHARDS  {} / {}    HP  {}{}",
                            b.score,
                            b.pickups.len(),
                            b.hearts,
                            if b.cooldown > 0 { "    ..." } else { "" }
                        )
                    }
                }
                continue;
            }
            _ if ctrl.diagnostics && *kind == stats => {
                if text.is_empty()
                    || cache
                        .last_stats
                        .is_none_or(|t| t.elapsed().as_millis() >= 500)
                {
                    cache.last_stats = Some(std::time::Instant::now());
                    let [a, b, c] = frames.percentiles_ms();
                    text.0 = match frames.mean_fps() {
                        Some(fps) if footer_stats && studio.layout.rails => {
                            format!(
                                "{fps:.1} FPS\n\np50  {a:.1} ms\np95  {b:.1} ms\np99  {c:.1} ms"
                            )
                        }
                        Some(fps) if footer_stats && studio.layout.info.width() < 440. => {
                            format!("{fps:.0} FPS  p50 {a:.0}  p95 {b:.0}  p99 {c:.0} ms")
                        }
                        Some(fps) => {
                            format!("{fps:.1} FPS   p50 {a:.1}   p95 {b:.1}   p99 {c:.1} ms")
                        }
                        None => "Measuring FPS".into(),
                    };
                }
                continue;
            }
            Label::Message => message,
            Label::Help => help,
            Label::Settings if studio.status.is_empty() => "LEVEL SETTINGS",
            Label::Settings => studio.status.as_str(),
            Label::Stats => "",
        };
        if text.0 != value {
            text.0 = value.to_string();
        }
    }
}

#[derive(Default)]
pub struct HudCache {
    selection: Option<(usize, usize, char)>,
    score: Option<(usize, u8, bool)>,
    last_stats: Option<std::time::Instant>,
}

#[derive(Default)]
pub struct ArtWatch {
    checked: Option<std::time::Instant>,
    version: Option<(std::time::SystemTime, u64)>,
    pending: Option<bevy::tasks::Task<Result<strip::Strip, String>>>,
    missing: bool,
}

/// Authoring only. Skip checks in gameplay. Decode away from the frame loop
/// and replace the live handles together after a successful import.
pub fn reload_art(
    mut state: Local<ArtWatch>,
    mut studio: ResMut<Studio>,
    mut palette: ResMut<Palette>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    session: Res<Session<Board>>,
) {
    use bevy::tasks::{IoTaskPool, block_on, poll_once};
    use std::time::{Duration, Instant};
    if !studio.editing {
        return;
    }
    if let Some(task) = &mut state.pending {
        let Some(result) = block_on(poll_once(task)) else {
            return;
        };
        state.pending = None;
        match result {
            Ok(data) => {
                palette.fox = fox(data, &mut images, &mut layouts);
                studio.dirty |= session.game.mode == Mode::Harbor;
                if !studio.unsaved(session.game.mode) {
                    studio.status = "Loaded player.png".into();
                }
            }
            Err(error) => {
                eprintln!("player.png — {error}");
                studio.status = "Invalid player.png. Keeping previous art.".into();
            }
        }
    }
    if state
        .checked
        .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
    {
        return;
    }
    state.checked = Some(Instant::now());
    let Some(root) = std::env::var_os("RNKIT_ART") else {
        return;
    };
    let path = std::path::PathBuf::from(root).join("player.png");
    let version = path.metadata().and_then(|m| Ok((m.modified()?, m.len())));
    let Ok(version) = version else {
        if !state.missing {
            studio.status = "Missing player.png. Keeping previous art.".into();
        }
        state.missing = true;
        state.version = None;
        return;
    };
    state.missing = false;
    if state.version.replace(version) == Some(version) {
        return;
    }
    state.pending = Some(IoTaskPool::get().spawn(async move { strip::read(&path) }));
}

fn fox(
    strip: strip::Strip,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> Sprite {
    use bevy::{
        asset::RenderAssetUsages,
        image::ImageSampler,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    let size = uvec2(strip.width / strip::FRAMES, strip.height);
    let mut image = Image::new(
        Extent3d {
            width: strip.width,
            height: strip.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        strip.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        size,
        strip::FRAMES,
        1,
        None,
        None,
    ));
    let mut sprite = Sprite::from_atlas_image(images.add(image), TextureAtlas { layout, index: 0 });
    let size = size.as_vec2();
    sprite.custom_size = Some(size * (vec2(31.5, 40.5) / size).min_element());
    sprite
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tapping_the_score_replaces_only_the_controls_and_toggles_back() {
        let folder = tempfile::tempdir().unwrap();
        let mut studio = Studio::open(folder.path().to_owned());
        studio.embedded = true;
        studio.layout_for(vec2(574., 157.));
        let mut session = Session::new(studio.board(Mode::Grove));
        let mut controls = Controls::default();
        controls.input.action = true;
        let hit = studio.layout.hit(studio.layout.score.center(), false);
        crate::command(
            &ButtonInput::default(),
            &mut session,
            &mut controls,
            &mut studio,
            Some(hit),
        );
        assert!(controls.diagnostics);
        assert!(!controls.input.action);
        assert!(!controls.paused);
        let mut frames = Frames::default();
        frames.record(std::time::Duration::from_millis(20));
        let mut app = App::new();
        app.insert_resource(controls)
            .insert_resource(studio)
            .insert_resource(session)
            .insert_resource(frames)
            .add_systems(Update, hud);
        let footer = app
            .world_mut()
            .spawn((Label::Message, Text2d::default()))
            .id();
        let overlay = app
            .world_mut()
            .spawn((Label::Stats, Text2d::default()))
            .id();
        app.update();
        let info = &app.world().get::<Text2d>(footer).unwrap().0;
        assert!(info.contains("50.0 FPS") && info.contains("p95") && info.lines().count() > 1);
        assert!(app.world().get::<Text2d>(overlay).unwrap().is_empty());
        app.world_mut().resource_mut::<Controls>().diagnostics = false;
        app.update();
        assert!(
            app.world()
                .get::<Text2d>(footer)
                .unwrap()
                .contains("DRAG LEFT")
        );
    }

    #[test]
    fn player_stays_visible_through_recorded_dashes() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = App::new();
        app.insert_resource(Studio::open(folder.path().to_owned()))
            .insert_resource(Time::<()>::default())
            .add_systems(Update, animate);
        let player = app
            .world_mut()
            .spawn((Actor::Player, Transform::default(), Visibility::Inherited))
            .id();
        let mode = Mode::Grove;
        app.insert_resource(Session::new(Board::new(mode, mode.level())));
        for tick in 0..260 {
            app.world_mut()
                .resource_mut::<Session<Board>>()
                .step(recording(mode, tick));
            app.update();
            let remaining = app.world().resource::<Session<Board>>().game.invincible;
            if tick == 242 {
                assert!(remaining > 0, "the replay must cover a dash");
            }
            assert_ne!(
                app.world().get::<Visibility>(player),
                Some(&Visibility::Hidden),
                "tick {tick}"
            );
            if remaining == 0 {
                assert_eq!(
                    app.world().get::<Transform>(player).unwrap().scale,
                    Vec3::ONE
                );
            }
        }
    }
}
