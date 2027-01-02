//! Pack a game as an RNKit app that shows nothing else. Purchases,
//! leaderboards, controllers and vibration of Android need its Activity.
use super::*;
use rnkit_build::{Build, Init, Project as App, Starter, Target as Host};

/// What the app is made of.
pub(in crate::package) struct Parts<'a> {
    pub cfg: &'a Config,
    /// Features as `package/feature`.
    pub features: &'a [String],
    /// The variable that names the converted assets, and their file.
    pub pack: Option<(String, PathBuf)>,
}
/// The checkout that this tool was built in. None when it was installed from
/// crates.io, and the app then names versions.
fn kit() -> Option<PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    path.join("crates/rnkit-game/Cargo.toml")
        .is_file()
        .then(|| path.canonicalize().ok())
        .flatten()
}
/// Cargo and Gradle build again what has a newer date.
fn write(path: &Path, data: &[u8]) -> Result<()> {
    if fs::read(path).ok().as_deref() == Some(data) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, data).with_context(|| format!("write {}", path.display()))
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            write(&to, &fs::read(entry.path())?)?;
        }
    }
    Ok(())
}
fn text(value: impl AsRef<str>) -> toml::Value {
    toml::Value::String(value.as_ref().into())
}
fn path(value: &Path) -> Result<toml::Value> {
    let value = value.to_str().context("paths must be UTF-8")?;
    Ok(text(value.replace('\\', "/")))
}
fn table<const N: usize>(items: [(&str, toml::Value); N]) -> toml::Value {
    toml::Value::Table(items.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
/// `1.2` becomes the `1.2.0` that Cargo wants.
fn version(release: &str) -> String {
    let mut parts: Vec<_> = release.split('.').collect();
    parts.resize(3, "0");
    parts
        .iter()
        .map(|p| match p.trim_start_matches('0') {
            "" => "0",
            number => number,
        })
        .collect::<Vec<_>>()
        .join(".")
}
fn manifest(parts: &Parts, kit: Option<&Path>) -> Result<String> {
    let cfg = parts.cfg;
    let (mut own, mut engine) = (Vec::new(), vec![text("native")]);
    for feature in parts.features {
        match feature.split_once('/') {
            Some((package, feature)) if package == cfg.package => own.push(text(feature)),
            Some(("rnkit-game", feature)) => engine.push(text(feature)),
            _ => bail!("cannot pass the feature {feature} to the app"),
        }
    }
    let mut android = cfg.android.clone().unwrap_or_default();
    if let Some(toml::Value::Table(signing)) = android.get_mut("signing")
        && let Some(store) = signing.get_mut("keystore")
        && let Some(name) = store.as_str()
    {
        *store = path(&cfg.root.join(name))?;
    }
    android.entry("shrink").or_insert(true.into());
    android
        .entry("orientation")
        .or_insert(text(match cfg.orientation {
            Orientation::Landscape => "sensorLandscape",
            Orientation::Portrait => "sensorPortrait",
            Orientation::Any => "fullSensor",
        }));
    let mut app = toml::Table::new();
    app.insert("display_name".into(), text(&cfg.title));
    app.insert("id".into(), text(&cfg.bundle_id));
    app.insert("build".into(), i64::from(cfg.build()).into());
    if cfg.icon.is_some() {
        app.insert("icon".into(), text("icon.png"));
    }
    let of = |name: &str| -> Result<(&'static str, toml::Value)> {
        Ok(match kit {
            Some(kit) => ("path", path(&kit.join("crates").join(name))?),
            None => ("version", text(concat!("=", env!("CARGO_PKG_VERSION")))),
        })
    };
    let mut patches = toml::Table::new();
    if let Some(kit) = kit {
        for name in [
            "bevy_render",
            "bevy_shader",
            "bevy_sprite_render",
            "wgpu-hal",
        ] {
            let source = path(&kit.join("vendor/game").join(name))?;
            patches.insert(name.into(), table([("path", source)]));
        }
    }
    let app = table([
        (
            "package",
            table([
                ("name", text(format!("{}-app", cfg.package))),
                ("version", text(version(cfg.release()))),
                ("edition", text("2024")),
                ("publish", false.into()),
                (
                    "metadata",
                    table([(
                        "rnkit",
                        table([
                            ("targets", vec![text("android")].into()),
                            ("app", app.into()),
                            ("permissions", table([("internet", true.into())])),
                            ("android", android.into()),
                        ]),
                    )]),
                ),
            ]),
        ),
        (
            "dependencies",
            table([
                ("rust-native-kit", table([("workspace", true.into())])),
                (
                    "rnkit-game",
                    table([
                        of("rnkit-game")?,
                        ("default-features", false.into()),
                        ("features", engine.into()),
                    ]),
                ),
                (
                    "game",
                    table([
                        ("package", text(&cfg.package)),
                        ("path", path(&cfg.root)?),
                        ("features", own.into()),
                    ]),
                ),
            ]),
        ),
        (
            "workspace",
            table([
                ("members", vec![text("hosts/android")].into()),
                ("default-members", vec![text(".")].into()),
                ("resolver", text("3")),
                (
                    "dependencies",
                    table([("rust-native-kit", table([of("rust-native-kit")?]))]),
                ),
            ]),
        ),
        ("patch", table([("crates-io", patches.into())])),
        (
            "profile",
            table([(
                "release",
                table([
                    ("opt-level", 3.into()),
                    ("strip", text("debuginfo")),
                    ("codegen-units", 16.into()),
                ]),
            )]),
        ),
    ]);
    Ok(toml::to_string(&app)?)
}
/// Write the project of the app. What is already built stays usable.
fn project(parts: &Parts, kit: Option<&Path>, dir: &Path) -> Result<()> {
    let cfg = parts.cfg;
    let name = format!("{}-app", cfg.package);
    let fresh = tempfile::tempdir()?;
    Init {
        directory: &fresh.path().join("app"),
        name: Some(&name),
        id: Some(&cfg.bundle_id),
        targets: &[Host::Android],
        kit,
        ai: false,
    }
    .create_with(Starter::default())?;
    copy(&fresh.path().join("app/hosts"), &dir.join("hosts"))?;
    write(&dir.join("Cargo.toml"), manifest(parts, kit)?.as_bytes())?;
    let source = include_str!("app.rs.in");
    write(&dir.join("src/lib.rs"), source.as_bytes())?;
    if let Some(icon) = &cfg.icon {
        let icon = cfg.root.join(icon);
        let data = fs::read(&icon).with_context(|| format!("read {}", icon.display()))?;
        write(&dir.join("icon.png"), &data)?;
    }
    // The same versions of everything as the game itself.
    let lock = dir.join("Cargo.lock");
    if !lock.exists() {
        let game = metadata(&cfg.root)?.workspace_root.join("Cargo.lock");
        fs::copy(&game, &lock).with_context(|| format!("read {}", game.display()))?;
    }
    Ok(())
}
/// The package with a signature: for a store if the game names its key, or
/// the local one that only tests on a device.
pub(in crate::package) fn bundle(parts: Parts, stage: &Path, output: &Path) -> Result<PathBuf> {
    let cfg = parts.cfg;
    let dir = output.join(&cfg.package).join("app");
    fs::create_dir_all(&dir)?;
    project(&parts, kit().as_deref(), &dir)?;
    // The name of the assets goes to Cargo through the environment.
    let mut command = Command::new(env::current_exe()?);
    command.arg("android-app").arg(&dir);
    if let Some((name, file)) = &parts.pack {
        command.env(name, file);
    }
    execute(&mut command)?;
    let out = dir.join("target/rnkit/android/release");
    if signed(cfg) {
        let built = out.join("App.aab");
        let bundle = stage.join(format!("{}.aab", cfg.bin()));
        fs::copy(&built, &bundle).with_context(|| format!("read {}", built.display()))?;
        return Ok(bundle);
    }
    let apk = stage.join(format!("{}-debug.apk", cfg.bin()));
    super::sign(&out.join("App.apk"), &apk, output)?;
    Ok(apk)
}
fn signed(cfg: &Config) -> bool {
    cfg.android
        .as_ref()
        .is_some_and(|android| android.contains_key("signing"))
}
/// The part that runs with the environment of the game.
pub(crate) fn build(dir: &Path) -> Result<()> {
    let app = App::read(&dir.join("Cargo.toml"))?;
    let signed = app.config().android.signing.is_some();
    let built = Build {
        release: true,
        signed,
        android_bundle: signed,
        ..Build::default()
    }
    .build(&app, Host::Android)?;
    eprintln!("{} ({})", built.path.display(), built.description);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_becomes_an_app_with_its_own_settings() -> Result<()> {
        let mut cfg: Config = serde_json::from_str(
            r#"{"version":1,"package":"fire-fly","bundle_id":"dev.studio.firefly",
                "title":"불빛 & \"숲\"","release":"1.2","build":7,"orientation":"portrait",
                "android":{"meta_data":{"com.google.android.gms.games.APP_ID":"\\u003123"},
                           "signing":{"keystore":"keys/up.jks","alias":"up"}}}"#,
        )?;
        cfg.root = "/games/fire".into();
        cfg.check()?;
        let features = ["fire-fly/packaged".into(), "rnkit-game/physics2d".into()];
        let parts = Parts {
            cfg: &cfg,
            features: &features,
            pack: None,
        };
        let dir = tempfile::tempdir()?;
        project_without_lock(&parts, dir.path())?;
        let app = App::read(&dir.path().join("Cargo.toml"))?;
        let all = app.config();
        assert_eq!(all.app.display_name, "불빛 & \"숲\"");
        assert_eq!(all.app.id.as_deref(), Some("dev.studio.firefly"));
        assert_eq!((all.app.build, app.version()), (Some(7), "1.2.0"));
        let signing = all.android.signing.as_ref().unwrap();
        assert_eq!(signing.keystore, Path::new("/games/fire/keys/up.jks"));
        assert_eq!(all.android.meta_data.len(), 1);
        let text = fs::read_to_string(dir.path().join("Cargo.toml"))?;
        let text: toml::Table = toml::from_str(&text)?;
        let of = |name: &str| text["dependencies"][name]["features"].as_array().cloned();
        assert_eq!(of("game"), Some(vec!["packaged".into()]));
        let engine = vec!["native".into(), "physics2d".into()];
        assert_eq!(of("rnkit-game"), Some(engine));
        let source = fs::read_to_string(dir.path().join("src/lib.rs"))?;
        assert!(source.contains("game::ProjectScene::load"), "{source}");
        // What `launch_app` opens.
        let host = dir
            .path()
            .join("hosts/android/src/main/AndroidManifest.xml");
        let host = fs::read_to_string(host)?;
        assert!(host.contains("dev.rnkit.app_fire_fly_app.MainActivity"));
        Ok(())
    }
    fn project_without_lock(parts: &Parts, dir: &Path) -> Result<()> {
        fs::write(dir.join("Cargo.lock"), "")?;
        project(parts, kit().as_deref(), dir)
    }
    #[test]
    fn cargo_gets_three_numbers() {
        for (from, to) in [("1", "1.0.0"), ("0.1", "0.1.0"), ("1.02.030", "1.2.30")] {
            assert_eq!(version(from), to);
        }
    }
}
