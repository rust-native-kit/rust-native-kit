//! Scene authoring tools for RNKit projects.
use anyhow::{Result, ensure};
use clap::Parser;
use rnkit_game::{prelude::TickRate, scene::Shape};
use rnkit_studio::{Editor, Project, ViewMode};
use std::path::PathBuf;
#[path = "navigation_check.rs"]
mod navigation_check;
#[derive(Parser)]
#[command(about = "Edit a project scene or validate its built-in runtime without a window")]
pub(crate) struct Options {
    /// A project directory, Cargo.toml, game.json, .scene or .prefab file.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Choose a project in the window, or make a new one.
    #[cfg(all(any(windows, target_os = "macos"), feature = "desktop"))]
    #[arg(long, conflicts_with_all = ["check", "create", "recover", "import_assets", "build_host"])]
    pub(crate) start: bool,
    /// Initial camera.
    #[arg(long,value_parser=["2d","3d"])]
    dimension: Option<String>,
    /// Preview simulation frequency. Independent of the display.
    #[arg(long,value_parser=["60","120"])]
    hz: Option<String>,
    /// Validate the scene and preview without opening a window.
    #[arg(long)]
    pub(crate) check: bool,
    /// Enter the project's game as soon as the editor is ready.
    #[cfg(all(
        feature = "project-runtime",
        feature = "desktop",
        any(target_os = "macos", windows)
    ))]
    #[arg(long, conflicts_with_all=["build_host","check"])]
    pub(crate) play: bool,
    /// Build the native desktop files without opening a window or touching a project.
    #[cfg(all(any(windows, target_os = "macos"), feature = "desktop"))]
    #[arg(long, conflicts_with_all = ["check", "create", "recover", "import_assets"])]
    pub(crate) build_host: bool,
    /// Create a new scene with one editable primitive. Never overwrites a file.
    #[arg(long, conflicts_with = "recover")]
    create: bool,
    /// Load the last recovery document as an undoable edit.
    #[arg(long)]
    recover: bool,
    /// Validate and build the asset manifest for the portable target.
    #[arg(long)]
    import_assets: bool,
}

#[cfg(all(target_os = "macos", feature = "desktop"))]
impl Options {
    /// Launch Services sets a different working directory. Resolve the
    /// user's path once before handing the command line to the bundle.
    pub(crate) fn window_args(&self) -> Result<Vec<std::ffi::OsString>> {
        let mut args = vec![
            "--project".into(),
            std::path::absolute(&self.project)?.into_os_string(),
        ];
        for (flag, value) in [("--dimension", &self.dimension), ("--hz", &self.hz)] {
            if let Some(value) = value {
                args.push(flag.into());
                args.push(value.into());
            }
        }
        for (on, flag) in [
            #[cfg(feature = "project-runtime")]
            (self.play, "--play"),
            (self.start, "--start"),
            (self.create, "--create"),
            (self.recover, "--recover"),
            (self.import_assets, "--import-assets"),
        ] {
            if on {
                args.push(flag.into());
            }
        }
        Ok(args)
    }
}

/// The editor for a project that was chosen in the window.
#[cfg(all(any(windows, target_os = "macos"), feature = "desktop"))]
pub(crate) fn editor(dir: &std::path::Path) -> Result<Editor> {
    let options = Options::try_parse_from([
        std::ffi::OsStr::new("studio"),
        "--project".as_ref(),
        dir.as_ref(),
    ])?;
    prepare(options)?.ok_or_else(|| anyhow::anyhow!("Cannot open {}", dir.display()))
}

pub(crate) fn prepare(opt: Options) -> Result<Option<Editor>> {
    prepare_with(opt, |_| Ok(None))
}

pub(crate) fn prepare_with(
    opt: Options,
    check_game: impl FnOnce(&Editor) -> Result<Option<serde_json::Value>>,
) -> Result<Option<Editor>> {
    let project = Project::open(opt.project)?;
    let mode = match opt.dimension.as_deref() {
        Some("2d") => ViewMode::Planar,
        Some("3d") => ViewMode::Spatial,
        _ => project.mode.unwrap_or(ViewMode::Spatial),
    };
    let rate = match opt.hz.as_deref() {
        Some("120") => TickRate::HZ_120,
        Some("60") => TickRate::HZ_60,
        _ => project.rate.unwrap_or_default(),
    };
    if opt.create {
        ensure!(
            !project.file.try_exists()?,
            "Scene already exists at {}",
            project.file.display()
        );
        ensure!(
            !project.recovery.try_exists()?,
            "A draft exists at {}. Open with --recover first",
            project.recovery.display()
        );
        let mut history = project.history()?;
        history.edit("Create scene", |e| {
            let shape = if mode == ViewMode::Planar {
                Shape::Rectangle
            } else {
                Shape::Box
            };
            let id = e.insert(format!("{shape:?}"), None)?;
            let p = rnkit_game::scene::Primitive::new(shape, rnkit_studio::PALETTE[0]);
            e.node(id)?.set(rnkit_game::scene::Primitive::KEY, p)?;
            Ok(())
        })?;
        history.save(&project.file)?;
    }
    ensure!(
        !opt.check || opt.recover || project.file.is_file(),
        "No scene at {}. Use --create to start one",
        project.file.display()
    );
    let mut editor = Editor::open(project, mode, rate)?;
    if opt.recover {
        editor.recover(&editor.project.recovery.clone())?;
    }
    // Check the scene before allowing a failed project to replace a
    // previously working portable bundle.
    let media = opt
        .check
        .then(|| -> Result<_> {
            let scene = editor.history().scene();
            Ok((
                editor.project.check_audio(scene)?,
                editor.project.check_sprites(scene)?,
                editor.project.check_models(scene)?,
            ))
        })
        .transpose()?;
    let runtime = if opt.check {
        check_game(&editor)?
    } else {
        None
    };
    if opt.import_assets {
        eprintln!(
            "{}",
            editor
                .project
                .compile_assets(rnkit_game::assets::Platform::Portable)?
        );
    }
    if let Some((audio, sprites, models)) = media {
        editor.play()?;
        let mut navigation = editor
            .player()
            .has_tile_navigation()
            .then(navigation_check::Summary::default);
        let mut floors = editor
            .player()
            .has_floor_navigation()
            .then(navigation_check::Summary::floor);
        for _ in 0..rate.hz() {
            editor.advance(Default::default());
            if let Some(report) = &mut navigation {
                report.observe(&editor);
            }
            if let Some(report) = &mut floors {
                report.observe(&editor);
            }
        }
        editor.pause()?;
        ensure!(
            editor.player().ticks() == rate.hz() as u64,
            "Preview tick mismatch"
        );
        let player = editor.play_character().and_then(|id| {
            let character = editor.player().character(id)?;
            let state = character.state();
            Some(serde_json::json!({
                "node":id.0, "mode":character.settings().mode,
                "grounded":state.grounded, "last_land":state.last_land,
                "velocity":state.velocity.to_array()
            }))
        });
        let omitted = editor.player().omitted_components().to_vec();
        let emitters = editor.player().sound_sources().count();
        let listener = editor.player().sound_listener().map(|id| id.0);
        let assets = editor
            .project
            .manifest()?
            .map(|m| m.assets.len())
            .unwrap_or_default();
        editor.stop();
        let catalog = editor.project.catalog();
        let inspector = editor.inspector_catalog();
        let fields = editor
            .history()
            .scene()
            .nodes()
            .map(|(_, n)| {
                n.components
                    .keys()
                    .filter(|key| inspector.get(key).is_some())
                    .count()
            })
            .sum::<usize>();
        let attached = editor
            .history()
            .scene()
            .nodes()
            .map(|(_, n)| {
                n.components
                    .keys()
                    .filter(|key| catalog.get(key).is_some())
                    .count()
            })
            .sum::<usize>();
        let physics = editor.history().scene().physics_summary()?;
        let [bodies_2d, bodies_3d] = physics.bodies;
        let [characters_2d, characters_3d] = physics.characters;
        let mut result = serde_json::json!({
            "file":editor.project.file,"nodes":editor.history().scene().nodes().len(),
            "preview_ticks":rate.hz(),"dimension":if mode==ViewMode::Planar{"2d"}else{"3d"},
            "omitted_components":omitted,"assets":assets,
            "component_types":catalog.iter().len(),"editable_components":attached,
            "inspector_types":inspector.iter().len(),"inspector_components":fields,
            "widgets":editor.player().ui().len(),
            "bodies_2d":bodies_2d,"bodies_3d":bodies_3d,
            "characters_2d":characters_2d,"characters_3d":characters_3d,
            "local_player":player, "support_issues":physics.support_issues,
            "models_3d":models.files, "model_triangles":models.triangles, "model_vertices":models.vertices, "model_texture_bytes":models.texture_bytes,
            "sprite_images":sprites.count,"sprite_decoded_bytes":sprites.decoded_bytes,
            "sound_sources":emitters,"sound_clips":audio.count,"sound_pcm_bytes":audio.pcm_bytes,
            "sound_listener":listener,"prefabs":editor.project.prefabs()?.len(),
            "unsaved":editor.history().dirty()
        });
        if let Some(navigation) = navigation {
            result["tile_navigation"] = serde_json::to_value(navigation)?;
        }
        if let Some(floors) = floors {
            result["floor_navigation"] = serde_json::to_value(floors)?;
        }
        if let Some(info) = runtime {
            result["project_game"] = info;
        }
        println!("{result}");
        return Ok(None);
    }
    Ok(Some(editor))
}
