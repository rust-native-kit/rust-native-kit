use super::*;
use rnkit_game::scene::Sprite2D;

#[test]
fn image_import_place_sheet_save_play_and_undo_preserve_sources() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("original.png");
    let project = dir.path().join("project");
    fs::create_dir(&project)?;
    image::RgbaImage::from_fn(24, 8, |x, _| {
        image::Rgba([if x < 8 { 250 } else { 5 }, 25, 225, 255])
    })
    .save(&source)?;
    let bytes = fs::read(&source)?;
    let mut e = Editor::open(
        Project::open(&project)?,
        ViewMode::Spatial,
        TickRate::HZ_120,
    )?;
    let image = e.project.add_image("Runner.png", &source)?;
    assert_eq!(image.as_str(), "image.runner");
    assert_eq!(image, e.project.add_image("Runner.png", &source)?);
    assert_eq!(fs::read(&source)?, bytes);
    assert_eq!(e.history().scene().nodes().len(), 0);
    let sprite = e.project.sprite_definition(image.clone())?;
    assert_eq!(sprite.aspect, 3.);
    let actor = e.place_sprite(sprite.clone(), None)?;
    assert_eq!(e.rig.mode, ViewMode::Planar);
    assert_eq!(e.selected(), Some(actor));
    let mut p = e.inspect()?.unwrap();
    assert_eq!(p.sprite_image.as_ref(), Some(&image));
    p.set_field_text(Sprite2D::KEY, "columns", "3")?;
    p.set_field_text(Sprite2D::KEY, "fps", "12")?;
    p.set_field_text(Sprite2D::KEY, "tint", "#FFAA88")?;
    p.set_field_text(Sprite2D::KEY, "playback", "ping_pong")?;
    e.apply(p)?;
    assert_eq!(e.player().sprite(actor).unwrap().size(), [1., 1.]);
    e.save()?;
    let usage = e.project.check_sprites(e.history().scene())?;
    assert_eq!((usage.count, usage.decoded_bytes), (1, 24 * 8 * 4));
    let saved = fs::read(&e.project.file)?;
    e.play()?;
    for _ in 0..10 {
        e.advance(Input::default());
    }
    assert_eq!(e.player().sprite_frame(actor), Some(1));
    assert_eq!(e.inspect_live().unwrap().sprite_frame, Some(1));
    e.stop();
    assert_eq!(e.player().sprite_frame(actor), Some(0));
    assert_eq!(fs::read(&e.project.file)?, saved);
    let other = e.add(Some(Shape::Box), false)?;
    assert!(e.place_sprite(sprite.clone(), Some(actor)).is_err());
    e.place_sprite(sprite, Some(other))?;
    assert!(e.player().node(other).unwrap().primitive.is_some());
    assert!(e.player().sprite(other).is_some());
    e.undo()?;
    assert!(e.player().sprite(other).is_none());
    e.undo()?;
    e.undo()?;
    assert_eq!(e.player().sprite(actor).unwrap().columns, 1);
    e.undo()?;
    assert!(!e.player().has_sprites());
    assert!(e.project.sprite_definition(image).is_ok());
    e.redo()?;
    assert_eq!(e.player().sprites().count(), 1);
    Ok(())
}

#[test]
fn damaged_or_mislabeled_import_leaves_no_partial_manifest() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let e = editor(&dir);
    let source = dir.path().join("broken.png");
    fs::write(&source, b"\x89PNG\r\n\x1a\ninvalid")?;
    assert!(e.project.add_image("broken.png", &source).is_err());
    assert!(e.project.add_image("../bad.png", &source).is_err());
    assert!(e.project.add_image("bad.jpg", &source).is_err());
    assert!(!e.project.assets.exists());
    assert!(!dir.path().join("images").exists());
    Ok(())
}

#[test]
fn tile_sheet_uses_one_texture_checks_converted_pixels_and_preserves_last_good_package()
-> anyhow::Result<()> {
    use rnkit_game::assets::{Bundle, Platform};
    use rnkit_studio::TileAction;
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut e = editor(&dir);
    let image = root.join("tiles.png");
    image::RgbaImage::from_fn(24, 8, |x, y| image::Rgba([x as u8, y as u8, 42, 255]))
        .save(&image)?;
    let id = e.project.add_image("Tiles.png", &image)?;
    let (sprite, size) = e.project.prepare_sprite(id.clone())?;
    assert_eq!(size, [24, 8]);
    let layer = e.add_tilemap()?;
    e.edit("Paint two tiles", |edit| {
        edit.edit_tiles(layer, |m| m.line([-1, 0], [0, 0], 3).map(|_| ()))
    })?;
    e.place_image(sprite.clone(), size, Some(layer))?;
    let before = e.history().revision();
    for (x, y) in [(25, 1), (3, 9)] {
        let error = e
            .tile_action(layer, TileAction::Grid(x, y))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("image.tiles") && error.contains("24×8"),
            "{error}"
        );
        assert_eq!(e.history().revision(), before);
    }
    assert_eq!(
        e.player().tilemap(layer).unwrap().sheet().unwrap().columns,
        3
    );
    e.tile_action(layer, TileAction::Grid(6, 2))?;
    e.save()?;
    let mut e = editor(&dir);
    e.select(Some(layer))?;
    e.sync_selected_image(|asset| (asset == &id).then_some(size));
    assert!(e.tile_action(layer, TileAction::Grid(25, 1)).is_err());
    let s = e.place_sprite(sprite, None)?;
    let mut draft = e.inspect()?.unwrap();
    draft.set_field_text(Sprite2D::KEY, "rows", "9")?;
    assert!(e.apply(draft).unwrap_err().to_string().contains("24×8"));
    assert_eq!(e.player().sprite(s).unwrap().rows, 1);
    e.edit("Hide tiles", |edit| {
        edit.node(layer)?.visible = false;
        Ok(())
    })?;
    e.save()?;
    let usage = e.project.check_sprites(e.history().scene())?;
    assert_eq!((usage.count, usage.decoded_bytes), (1, 24 * 8 * 4));
    let path = &e.project.assets;
    let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    manifest["assets"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id":"scene.main","kind":"scene","source":"scenes/main.scene"}));
    fs::write(path, serde_json::to_vec_pretty(&manifest)?)?;
    for platform in [
        Platform::Portable,
        Platform::Ios,
        Platform::Android,
        Platform::Macos,
        Platform::Windows,
    ] {
        e.project.compile_assets(platform)?;
        e.project.compile_assets(platform)?;
        let compiled = root.join(format!("target/rnkit-studio/{platform:?}.rnp"));
        let mut package = Bundle::open(&compiled)?;
        package.verify_all()?;
        assert_eq!(package.index().records().len(), 2);
        assert_eq!(package.load(id.as_str())?.bytes.len(), 24 * 8 * 4);
        let scene = SceneDocument::parse(&package.load("scene.main")?.bytes)?;
        assert_eq!(scene.sprite_grids()?[&id], [6, 2]);
        assert_eq!(scene.node(layer)?.tilemap()?.unwrap().len(), 2);
    }
    manifest["assets"][0]["texture"]["mobile_max_edge"] = serde_json::json!(4);
    fs::write(path, serde_json::to_vec_pretty(&manifest)?)?;
    for platform in [Platform::Ios, Platform::Android] {
        let file = root.join(format!("target/rnkit-studio/{platform:?}.rnp"));
        let saved = fs::read(&file)?;
        let error = format!("{:#}", e.project.compile_assets(platform).unwrap_err());
        assert!(
            error.contains("6×2") && error.contains("image.tiles"),
            "{error}"
        );
        assert_eq!(saved, fs::read(file)?);
    }
    e.project.compile_assets(Platform::Windows)?;
    Ok(())
}

#[test]
fn a_picture_on_a_3d_shape_brings_its_material_and_undoes_at_once() {
    use rnkit_game::scene::{Primitive, Shape, Surface3D};
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    let id = e.add(Some(Shape::Box), false).unwrap();
    let before = e.history().scene().bytes().unwrap();
    let library = [
        "brick_color",
        "brick_normal",
        "brick_arm",
        "brick_normal_2k",
        "wood_normal",
        "hero",
    ];
    let count = e
        .place_surface("brick_color".parse().unwrap(), id, library)
        .unwrap();
    assert_eq!(count, 3);
    let read = |e: &Editor| {
        let node = e.history().scene().node(id).unwrap();
        let surface: Surface3D = node.read(Surface3D::KEY).unwrap().unwrap();
        let shape: Primitive = node.read(Primitive::KEY).unwrap().unwrap();
        (surface, shape)
    };
    let (surface, shape) = read(&e);
    let names: Vec<_> = surface.images().map(|(id, _)| id.to_string()).collect();
    assert_eq!(names, ["brick_color", "brick_normal", "brick_arm"]);
    assert_eq!(shape.color, [255; 3], "the default blue would tint it");
    e.undo().unwrap();
    assert_eq!(e.history().scene().bytes().unwrap(), before);
    // A picture with any other name becomes the color.
    assert_eq!(
        e.place_surface("hero".parse().unwrap(), id, library)
            .unwrap(),
        1
    );
    assert_eq!(read(&e).0.images().count(), 1);
    // The 2D view still makes a sprite of it.
    e.rig.mode = ViewMode::Planar;
    assert!(!e.takes_surface(id));
}
