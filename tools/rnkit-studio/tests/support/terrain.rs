use super::*;
use rnkit_game::scene::Terrain;
use rnkit_studio::{ObjectPreset, TerrainAction, TerrainBrush};

fn ground(e: &Editor, id: NodeId) -> Terrain {
    let node = e.history().scene().node(id).unwrap();
    node.read(Terrain::KEY).unwrap().unwrap()
}

#[test]
fn a_held_brush_raises_the_ground_as_one_undo_step() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    e.rig.size = Vec2::new(900., 600.);
    let id = e.add_preset(ObjectPreset::Terrain).unwrap();
    assert_eq!(e.terrain_brush(), Some(TerrainBrush::Raise));
    let saved = e.history().scene().bytes().unwrap();
    let middle = e.rig.size * 0.5;
    e.terrain_hover(Some(middle));
    let ring = e.terrain_cursor().expect("the brush lies on the ground");
    assert_eq!(ring.len(), 65);

    // Held still for half a second, then carried on.
    e.pointer(touch(Contact::Down, middle)).unwrap();
    assert!(e.shaping_stroke() && e.manipulating());
    for _ in 0..30 {
        e.shape_terrain(1. / 60.).unwrap();
    }
    let preview = e.player().terrain(id).unwrap().range().1;
    assert!(preview > 1., "{preview}");
    assert_eq!(e.history().scene().bytes().unwrap(), saved, "not saved yet");
    e.pointer(touch(Contact::Move, middle + Vec2::X * 80.))
        .unwrap();
    for _ in 0..30 {
        e.shape_terrain(1. / 60.).unwrap();
    }
    e.pointer(touch(Contact::Up, middle + Vec2::X * 80.))
        .unwrap();
    assert!(!e.shaping_stroke());
    let hill = ground(&e, id);
    assert!(hill.range().1 >= preview * 0.9);
    e.undo().unwrap();
    assert_eq!(ground(&e, id).range(), (0., 0.));
    e.redo().unwrap();
    assert_eq!(ground(&e, id), hill);

    // Escape in the middle of a stroke leaves the ground as it was.
    e.pointer(touch(Contact::Down, middle)).unwrap();
    e.shape_terrain(0.1).unwrap();
    e.terrain_action(id, TerrainAction::Cancel).unwrap();
    assert_eq!(e.player().terrain(id).unwrap(), &hill);
    assert_eq!(e.terrain_brush(), Some(TerrainBrush::Raise));
    e.terrain_action(id, TerrainAction::Cancel).unwrap();
    assert_eq!(e.terrain_brush(), None);
}

#[test]
fn ground_is_painted_and_gets_images_and_play_uses_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    e.rig.size = Vec2::new(900., 600.);
    let id = e.add_preset(ObjectPreset::Terrain).unwrap();
    e.terrain_action(id, TerrainAction::Hills).unwrap();
    let first = ground(&e, id);
    e.terrain_action(id, TerrainAction::Hills).unwrap();
    assert_ne!(ground(&e, id), first, "a new shape each time");
    e.terrain_action(id, TerrainAction::Flat).unwrap();
    e.terrain_action(id, TerrainAction::Layer(2)).unwrap();
    assert_eq!(e.terrain_brush(), Some(TerrainBrush::Paint));
    let middle = e.rig.size * 0.5;
    e.pointer(touch(Contact::Down, middle)).unwrap();
    for _ in 0..60 {
        e.shape_terrain(1. / 30.).unwrap();
    }
    e.pointer(touch(Contact::Up, middle)).unwrap();
    let painted = ground(&e, id);
    let side = painted.side();
    let covered = (0..side * side)
        .filter(|i| painted.vertex_paint(i % side, i / side)[2] > 200)
        .count();
    assert!(covered > 20, "{covered}");
    let pictures = ["sand_color", "sand_normal", "sand_arm"];
    let count = e
        .place_surface("sand_color".parse().unwrap(), id, pictures)
        .unwrap();
    assert_eq!(count, 3);
    let layer = &ground(&e, id).layers[2];
    assert_eq!(
        layer.color_image.as_ref().unwrap().id.as_str(),
        "sand_color"
    );
    assert_eq!(
        layer.normal_image.as_ref().unwrap().id.as_str(),
        "sand_normal"
    );
    e.terrain_action(id, TerrainAction::Cells(256)).unwrap();
    assert_eq!(ground(&e, id).cells(), 256);
    assert!(e.terrain_action(id, TerrainAction::Cells(300)).is_err());

    // A ball that falls in Play rests on the ground.
    let ball = e.add_preset(ObjectPreset::DynamicBall).unwrap();
    e.play().unwrap();
    for _ in 0..240 {
        e.advance(Default::default());
    }
    let y = e.player().node(ball).unwrap().world.w_axis.y;
    assert!((0.3..0.7).contains(&y), "{y}");
    assert_eq!(e.terrain_brush(), None, "no brush while playing");
}

#[test]
fn a_decal_starts_on_the_ground_and_takes_a_picture() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    assert!(e.add_preset(ObjectPreset::Decal).is_err(), "not in 2D");
    e.rig.mode = ViewMode::Spatial;
    let hills = e.add_preset(ObjectPreset::Terrain).unwrap();
    e.terrain_action(hills, TerrainAction::Hills).unwrap();
    let id = e.add_preset(ObjectPreset::Decal).unwrap();
    let at = e.player().node(id).unwrap().world.w_axis;
    let ground = e.player().terrain_height(at.x, at.z).unwrap();
    assert!((at.y - ground).abs() < 1e-3);
    let pictures = ["sign_color", "sign_normal"];
    let count = e
        .place_surface("sign_color".parse().unwrap(), id, pictures)
        .unwrap();
    assert_eq!(count, 2);
    let decal = e.player().decal(id).unwrap();
    assert!(decal.normal_image.is_some());
    assert_eq!(
        decal.color_image.as_ref().unwrap().id.as_str(),
        "sign_color"
    );
}

#[test]
fn a_reflection_probe_stands_as_a_room_on_the_ground() {
    use rnkit_game::scene::Probe3D;
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    assert!(
        e.add_preset(ObjectPreset::ReflectionProbe).is_err(),
        "not in 2D"
    );
    e.rig.mode = ViewMode::Spatial;
    let id = e.add_preset(ObjectPreset::ReflectionProbe).unwrap();
    let world = e.player().node(id).unwrap().world;
    let bottom = world.w_axis.y - world.y_axis.y / 2.;
    assert!(bottom.abs() < 1e-3 && world.x_axis.x == 8., "{world}");
    let node = e.history().scene().node(id).unwrap();
    assert!(node.read::<Probe3D>(Probe3D::KEY).unwrap().unwrap().walls);
}

#[test]
fn grass_covers_the_terrain_and_turns_into_a_forest() {
    use rnkit_game::scene::Scatter3D;
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    e.add_preset(ObjectPreset::Terrain).unwrap();
    let id = e.add_preset(ObjectPreset::Grass).unwrap();
    let node = e.history().scene().node(id).unwrap();
    assert_eq!((node.local.scale.x, node.local.scale.z), (100., 100.));
    let read = |e: &Editor| {
        let node = e.history().scene().node(id).unwrap();
        node.read::<Scatter3D>(Scatter3D::KEY).unwrap().unwrap()
    };
    assert!(read(&e).model.is_none() && read(&e).ground == 1);
    let tree = "tree".parse().unwrap();
    assert!(e.scatter_model(&tree, Some(id)).unwrap());
    let forest = read(&e);
    assert!(forest.density < 0.1 && forest.distance > 100.);
    assert_eq!(e.player().model_selections().len(), 1, "the file is loaded");
    // Another model keeps the numbers.
    let other = "pine".parse().unwrap();
    assert!(e.scatter_model(&other, Some(id)).unwrap());
    assert_eq!(read(&e).density, forest.density);
    assert!(!e.scatter_model(&other, None).unwrap());
}
