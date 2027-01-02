use super::*;
use serde_json::{Value, json};

struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
    list: PathBuf,
    options: Options,
}
impl Project {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        fs::create_dir(&root).unwrap();
        let list = root.join("inputs.json");
        let options = Options::new(Platform::Macos, root.join("out/game.rnp"));
        Self {
            _dir: dir,
            root,
            list,
            options,
        }
    }
    fn manifest(&self, entries: Value) {
        fs::write(
            &self.list,
            serde_json::to_vec(&json!({"version":1,"assets":entries})).unwrap(),
        )
        .unwrap();
    }
    fn run(&self) -> io::Result<Report> {
        build(&self.list, &self.options)
    }
    fn read(&self) -> Vec<u8> {
        fs::read(&self.options.output).unwrap()
    }
}
fn names(ids: &[AssetId]) -> Vec<&str> {
    ids.iter().map(AssetId::as_str).collect()
}
#[test]
fn scene_infers_dependencies_and_rebuilds_only_dependents() {
    let mut p = Project::new();
    let mut scene = SceneDocument::new("Start").unwrap();
    scene
        .edit(|edit| {
            let id = edit.insert("Courier", None)?;
            edit.node(id)?
                .set("material", json!({"lookup":{"$asset":"skin"}}))?;
            Ok(())
        })
        .unwrap();
    fs::write(p.root.join("map.scene"), scene.bytes().unwrap()).unwrap();
    fs::write(p.root.join("a"), b"red").unwrap();
    fs::write(p.root.join("music"), b"metadata").unwrap();
    let inputs = |name: &str| {
        json!([
            {"id":"scene","kind":"scene","source":"map.scene"},
            {"id":"skin","kind":"data","source":name},
            {"id":"music","kind":"data","source":"music"},
            {"id":"level","kind":"data","source":name,"dependencies":["scene"]},
        ])
    };
    p.manifest(inputs("a"));
    let first = p.run().unwrap();
    assert_eq!(first.converted.len(), 4);
    let bytes = p.read();
    let before = Bundle::from_bytes(&bytes).unwrap();
    let ids = before.index().plan(&["level".parse().unwrap()]).unwrap();
    assert_eq!(names(&ids), ["skin", "scene", "level"]);
    fs::rename(p.root.join("a"), p.root.join("b")).unwrap();
    let mut moved = inputs("b");
    moved.as_array_mut().unwrap().reverse();
    p.manifest(moved);
    p.options.jobs = 1;
    let second = p.run().unwrap();
    assert!(second.unchanged);
    assert_eq!(second.reused.len(), 4);
    assert_eq!(bytes, p.read());
    fs::write(p.root.join("b"), b"blue").unwrap();
    let third = p.run().unwrap();
    assert_eq!(names(&third.reused), ["music"]);
    assert_eq!(names(&third.converted), ["skin", "scene", "level"]);
    assert_ne!(p.read(), bytes);
    p.options.platform = Platform::Ios;
    assert_eq!(p.run().unwrap().converted.len(), 4);
}
#[test]
fn damaged_cache_and_damaged_outputs_self_heal() {
    let p = Project::new();
    fs::write(p.root.join("map"), [1; 5120]).unwrap();
    p.manifest(json!([{"id":"world","kind":"data","source":"map"}]));
    p.run().unwrap();
    let original = p.read();
    let package = Bundle::from_bytes(&original).unwrap();
    let rec = package.index().get("world").unwrap();
    assert_eq!(rec.codec, Compression::Zlib);
    for suffix in ["bin", "json"] {
        let path = p
            .options
            .cache
            .join(format!("{}.{suffix}", rec.fingerprint));
        let mut data = fs::read(&path).unwrap();
        let middle = data.len() / 2;
        data[middle] ^= 1;
        fs::write(path, data).unwrap();
        let result = p.run().unwrap();
        assert_eq!(names(&result.converted), ["world"]);
        assert!(result.unchanged);
    }
    for index in [10, original.len() - 1] {
        let mut bad = original.clone();
        bad[index] ^= 1;
        fs::write(&p.options.output, bad).unwrap();
        let patched = p.run().unwrap();
        assert!(!patched.unchanged);
        assert_eq!(names(&patched.reused), ["world"]);
        assert_eq!(original, p.read());
    }
}
#[test]
fn failures_preserve_manifest_sources_and_published_package() {
    let p = Project::new();
    let file = p.root.join("map");
    fs::write(&file, b"old").unwrap();
    fs::write(p._dir.path().join("elsewhere"), b"private").unwrap();
    p.manifest(json!([{"id":"a","kind":"data","source":"map"}]));
    p.run().unwrap();
    let old = p.read();
    for bad in [
        json!([{"id":"a","kind":"data","source":"map","dependencies":["a"]}]),
        json!([{"id":"a","kind":"data","source":"map","dependencies":["missing"]}]),
        json!([{"id":"a","kind":"data","source":"map"},{"id":"a","kind":"data","source":"map"}]),
        json!([{"id":"a","kind":"texture","source":"map"}]),
        json!([{"id":"a","kind":"data","source":"out/game.rnp"}]),
        json!([{"id":"a","kind":"data","source":"../elsewhere"}]),
        json!([{"id":"a","kind":"data","source":"inputs.json"}]),
        json!([{"id":"a","kind":"data","source":"out/game.rnp.lock"}]),
    ] {
        p.manifest(bad);
        assert!(p.run().is_err());
        assert_eq!(p.read(), old);
    }
    p.manifest(json!([{"id":"a","kind":"data","source":"map"}]));
    let saved = fs::read(&p.list).unwrap();
    let bad = Options {
        cache: p.root.clone(),
        ..p.options.clone()
    };
    assert!(build(&p.list, &bad).is_err());
    for output in [&file, &p.list] {
        assert!(build(&p.list, &Options::new(Platform::Ios, output)).is_err());
    }
    assert_eq!(fs::read(&p.list).unwrap(), saved);
    assert_eq!(fs::read(file).unwrap(), b"old");
    assert_eq!(p.read(), old);
}
#[test]
fn mobile_limit_preserves_gamma_and_full_mip_chain() {
    let mut p = Project::new();
    let image = image::RgbaImage::from_fn(4, 2, |x, _| {
        let c = ((x % 2) * 255) as u8;
        image::Rgba([c, c, c, 255])
    });
    image.save(p.root.join("card.png")).unwrap();
    p.manifest(
        json!([{"id":"card","kind":"texture","source":"card.png","texture":{"mobile_max_edge":2}}]),
    );
    for (plat, w, h, mips) in [(Platform::Windows, 4, 2, 3), (Platform::Android, 2, 1, 2)] {
        p.options.platform = plat;
        p.run().unwrap();
        let mut bundle = Bundle::open(&p.options.output).unwrap();
        let card = bundle.load("card").unwrap();
        assert_eq!(
            card.payload,
            Payload::Rgba8 {
                width: w,
                height: h,
                mips,
                srgb: true,
                nearest: false
            }
        );
        assert_eq!(&card.bytes[card.bytes.len() - 4..], &[188, 188, 188, 255]);
    }
}

#[test]
fn sprite_requires_a_texture_large_enough_on_every_target_including_cached_images() {
    let mut p = Project::new();
    image::RgbaImage::new(8, 4)
        .save(p.root.join("hero.png"))
        .unwrap();
    let scene =
        |columns: u16| {
            fs::write(p.root.join("scene.json"),serde_json::to_vec(&json!({
            "name":"scene","version":1,"next_id":2,"nodes":{"1":{"name":"Actor","components":{
                "rnkit.sprite":{"image":{"$asset":"hero"},"columns":columns,"rows":2}
            }}}
        })).unwrap()).unwrap();
        };
    let image =
        json!({"id":"hero","kind":"texture","source":"hero.png","texture":{"mobile_max_edge":4}});
    let level = json!({"id":"main","kind":"scene","source":"scene.json"});
    scene(4);
    p.manifest(json!([level, image]));
    let doc = SceneDocument::load(p.root.join("scene.json")).unwrap();
    let planned = check_scene_sprites(&p.root, &p.list, &doc, false).unwrap();
    assert_eq!(
        planned,
        check_scene_sprites(&p.root, &p.list, &doc, true).unwrap()
    );
    assert_eq!(
        (planned.count, planned.decoded_bytes),
        (1, 4 * (8 * 4 + 4 * 2 + 2 + 1))
    );
    let png = fs::read(p.root.join("hero.png")).unwrap();
    fs::write(p.root.join("hero.png"), b"corrupt").unwrap();
    let reason = check_scene_sprites(&p.root, &p.list, &doc, true)
        .unwrap_err()
        .to_string();
    assert!(reason.contains("hero.png"), "{reason}");
    fs::write(p.root.join("hero.png"), png).unwrap();
    p.options.platform = Platform::Android;
    p.run().unwrap();
    let before = fs::read(&p.options.output).unwrap();
    scene(8);
    let error = p.run().unwrap_err().to_string();
    assert!(error.contains("hero") && error.contains("4×2"), "{error}");
    assert_eq!(before, fs::read(&p.options.output).unwrap());
    p.options.platform = Platform::Windows;
    p.run().unwrap();
    p.manifest(json!([level]));
    assert!(
        p.run()
            .unwrap_err()
            .to_string()
            .contains("Missing sprite texture hero")
    );
    p.manifest(json!([level,{"id":"hero","kind":"scene","source":"scene.json"}]));
    assert!(
        p.run()
            .unwrap_err()
            .to_string()
            .contains("requires a texture")
    );
}

#[test]
fn packaged_audio_reaches_a_mixer_and_invalid_rebuild_keeps_the_last_package() {
    use rnkit_game_audio::{Bus, SoundBank};
    let p = Project::new();
    // Mono 48 kHz, sixteen signed PCM samples, with digital silence at both ends.
    let mut wav = b"RIFF\x44\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0data\x20\0\0\0".to_vec();
    wav.resize(44 + 32, 0);
    wav[46..48].copy_from_slice(&8192i16.to_le_bytes());
    fs::write(p.root.join("probe.wav"), &wav).unwrap();
    p.manifest(json!([
        {"id":"ui.tap","source":"probe.wav","kind":"audio"},
        {"id":"data","source":"probe.wav","kind":"data"}
    ]));
    p.run().unwrap();
    let previous = p.read();
    let mut bundle = Bundle::from_bytes(&previous).unwrap();
    assert!(bundle.load("data").unwrap().into_clip(16).is_err());
    assert!(
        bundle
            .load("data")
            .unwrap()
            .into_looping_track(1024)
            .is_err()
    );
    assert!(bundle.load("ui.tap").unwrap().into_clip(15).is_err());
    let key = rnkit_game_assets::AssetId::new("ui.tap").unwrap();
    let files =
        rnkit_game_assets::sound_paths(&p.root, &p.list, [key.clone(), key.clone()]).unwrap();
    assert_eq!(files.len(), 1);
    let mut budget = rnkit_game_assets::ClipBudget {
        clips_left: 2,
        pcm_bytes_left: 256,
        max_file_bytes: 128,
        max_frames_per_clip: 16,
    };
    let original = budget;
    assert!(
        budget
            .load_bundle(
                &mut bundle,
                &rnkit_game_assets::AssetId::new("data").unwrap()
            )
            .is_err()
    );
    assert_eq!(budget, original);
    budget.max_file_bytes = 32;
    assert!(budget.load_bundle(&mut bundle, &key).is_err());
    assert!(budget.load_file(&files[&key]).is_err());
    budget = original;
    budget.pcm_bytes_left = 127;
    assert!(budget.load_bundle(&mut bundle, &key).is_err());
    assert_eq!(budget.pcm_bytes_left, 127);
    budget = original;
    let from_file = budget.load_file(&files[&key]).unwrap();
    let from_bundle = budget.load_bundle(&mut bundle, &key).unwrap();
    assert_eq!(from_file.bytes(), from_bundle.bytes());
    assert_eq!((budget.pcm_bytes_left, budget.clips_left), (0, 0));
    assert!(budget.load_file(&files[&key]).is_err());
    let clip = bundle.load("ui.tap").unwrap().into_clip(16).unwrap();
    assert_eq!((clip.rate(), clip.frames(), clip.bytes()), (48000, 16, 128));
    let track = bundle
        .load("ui.tap")
        .unwrap()
        .into_looping_track(2048)
        .unwrap();
    assert_eq!(track.rate(), 48000);
    let mut bank = SoundBank::default();
    let tap = bank.add(clip, 1);
    bank.stream(track);
    let (control, mut mixer) = bank.mixer(2);
    control.play(tap.on(Bus::Ui)).unwrap();
    let (mut left, mut right) = ([0.; 128], [0.; 128]);
    mixer.mix(48000, &mut left, &mut right);
    assert!(left[1] > 0.);
    assert_eq!(left, right);
    assert_eq!(control.stats().active, 0);
    fs::write(p.root.join("probe.wav"), &wav[..wav.len() - 2]).unwrap();
    assert!(p.run().is_err());
    assert_eq!(p.read(), previous);
}

fn silence(frames: usize) -> Vec<u8> {
    let mut wav=b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0data\0\0\0\0".to_vec();
    wav.resize(44 + 2 * frames, 0);
    wav[4..8].copy_from_slice(&((36 + 2 * frames) as u32).to_le_bytes());
    wav[40..44].copy_from_slice(&((2 * frames) as u32).to_le_bytes());
    wav
}

#[test]
fn only_builtin_short_clips_use_the_scene_budget_even_when_the_cache_is_warm() {
    let p = Project::new();
    let manifest = |kind: &str| {
        p.manifest(json!([
            {"id":"main","kind":"scene","source":"level.scene"},
            {"id":"hit","kind":kind,"source":"hit.wav"},
            {"id":"radio","kind":"audio","source":"theme.wav"}
        ]))
    };
    manifest("audio");
    fs::write(p.root.join("hit.wav"), silence(512)).unwrap();
    fs::write(p.root.join("theme.wav"), silence(480_001)).unwrap();
    let mut doc = json!({"version":1,"name":"scene","next_id":3,"nodes":{
        "1":{"name":"Root","components":{"rnkit.audio_source":{"clip":{"$asset":"hit"}},"custom.track":{"$asset":"radio"}}},
        "2":{"name":"Alias","components":{"rnkit.audio_source":{"clip":{"$asset":"hit"}}}}
    }});
    let save = |doc: &Value| fs::write(p.root.join("level.scene"), doc.to_string()).unwrap();
    save(&doc);
    let package = || build_for_scene(&p.list, &p.options, "main");
    let (_, usage) = package().unwrap();
    assert_eq!(
        usage,
        SceneClips {
            count: 1,
            pcm_bytes: 4096
        }
    );
    let good = p.read();
    assert!(package().unwrap().0.unchanged);
    manifest("data");
    assert!(package().unwrap_err().to_string().contains("hit"));
    assert_eq!(p.read(), good);
    manifest("audio");
    doc["nodes"]["2"]["components"]["rnkit.audio_source"]["clip"]["$asset"] = json!("radio");
    save(&doc);
    assert!(package().unwrap_err().to_string().contains("radio"));
    assert_eq!(p.read(), good);
    // A custom importer may treat "radio" as a stream. A cache hit from
    // that importer must never skip validation for a scene player.
    p.run().unwrap();
    let custom = p.read();
    assert_ne!(custom, good);
    assert!(package().unwrap_err().to_string().contains("radio"));
    assert_eq!(p.read(), custom);
}

#[test]
fn check_scene_clips_matches_stereo_size_per_id_and_recovers_after_bad_input() {
    let p = Project::new();
    let path = p.root.join("clip.wav");
    let files = |n| {
        (0..n)
            .map(|i| (AssetId::new(format!("clip-{i:03}")).unwrap(), path.clone()))
            .collect()
    };
    fs::write(&path, silence(480_000)).unwrap();
    assert_eq!(
        check_scene_clips(&files(8)).unwrap().pcm_bytes,
        8 * 480_000 * 8
    );
    assert!(
        check_scene_clips(&files(9))
            .unwrap_err()
            .to_string()
            .contains("clip-008")
    );
    fs::write(&path, silence(16)).unwrap();
    assert_eq!(
        check_scene_clips(&files(256)).unwrap().pcm_bytes,
        256 * 16 * 8
    );
    assert!(
        check_scene_clips(&files(257))
            .unwrap_err()
            .to_string()
            .contains("clip-256")
    );
    let mut budget = rnkit_game_assets::ClipBudget {
        pcm_bytes_left: 16 * 8,
        clips_left: 1,
        ..Default::default()
    };
    let saved = budget;
    fs::write(&path, silence(17)).unwrap();
    assert!(budget.check_file(&path).is_err());
    assert_eq!(budget, saved);
    fs::write(&path, silence(16)).unwrap();
    budget.check_file(&path).unwrap();
    assert_eq!((budget.pcm_bytes_left, budget.clips_left), (0, 0));
}

#[test]
fn invalid_entry_component_settings_and_listeners_never_reach_the_package() {
    let p = Project::new();
    p.manifest(json!([
        {"id":"main","kind":"scene","source":"level.scene"},
        {"id":"hit","kind":"audio","source":"hit.wav"}
    ]));
    fs::write(p.root.join("hit.wav"), silence(32)).unwrap();
    let mut doc = json!({"version":1,"name":"scene","next_id":3,"nodes":{
        "1":{"name":"Root","components":{"rnkit.audio_source":{"clip":{"$asset":"hit"}},"rnkit.audio_listener":{}}},
        "2":{"name":"Other","components":{}}
    }});
    let run = |doc: &Value, entry: &str| {
        fs::write(p.root.join("level.scene"), doc.to_string()).unwrap();
        build_for_scene(&p.list, &p.options, entry)
    };
    run(&doc, "main").unwrap();
    let package = p.read();
    for entry in ["missing", "hit"] {
        assert!(run(&doc, entry).unwrap_err().to_string().contains(entry));
    }
    for bad in [
        json!({"gain":5}),
        json!({"bus":"wrong"}),
        json!({"near":3,"far":1}),
        json!({"loopin":true}),
    ] {
        doc["nodes"]["1"]["components"]["rnkit.audio_source"]["settings"] = bad;
        assert!(run(&doc, "main").is_err());
        assert_eq!(p.read(), package);
    }
    doc["nodes"]["1"]["components"]["rnkit.audio_source"]["settings"] = json!({});
    doc["nodes"]["2"]["components"]["rnkit.audio_listener"] = json!({});
    assert!(
        run(&doc, "main")
            .unwrap_err()
            .to_string()
            .contains("listener")
    );
    assert_eq!(p.read(), package);
}

fn component_def(max: i32) -> Value {
    json!({"version":1, "components":{
        "demo.motor": {
            "label":"Motor", "defaults":{"speed":1},
            "fields":[{"key":"speed","kind":"integer","min":0,"max":max}]
        }
    }})
}

fn component_doc() -> SceneDocument {
    let mut scene = SceneDocument::new("Motor").unwrap();
    scene
        .edit(|edit| {
            let id = edit.insert("Motor", None)?;
            let node = edit.node(id)?;
            node.set("demo.motor", json!({"speed":9,"internal":true}))?;
            node.set("unknown", json!({"items":["opaque"]}))?;
            Ok(())
        })
        .unwrap();
    scene
}

#[test]
fn catalog_checks_scene_and_prefab_before_reusing_the_bundle() {
    for kind in ["scene", "prefab"] {
        let p = Project::new();
        let catalog = p.root.join(ComponentCatalog::FILE_NAME);
        component_doc().save(p.root.join("motor.scene")).unwrap();
        p.manifest(json!([{"id":"motor","kind":kind,"source":"motor.scene"}]));
        p.run().unwrap();
        let original = p.read();
        // A definition added after the cache has been populated must still
        // be enforced. It never changes the bytes of a compatible artifact.
        fs::write(&catalog, component_def(4).to_string()).unwrap();
        let error = p.run().unwrap_err().to_string();
        assert!(
            error.contains("demo.motor") && error.contains("speed"),
            "{error}"
        );
        assert_eq!(original, p.read());
        fs::write(&catalog, b"{").unwrap();
        let error = p.run().unwrap_err().to_string();
        assert!(error.contains(ComponentCatalog::FILE_NAME));
        assert_eq!(original, p.read());
        fs::write(&catalog, component_def(10).to_string()).unwrap();
        let report = p.run().unwrap();
        assert!(report.unchanged && report.converted.is_empty());
        assert_eq!(names(&report.reused), ["motor"]);
        assert_eq!(original, p.read());
    }
}

#[test]
fn explicit_project_root_governs_nested_manifest_and_output_paths() {
    let mut p = Project::new();
    let inputs = p.root.join("art");
    fs::create_dir(&inputs).unwrap();
    p.list = inputs.join("assets.json");
    component_doc().save(inputs.join("motor.scene")).unwrap();
    p.manifest(json!([{"id":"main","kind":"scene","source":"motor.scene"}]));
    p.run().unwrap();
    let original = p.read();
    let catalog = p.root.join(ComponentCatalog::FILE_NAME);
    fs::write(&catalog, component_def(4).to_string()).unwrap();
    for scene in [None, Some("main")] {
        let err = build_project(&p.root, &p.list, &p.options, scene)
            .unwrap_err()
            .to_string();
        assert!(err.contains("speed"), "{err}");
    }
    let other = Project::new();
    assert!(build_project(&other.root, &p.list, &p.options, None).is_err());
    assert_eq!(original, p.read());
    fs::write(&catalog, component_def(10).to_string()).unwrap();
    assert!(
        build_project(&p.root, &p.list, &p.options, Some("main"))
            .unwrap()
            .0
            .unchanged
    );
    for name in [ComponentCatalog::FILE_NAME, "GAME.COMPONENTS.JSON"] {
        let conflict = Options::new(Platform::Macos, p.root.join(name));
        assert!(build_project(&p.root, &p.list, &conflict, None).is_err());
    }
    assert_eq!(
        fs::read_to_string(&catalog).unwrap(),
        component_def(10).to_string()
    );
    fs::remove_file(&catalog).unwrap();
    p.options.cache = catalog.join("cache");
    assert!(build_project(&p.root, &p.list, &p.options, None).is_err());
    assert!(!catalog.exists());
    assert_eq!(original, p.read());
}

#[path = "../../../crates/rnkit-game-assets/tests/fixtures/crystal.rs"]
mod crystal;

#[test]
fn revalidate_changed_model_selections_on_cache_hits_and_preserve_last_package() {
    use rnkit_game_scene::{Model3D, ModelPlayback};
    let p = Project::new();
    let glb = crystal::glb();
    let info = rnkit_game_assets::inspect_glb(&glb).unwrap();
    fs::write(p.root.join("stone.glb"), &glb).unwrap();
    let tile = AssetId::new("stone").unwrap();
    let mut doc = SceneDocument::new("Jewels").unwrap();
    let id = doc
        .edit(|edit| {
            let first = edit.insert("First", None)?;
            let second = edit.insert("Second", None)?;
            let mut model = Model3D::from_info(tile.clone(), &info).unwrap();
            edit.node(first)?.set(Model3D::KEY, &model)?;
            model.clip = 1;
            edit.node(second)?.set(Model3D::KEY, &model)?;
            Ok(second)
        })
        .unwrap();
    let path = p.root.join("main.scene");
    doc.save(&path).unwrap();
    let entries = |kind: &str| {
        json!([
            {"id":"main","kind":"scene","source":"main.scene"},
            {"id":"stone","kind":kind,"source":"stone.glb","compress":true}
        ])
    };
    p.manifest(entries("glb"));
    for decode in [false, true] {
        let budget = check_scene_models(&p.root, &p.list, &doc, decode).unwrap();
        assert_eq!(budget.files, 1);
        assert_eq!(budget.source_bytes, glb.len());
        assert_eq!(budget.vertices, if decode { 6 } else { 0 });
    }
    let built = p.run().unwrap();
    assert_eq!(built.models, 2);
    let cached = p.run().unwrap();
    assert!(cached.unchanged && cached.converted.is_empty());
    assert_eq!(cached.models, 2);
    let package = p.read();
    let bundle = Bundle::from_bytes(&package).unwrap();
    assert_eq!(
        names(&bundle.index().get("main").unwrap().dependencies),
        ["stone"]
    );
    assert_eq!(bundle.index().get("stone").unwrap().payload, Payload::Glb);
    doc.edit(|edit| {
        let mut model = Model3D::new(tile.clone());
        model.scene = 1;
        model.playback = ModelPlayback::Loop;
        model.clip = 3;
        edit.node(id)?.set(Model3D::KEY, model)?;
        Ok(())
    })
    .unwrap();
    doc.save(&path).unwrap();
    let msg = p.run().unwrap_err().to_string();
    assert!(
        msg.contains("Second")
            && msg.contains("main.scene")
            && msg.contains("stone")
            && msg.contains("3"),
        "{msg}"
    );
    assert_eq!(p.read(), package);
    p.manifest(entries("data"));
    let msg = p.run().unwrap_err().to_string();
    assert!(msg.contains("stone") && msg.contains("GLB"), "{msg}");
    assert_eq!(p.read(), package);
    p.manifest(entries("glb"));
    fs::write(p.root.join("stone.glb"), b"glTF").unwrap();
    assert!(p.run().unwrap_err().to_string().contains("stone.glb"));
    assert_eq!(p.read(), package);
}

#[test]
fn seekable_terrain_remains_raw_resolves_sheets_and_verifies_before_replacing_output()
-> io::Result<()> {
    use rnkit_game_scene::{TileArchive, TileMap2D, TileRect, TileSheet};
    let mut p = Project::new();
    let src = p.root.join("world.rntiles");
    let mut layer = TileMap2D::default();
    layer
        .set_sheet(Some(
            TileSheet::new("ground".parse().unwrap(), 8, 2).unwrap(),
        ))
        .unwrap();
    layer.rectangle([-128, -128], [127, 127], 16).unwrap();
    let mut bytes = vec![];
    layer.write_archive(&mut bytes)?;
    fs::write(&src, &bytes)?;
    image::RgbaImage::new(32, 8)
        .save(p.root.join("ground.png"))
        .unwrap();
    let manifest = |edge| {
        json!([
            {"id":"terrain","source":"world.rntiles","kind":"data"},
            {"id":"ground","source":"ground.png","kind":"texture","texture":{"mobile_max_edge":edge}}
        ])
    };
    p.manifest(manifest(32));
    for platform in [
        Platform::Android,
        Platform::Ios,
        Platform::Windows,
        Platform::Macos,
        Platform::Portable,
    ] {
        p.options.platform = platform;
        p.run()?;
        assert!(p.run()?.converted.is_empty());
        let mut bundle = Bundle::open(&p.options.output)?;
        bundle.verify_all()?;
        let record = bundle.index().get("terrain").unwrap();
        assert_eq!(record.codec, Compression::Raw);
        assert_eq!(names(&record.dependencies), ["ground"]);
        let mut archive = TileArchive::from_bundle(bundle, "terrain")?;
        let window = archive.load(TileRect::new([-1, -1], [1, 1]), 4)?;
        assert_eq!(
            (window.map.len(), window.stats.bytes, window.stats.batches),
            (4 * 256, 12, 2)
        );
        assert_eq!(window.map.at([-1, -1]), 16);
    }
    let last = p.read();
    p.options.platform = Platform::Ios;
    p.manifest(manifest(4));
    let error = p.run().unwrap_err().to_string();
    assert!(error.contains("ground") && error.contains("8×2"), "{error}");
    assert_eq!(p.read(), last);
    p.manifest(manifest(32));
    *bytes.last_mut().unwrap() ^= 0x42;
    fs::write(&src, bytes)?;
    let error = p.run().unwrap_err().to_string();
    assert!(
        error.contains("terrain") && error.contains("Checksum"),
        "{error}"
    );
    assert_eq!(p.read(), last);
    Ok(())
}

#[test]
fn surface_images_keep_measurements_and_shrink_in_the_distance() {
    let mut p = Project::new();
    for name in ["wall", "bumps"] {
        image::RgbaImage::from_pixel(8, 8, image::Rgba([128, 128, 255, 255]))
            .save(p.root.join(format!("{name}.png")))
            .unwrap();
    }
    let scene = json!({"name":"scene","version":1,"next_id":2,"nodes":{"1":{"name":"Wall","components":{
        "rnkit.primitive":{},
        "rnkit.surface":{"color_image":{"$asset":"wall"},"normal_image":{"$asset":"bumps"}}
    }}}});
    fs::write(p.root.join("scene.json"), scene.to_string()).unwrap();
    // As Studio imports pictures.
    let picture = |name: &str| {
        json!({"id":name,"kind":"texture","source":format!("{name}.png"),
            "texture":{"nearest":true,"mipmaps":false}})
    };
    let level = json!({"id":"main","kind":"scene","source":"scene.json"});
    p.manifest(json!([level, picture("wall"), picture("bumps")]));
    let doc = SceneDocument::load(p.root.join("scene.json")).unwrap();
    let usage = check_scene_surfaces(&p.root, &p.list, &doc).unwrap();
    assert_eq!(
        (usage.count, usage.decoded_bytes),
        (2, 2 * 4 * (64 + 16 + 4 + 1))
    );
    p.options.platform = Platform::Portable;
    p.run().unwrap();
    let mut bundle = Bundle::open(&p.options.output).unwrap();
    for (name, color) in [("wall", true), ("bumps", false)] {
        let expected = Payload::Rgba8 {
            width: 8,
            height: 8,
            mips: 4,
            srgb: color,
            nearest: false,
        };
        assert_eq!(bundle.load(name).unwrap().payload, expected, "{name}");
    }
    use rnkit_game_assets::blocks::BlockFormat::*;
    for (platform, wall, bumps) in [
        (Platform::Windows, Bc7, Bc5),
        (Platform::Macos, Bc7, Bc5),
        (Platform::Android, Astc4x4, Astc4x4),
        (Platform::Ios, Astc4x4, Astc4x4),
    ] {
        p.options.platform = platform;
        p.run().unwrap();
        let mut bundle = Bundle::open(&p.options.output).unwrap();
        for (name, srgb, format) in [("wall", true, wall), ("bumps", false, bumps)] {
            let file = bundle.load(name).unwrap();
            let expected = Payload::Blocks {
                width: 8,
                height: 8,
                mips: 4,
                srgb,
                format,
            };
            assert_eq!(file.payload, expected, "{platform:?} {name}");
            assert_eq!(file.bytes.len(), (4 + 1 + 1 + 1) * 16);
        }
    }
    p.manifest(json!([level, picture("wall")]));
    let error = p.run().unwrap_err().to_string();
    assert!(error.contains("Surface image bumps"), "{error}");
    let error = check_scene_surfaces(&p.root, &p.list, &doc).unwrap_err();
    assert!(error.to_string().contains("bumps"), "{error}");
}

#[test]
fn a_story_is_packed_with_its_icons_and_checked_as_a_whole() {
    let p = Project::new();
    let write = |name: &str, text: &str| fs::write(p.root.join(name), text).unwrap();
    image::RgbaImage::new(4, 4)
        .save(p.root.join("gem.png"))
        .unwrap();
    write("items.story", "item gem\n  icon gem_red");
    write("mine.story", "quest dig\n  need gem 1\ntalk a\n  start dig");
    write("en.json", r#"{"dig": "Dig"}"#);
    let asset = |id: &str, kind: &str, source: &str| json!({"id":id,"kind":kind,"source":source});
    let list = vec![
        asset("items", "story", "items.story"),
        asset("mine", "story", "mine.story"),
        asset("texts.en", "texts", "en.json"),
        asset("gem_red", "texture", "gem.png"),
    ];
    p.manifest(json!(list));
    p.run().unwrap();
    let mut bundle = Bundle::open(&p.options.output).unwrap();
    let mine = bundle.load("mine").unwrap();
    assert!(mine.bytes.starts_with(b"quest dig"));
    assert_eq!(bundle.index().get("mine").unwrap().payload, Payload::Story);
    p.manifest(json!(list[..3]));
    let error = p.run().unwrap_err().to_string();
    assert!(error.contains("gem_red"), "{error}");
    p.manifest(json!(list[1..]));
    p.run().unwrap();
    write("mine.story", "talk a\n  start dig");
    let error = p.run().unwrap_err().to_string();
    assert!(error.contains("mine · Line 2"), "{error}");
    write("mine.story", "");
    write("en.json", "[]");
    assert!(p.run().is_err());
}
