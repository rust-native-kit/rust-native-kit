use super::*;
use serde_json::{Value, json};
use std::{fs, process::Command};
use tempfile::tempdir;

fn save(root: &Path, relative: &str, body: &str) -> Result<()> {
    let dest = root.join(relative);
    fs::create_dir_all(dest.parent().unwrap())?;
    Ok(fs::write(dest, body)?)
}
fn fixture(root: &Path) -> Result<Project> {
    save(
        root,
        "Cargo.toml",
        r#"
[package.metadata.rnkit]
targets=["web","macos","ios","android","windows"]
[package.metadata.rnkit.app]
display_name="test"
"#,
    )?;
    save(
        root,
        "hosts/android/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"><application/></manifest>"#,
    )?;
    save(
        root,
        "hosts/web/index.html",
        "<html><head><!-- rnkit:head --></head><body><main id=\"app\"></main></body></html>",
    )?;
    save(
        root,
        "hosts/windows/App.csproj",
        include_str!("../../templates/hosts/windows/App.csproj"),
    )?;
    save(
        root,
        "hosts/windows/Program.cs",
        include_str!("../../templates/hosts/windows/Program.cs"),
    )?;
    Project::read(&root.join("Cargo.toml"))
}
fn add(plan: &mut Plan, root: &Path, spec: Value) -> Result<()> {
    plan.add(
        serde_json::from_value(spec)?,
        root,
        &BTreeSet::new(),
        "test via dependency",
        true,
    )
}
fn spec(target: Target, inputs: Value) -> Value {
    json!({"schema":1, "id":"kit.observer", (target.name()):inputs})
}

#[test]
fn schema_identity_permissions_and_platform_requirements_are_checked() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    let mut project = fixture(dir)?;
    let mut plan = Plan::new(Target::Ios);
    let required = json!({"schema":1, "id":"dev.sample", "ios":{"frameworks":["CoreMotion"],"permissions":["NSMotionUsageDescription"]}});
    add(&mut plan, dir, required.clone())?;
    assert!(
        add(&mut plan, dir, required.clone())
            .unwrap_err()
            .to_string()
            .contains("duplicate")
    );
    let error = plan.requirements(&project).unwrap_err().to_string();
    assert!(error.contains("NSMotionUsageDescription") && error.contains("via dependency"));
    project
        .config
        .app
        .usage
        .insert("NSMotionUsageDescription".into(), "Measure motion".into());
    plan.requirements(&project)?;
    let mut android = Plan::new(Target::Android);
    assert!(add(&mut android, dir, required.clone()).is_err());
    let mut optional = required;
    optional["optional"] = json!(true);
    add(&mut android, dir, optional)?;
    assert_eq!(android.skipped, ["dev.sample"]);
    let camera = spec(
        Target::Android,
        json!({"artifacts":["org.example:camera:2.5.1"],"minimum":"33","permissions":["android.permission.CAMERA"]}),
    );
    add(&mut android, dir, camera)?;
    assert!(
        android
            .requirements(&project)
            .unwrap_err()
            .to_string()
            .contains("requires android 33")
    );
    project.config.android.min_sdk = Some(33);
    assert!(
        android
            .requirements(&project)
            .unwrap_err()
            .to_string()
            .contains("android.permissions")
    );
    let name = "hosts/android/src/main/AndroidManifest.xml";
    let xml = r#"<manifest xmlns:a="http://schemas.android.com/apk/res/android"><uses-permission a:name="android.permission.CAMERA"/><application/></manifest>"#;
    save(
        dir,
        name,
        &xml.replace("CAMERA\"", "CAMERA\" a:maxSdkVersion=\"29\""),
    )?;
    assert!(android.requirements(&project).is_err());
    save(dir, name, xml)?;
    android.requirements(&project)?;
    for value in [
        json!({"schema":2,"id":"dev.sample"}),
        json!({"schema":1,"id":"../dev"}),
        json!({"schema":1,"id":"A.Dev"}),
        json!({"schema":1,"id":"a","when_any":["a*b"]}),
        json!({"schema":1,"id":"a","when_any":["*"]}),
        json!({"schema":1,"id":"a","andriod":{}}),
        spec(Target::Android, json!({"artifacts":["org.example:ui:1.+"]})),
        spec(
            Target::Android,
            json!({"artifacts":["org.example:ui:1.2.0"],"entry":"A.Install()"}),
        ),
        spec(
            Target::Android,
            json!({"artifacts":["org.example:ui:1.2.0"],"frameworks":["UIKit"]}),
        ),
        spec(
            Target::Android,
            json!({"artifacts":["org.example:ui:1.2.0"],"permissions":["bad;"]}),
        ),
    ] {
        assert!(
            add(&mut Plan::new(Target::Android), dir, value.clone()).is_err(),
            "{value}"
        );
    }
    Ok(())
}

#[test]
fn conflicts_report_the_incompatible_native_dependency_or_entry() -> Result<()> {
    let temp = tempdir()?;
    for (target, a, b) in [
        (Target::Windows, "My.Camera:1.2.0", "my.camera:1.2.1"),
        (Target::Android, "org.test:cam:1.0", "org.test:cam:2.0"),
    ] {
        let mut plan = Plan::new(target);
        for (id, artifact) in [("a", a), ("b", b)] {
            let mut value = spec(target, json!({"artifacts":[artifact]}));
            value["id"] = json!(id);
            add(&mut plan, temp.path(), value)?;
        }
        assert!(
            plan.validate()
                .unwrap_err()
                .to_string()
                .contains("conflicting versions")
        );
        plan.installed[1].inputs.artifacts[0] = a.into();
        plan.validate()?;
        for e in &mut plan.installed {
            e.inputs.entry = Some("Shared.Observer".to_owned());
        }
        assert!(
            plan.validate()
                .unwrap_err()
                .to_string()
                .contains("entry Shared.Observer")
        );
    }
    Ok(())
}

#[test]
fn native_outputs_keep_host_files_intact_and_do_not_include_unknown_sources() -> Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    let project = fixture(root)?;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/observer");
    let meta = fs::read_to_string(dir.join("Cargo.toml"))?;
    let manifest = toml::from_str::<Value>(&meta)?;
    for (target, generated, expected) in [
        (Target::Ios, "Register.swift", "RnkitObserver.install"),
        (Target::Macos, "Register.swift", "RnkitObserver.install"),
        (
            Target::Android,
            "src/RnkitExtensions.kt",
            "dev.rnkit.example.Observer.install",
        ),
        (
            Target::Windows,
            "src/RnkitExtensions.g.cs",
            "RnkitExample.Observer.Install",
        ),
        (
            Target::Web,
            "register.js",
            "src/dev.rnkit.observer/observer.js",
        ),
    ] {
        let mut plan = Plan::new(target);
        add(
            &mut plan,
            &dir,
            manifest["package"]["metadata"]["rnkit"]["extension"].clone(),
        )?;
        plan.requirements(&project)?;
        let out = root.join(target.name());
        fs::create_dir_all(out.join("generated"))?;
        fs::create_dir_all(out.join("site"))?;
        let stage = out.join(if target == Target::Web {
            "site/rnkit-extensions"
        } else {
            "generated/extensions"
        });
        plan.stage(&project, &out)?;
        let file = stage.join(generated);
        let modified = file.metadata()?.modified()?;
        plan.stage(&project, &out)?;
        assert_eq!(modified, file.metadata()?.modified()?);
        assert_eq!(fs::read_to_string(&file)?.matches(expected).count(), 1);
        assert!(!fs::read_to_string(out.join("extensions.json"))?.contains("tests/fixtures"));
        if target == Target::Web {
            assert!(!out.join("site/extensions.json").exists());
            assert!(
                fs::read_to_string(out.join("site/index.html"))?
                    .contains("rnkit-extensions/register.js")
            );
            assert!(
                !fs::read_to_string(root.join("hosts/web/index.html"))?
                    .contains("rnkit-extensions")
            );
        }
        if target == Target::Android {
            assert!(
                fs::read_to_string(out.join("generated/AndroidManifest.xml"))?
                    .contains("ExtensionProvider")
            );
            assert!(
                !fs::read_to_string(root.join("hosts/android/src/main/AndroidManifest.xml"))?
                    .contains("ExtensionProvider")
            );
        }
        save(&stage, "src/unknown.cs", "do not delete")?;
        assert!(Plan::new(target).stage(&project, &out).is_err());
        assert_eq!(
            fs::read_to_string(stage.join("src/unknown.cs"))?,
            "do not delete"
        );
        fs::remove_file(stage.join("src/unknown.cs"))?;
        Plan::new(target).stage(&project, &out)?;
        assert!(!file.exists());
        if target == Target::Web {
            assert!(!fs::read_to_string(out.join("site/index.html"))?.contains("rnkit-extensions"));
        }
    }
    Ok(())
}

#[test]
fn generated_inputs_are_confined_to_their_own_directory() -> Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    let project = fixture(root)?;
    let pkg = root.join("pkg");
    let mut plan = Plan::new(Target::Web);
    save(&pkg, "start.js", "export function install() {}")?;
    save(root, "outside.js", "still here")?;
    for file in [
        "../outside.js",
        "/outside.js",
        "start.js?bad",
        "start.js'",
        "./start.js",
        "missing.js",
    ] {
        assert!(
            add(
                &mut plan,
                &pkg,
                spec(Target::Web, json!({"entry":file,"sources":[file]}))
            )
            .is_err()
        );
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("outside.js"), pkg.join("link.js"))?;
        assert!(
            add(
                &mut plan,
                &pkg,
                spec(
                    Target::Web,
                    json!({"entry":"link.js","sources":["link.js"]})
                )
            )
            .is_err()
        );
    }
    add(
        &mut plan,
        &pkg,
        spec(
            Target::Web,
            json!({"entry":"start.js","sources":["start.js"]}),
        ),
    )?;
    let out = root.join("out");
    let extensions = out.join("site/rnkit-extensions");
    save(&extensions, ".rnkit-files", "../../../outside.js")?;
    assert!(plan.stage(&project, &out).is_err());
    assert_eq!(fs::read_to_string(root.join("outside.js"))?, "still here");
    #[cfg(unix)]
    {
        save(&extensions, ".rnkit-files", "src/kit.observer/start.js")?;
        std::os::unix::fs::symlink(&pkg, extensions.join("src"))?;
        assert!(plan.stage(&project, &out).is_err());
        assert!(!pkg.join("kit.observer/start.js").exists());
    }
    Ok(())
}

fn local_crate(root: &Path, name: &str, body: &str) -> Result<()> {
    let dir = root.join(name);
    save(
        &dir,
        "Cargo.toml",
        &format!("[package]\nname={name:?}\nversion=\"0.1.0\"\nedition=\"2024\"\n{body}"),
    )?;
    save(&dir, "src/lib.rs", "pub fn alive() {}")
}
fn cargo(dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let run = Command::new(env!("CARGO"))
        .current_dir(dir)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", dir.join("target space"))
        .args(args)
        .output()?;
    ensure!(
        run.status.success(),
        "cargo {args:?}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    Ok(run.stdout)
}

#[test]
fn only_real_target_artifacts_activate_extensions_through_normal_edges() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    let root = dir.join("demo");
    let rustc = Command::new("rustc").arg("-vV").output()?;
    let rustc = String::from_utf8(rustc.stdout)?;
    let triple = rustc
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .context("host triple")?;
    // Real Cargo output covers workspace feature unification, target path
    // separators, fresh artifacts, aliases, proc macros and optional dependencies.
    local_crate(
        dir,
        "demo",
        r#"
[workspace]
resolver="3"
[features]
camera=["dep:left","dep:right","base/native-photos"]
[dependencies]
left={path="../left",optional=true}
right={path="../right",optional=true}
base={path="../base"}
macros={path="../macros"}
[build-dependencies]
build-only={path="../build-only"}
[dev-dependencies]
base={path="../base",features=["unwanted"]}
dev-only={path="../dev-only"}
[target.'cfg(target_os = "not-rnkit")'.dependencies]
foreign={path="../foreign"}
"#,
    )?;
    save(&root, "build.rs", "fn main() {}")?;
    for name in ["dev-only", "build-only", "foreign", "macros"] {
        let mut body =
            String::from("[package.metadata.rnkit.extension]\nschema=99\nid='will-fail-if-read'\n");
        if name == "macros" {
            body.push_str("[lib]\nproc-macro=true\n");
        }
        local_crate(dir, name, &body)?;
        save(&dir.join(name), "src/lib.rs", "")?;
    }
    for name in ["left", "right"] {
        local_crate(
            dir,
            name,
            &format!("[dependencies]\n{name}_alias={{package='camera',path='../camera'}}\n"),
        )?;
    }
    local_crate(
        dir,
        "camera",
        r#"
[dependencies]
base={path="../base"}
[package.metadata.rnkit.extension]
schema=1
id="kit.camera"
[package.metadata.rnkit.extension.android]
artifacts=["org.test:camera:2.0"]
"#,
    )?;
    local_crate(
        dir,
        "base",
        r#"
[features]
native-photos=[]
unwanted=[]
[[package.metadata.rnkit.extension]]
schema=1
id="kit.base"
when_any=["native-*"]
[package.metadata.rnkit.extension.android]
artifacts=["org.test:photos:2.0"]
[[package.metadata.rnkit.extension]]
schema=1
id="kit.dev"
when_any=["unwanted"]
"#,
    )?;
    let expected = root.join("Cargo.toml");
    for enabled in [false, true, true, false] {
        let mut meta = vec![
            "metadata",
            "--format-version",
            "1",
            "--filter-platform",
            triple,
        ];
        let mut check = vec![
            "check",
            "--target",
            triple,
            "--message-format=json-render-diagnostics",
            "--locked",
        ];
        if enabled {
            meta.extend(["--features", "camera"]);
            check.extend(["--features", "camera"]);
        }
        let data = cargo(&root, &meta)?;
        assert!(Graph::parse(&data, &dir.join("left/Cargo.toml")).is_err());
        let graph = Graph::parse(&data, &expected)?;
        let raw = cargo(&root, &check)?;
        assert!(Built::read(&raw, "unbuilt-target", graph.root(), None).is_err());
        let built = Built::read(&raw, triple, graph.root(), None)?;
        let plan = graph.plan(Target::Android, &built)?;
        if enabled {
            let ids = plan
                .installed
                .iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>();
            assert_eq!(ids, ["kit.base", "kit.camera"]);
            assert!(plan.installed[1].via.contains("left_alias=camera@0.1.0"));
            assert!(graph.plan(Target::Web, &built).is_err());
        } else {
            assert!(plan.installed.is_empty());
        }
    }
    Ok(())
}

#[test]
fn android_keep_rules_only_accept_binary_names_and_package_trees() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    for class in [
        "",
        "*",
        "org.**",
        "org.test.*",
        "org..Foo",
        "org.test.$",
        "org.test.A\n-dontshrink",
        "org.test.A { *; }",
        "org.test.A,org.test.B",
    ] {
        let err = add(
            &mut Plan::new(Target::Android),
            root,
            spec(
                Target::Android,
                json!({"artifacts":["org.example:reader:1.0.0"],"keep_classes":[class]}),
            ),
        )
        .unwrap_err();
        assert!(
            format!("{err:#}").contains("keep_classes"),
            "{class}: {err:#}"
        );
    }
    let err = add(
        &mut Plan::new(Target::Ios),
        root,
        spec(
            Target::Ios,
            json!({"frameworks":["CoreMotion"],"keep_classes":["org.example.Reader"]}),
        ),
    )
    .unwrap_err();
    assert!(format!("{err:#}").contains("keep_classes"));
    Ok(())
}

#[test]
fn release_rules_keep_jni_signatures_and_follow_active_extensions() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    let mut project = fixture(root)?;
    let out = root.join("android");
    fs::create_dir_all(out.join("generated"))?;
    let rules = out.join("generated/extensions/rnkit.pro");
    let mut plan = Plan::new(Target::Android);
    project.config.android.shrink = Some(true);
    add(
        &mut plan,
        root,
        spec(
            Target::Android,
            json!({
                "artifacts":["org.example:reader:1.0.0"],
                "keep_classes":["org.example.Reader$Listener", "org.example.reader.**","org.example.Reader$Listener"]
            }),
        ),
    )?;
    plan.stage(&project, &out)?;
    let full = fs::read_to_string(&rules)?;
    assert_eq!(
        full.matches("-keep class org.example.Reader$Listener { *; }")
            .count(),
        1
    );
    assert!(full.contains("-keep class org.example.reader.** { *; }"));
    let bare = Plan::new(Target::Android);
    bare.stage(&project, &out)?;
    let core = fs::read_to_string(&rules)?;
    assert!(!core.contains("org.example"));
    assert!(core.contains("void change(int,int,long,int,boolean)"));
    assert!(core.contains("void metadata(java.lang.String,java.lang.String)"));
    assert!(
        core.contains("void start(android.content.Context,long,java.lang.String,int,int,boolean)")
    );
    assert!(core.contains("void cancel(long)"));
    project.config.android.shrink = None;
    bare.stage(&project, &out)?;
    assert!(!rules.exists());
    Ok(())
}

#[test]
fn package_images_follow_normal_dependencies() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    local_crate(
        dir,
        "demo",
        r#"
[workspace]
resolver="3"
[dependencies]
cards={path="../cards"}
[dev-dependencies]
pictures={path="../pictures"}
"#,
    )?;
    for name in ["cards", "pictures"] {
        local_crate(
            dir,
            name,
            "[package.metadata.rnkit]\nimages=[\"assets/star.png\"]\n",
        )?;
        let file = dir.join(name).join("assets/star.png");
        fs::create_dir_all(file.parent().unwrap())?;
        image::DynamicImage::new_rgb8(2, 2).save(&file)?;
    }
    let root = dir.join("demo");
    let data = cargo(&root, &["metadata", "--format-version", "1"])?;
    let graph = Graph::parse(&data, &root.join("Cargo.toml"))?;
    assert!(graph.links("cards") && !graph.links("pictures") && !graph.links("other"));
    let images = graph.images(&crate::images::Images::default())?;
    let out = dir.join("out");
    images.stage(&out)?;
    let name = rnkit_asset::image_path("crate:cards/assets/star.png").unwrap();
    assert_eq!(
        fs::read(out.join(name))?,
        fs::read(dir.join("cards/assets/star.png"))?
    );
    assert_eq!(fs::read_dir(out.join(rnkit_asset::FOLDER))?.count(), 1);
    save(&dir.join("cards"), "assets/star.png", "not a picture")?;
    assert!(graph.images(&crate::images::Images::default()).is_err());
    Ok(())
}

#[test]
fn android_services_and_values_reach_the_manifest_of_an_active_package() -> Result<()> {
    let temp = tempdir()?;
    let project = fixture(temp.path())?;
    save(temp.path(), "Push.kt", "object Push")?;
    let inputs = json!({
        "sources":["Push.kt"], "entry":"org.example.Push",
        "services":[{"name":"org.example.Messages","action":"org.example.EVENT"}],
        "providers":[{"name":"org.example.Pictures","authority":"pictures"}],
        "meta_data":{"org.example.channel":"news"}
    });
    let mut plan = Plan::new(Target::Android);
    add(
        &mut plan,
        temp.path(),
        spec(Target::Android, inputs.clone()),
    )?;
    let out = temp.path().join("out");
    project.emit(Target::Android, &out.join("generated"))?;
    plan.stage(&project, &out)?;
    let manifest = fs::read_to_string(out.join("generated/AndroidManifest.xml"))?;
    assert!(manifest.contains(r#"<service android:name="org.example.Messages" android:exported="false"><intent-filter><action android:name="org.example.EVENT"/></intent-filter></service>"#));
    assert!(manifest.contains(r#"<provider android:name="org.example.Pictures" android:authorities="${applicationId}.pictures" android:exported="false" android:grantUriPermissions="true"/>"#));
    assert!(
        manifest
            .contains(r#"<meta-data android:name="org.example.channel" android:value="news"/>"#)
    );
    let mut plan = Plan::new(Target::Ios);
    assert!(add(&mut plan, temp.path(), spec(Target::Ios, inputs)).is_err());
    Ok(())
}
