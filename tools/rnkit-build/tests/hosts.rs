use rnkit_build::{Project, Target};
use std::{fs, path::Path};
use tempfile::tempdir;

const CONFIG: &str = r#"
[package]
name="test"
version="0.1.0"
[package.metadata.other]
unrelated=true
[package.metadata.rnkit]
targets=["android","ios","macos","windows","web"]
[package.metadata.rnkit.app]
display_name='애랑 & <Kit> "A" 100%'
schemes=["rnkit-demo","demo+2.test"]
[package.metadata.rnkit.ios]
supports_tablet=true
[package.metadata.rnkit.android]
orientation="sensorLandscape"
"#;
const MANIFEST: &str = r#"<manifest xmlns:a="http://schemas.android.com/apk/res/android">
<application a:allowBackup="false"><activity a:name=".Secondary"/>
<activity a:name=".Launch" a:exported="true"><intent-filter>
<action a:name="android.intent.action.MAIN"/><category a:name="android.intent.category.LAUNCHER"/>
</intent-filter></activity></application></manifest>"#;
const HTML: &str = "<html><head><!-- rnkit:head --></head><body>user content</body></html>";

fn manifest(root: &Path, config: &str) -> anyhow::Result<Project> {
    let p = root.join("Cargo.toml");
    fs::write(&p, config)?;
    Project::read(&p)
}
fn fixture(root: &Path) {
    for host in ["ios", "macos", "android/src/main", "windows", "web"] {
        fs::create_dir_all(root.join("hosts").join(host)).unwrap();
    }
    fs::write(
        root.join("hosts/android/src/main/AndroidManifest.xml"),
        MANIFEST,
    )
    .unwrap();
    fs::write(root.join("hosts/web/index.html"), HTML).unwrap();
}

#[test]
fn deep_entry_resolves_assets_against_the_configured_web_directory() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let out = root.join("out");
    let config =
        |path: &str| format!("{CONFIG}\n[package.metadata.rnkit.web]\nbase_path = '{path}'\n");
    for path in [
        "",
        "notes/",
        "/notes",
        "//host/",
        "https://host/",
        "/a/../",
        "/./",
        "/a//",
        "/a%2fb/",
        "/q?/",
        "/#/",
    ] {
        assert!(manifest(root, &config(path)).is_err(), "{path}");
    }
    for path in ["/", "/notes/v1.2/"] {
        let app = manifest(root, &config(path)).unwrap();
        app.emit(Target::Web, &out).unwrap();
        let html = fs::read_to_string(out.join("index.html")).unwrap();
        let (before, _) = html.split_once("<link").unwrap();
        assert!(before.contains(&format!(r#"<base href="{path}">"#)));
        assert_eq!(html.matches("<base").count(), 1);
    }
    let template = HTML.replace("<head>", "<head><BASE\nhref='/handwritten/'>");
    fs::write(root.join("hosts/web/index.html"), &template).unwrap();
    let app = manifest(root, &config("/")).unwrap();
    assert!(app.emit(Target::Web, &out).is_err());
    manifest(root, CONFIG)
        .unwrap()
        .emit(Target::Web, &out)
        .unwrap();
    assert!(
        fs::read_to_string(out.join("index.html"))
            .unwrap()
            .contains("href='/handwritten/'")
    );
}

#[test]
fn only_rnkit_metadata_is_strict() {
    let dir = tempdir().unwrap();
    for (from, to) in [
        ("rnkit-demo", "demo://bad"),
        ("rnkit-demo", "Upper"),
        ("rnkit-demo", "demo+2.test"),
        ("display_name", "disply_name"),
        ("sensorLandscape", "sideways"),
        (
            "true\n[package.metadata.rnkit.android]",
            "123\n[package.metadata.rnkit.android]",
        ),
        ("\"ios\"", "\"android\""),
        ("\"ios\"", "\"ipados\""),
        ("애랑 & <Kit> \"A\" 100%", "  "),
    ] {
        assert!(
            manifest(dir.path(), &CONFIG.replace(from, to)).is_err(),
            "{to}"
        );
    }
    let app = manifest(dir.path(), CONFIG).unwrap();
    assert!(app.check(Target::Ios).is_err());
    fixture(dir.path());
    let app = manifest(dir.path(), &CONFIG.replace("\"ios\",", "")).unwrap();
    assert!(app.check(Target::Ios).is_err());
    app.check(Target::Macos).unwrap();
}

#[test]
fn preserves_host_files_and_renders_each_format() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let app = manifest(root, CONFIG).unwrap();
    for &t in &app.config().targets {
        let out = root.join(t.name());
        app.emit(t, &out).unwrap();
        let read = |name: &str| fs::read_to_string(out.join(name)).unwrap();
        match t {
            Target::Android => {
                let xml = read("AndroidManifest.xml");
                let doc = roxmltree::Document::parse(&xml).unwrap();
                let activity = doc
                    .descendants()
                    .find(|n| n.has_tag_name("activity"))
                    .unwrap();
                let ns = "http://schemas.android.com/apk/res/android";
                assert_eq!(activity.attribute((ns, "name")), Some(".Launch"));
                assert_eq!(
                    activity.attribute((ns, "screenOrientation")),
                    Some("sensorLandscape")
                );
                assert_eq!(
                    doc.descendants().filter(|n| n.has_tag_name("data")).count(),
                    2
                );
                assert!(read("res/values/rnkit.xml").contains("애랑 &amp; &lt;Kit&gt;"));
            }
            Target::Macos | Target::Ios => {
                let xml = read("Info.plist");
                assert_eq!(
                    xml.contains("<key>CADisableMinimumFrameDurationOnPhone</key><true/>"),
                    t == Target::Ios
                );
                assert!(xml.contains("<string>demo+2.test</string>"));
                assert!(xml.contains("애랑 &amp; &lt;Kit&gt; &quot;A&quot;"));
            }
            Target::Web => {
                assert!(read("index.html").contains("<title>애랑 &amp; &lt;Kit&gt;"));
                assert!(read("index.html").contains("user content"));
                let json: serde_json::Value =
                    serde_json::from_str(&read("app.webmanifest")).unwrap();
                assert_eq!(json["name"], app.config().app.display_name);
            }
            Target::Windows => {
                assert!(read("RnkitApp.g.cs").contains(r#"애랑 & <Kit> \"A\" 100%"#))
            }
        }
    }
    assert_eq!(
        fs::read_to_string(root.join("hosts/android/src/main/AndroidManifest.xml")).unwrap(),
        MANIFEST
    );
    assert_eq!(
        fs::read_to_string(root.join("hosts/web/index.html")).unwrap(),
        HTML
    );
}

#[test]
fn iphone_high_refresh_rate_defaults_on_and_can_be_disabled_on_rebuild() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let out = root.join("ios");
    let config = CONFIG.replace("[package.metadata.rnkit.ios]\nsupports_tablet=true\n", "");
    let app = manifest(root, &config).unwrap();
    app.emit(Target::Ios, &out).unwrap();
    let plist = || fs::read_to_string(out.join("Info.plist")).unwrap();
    assert!(plist().contains("<key>CADisableMinimumFrameDurationOnPhone</key><true/>"));

    let config = CONFIG.replace("supports_tablet=true", "high_refresh_rate=false");
    let app = manifest(root, &config).unwrap();
    app.emit(Target::Ios, &out).unwrap();
    assert!(!plist().contains("CADisableMinimumFrameDurationOnPhone"));
}

#[test]
fn conflicts_fail_before_writing() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let app = manifest(root, CONFIG).unwrap();
    assert!(app.emit(Target::Web, &root.join("hosts/web")).is_err());
    assert_eq!(
        fs::read_to_string(root.join("hosts/web/index.html")).unwrap(),
        HTML
    );
    let out = root.join("build");
    app.emit(Target::Ios, &out).unwrap();
    let old = fs::read(out.join("Info.plist")).unwrap();
    assert!(app.emit(Target::Web, &out).is_err());
    assert_eq!(fs::read(out.join("Info.plist")).unwrap(), old);
    for (old, new) in [
        ("a:allowBackup", r#"a:label="local" a:allowBackup"#),
        ("a:exported", r#"a:screenOrientation="portrait" a:exported"#),
        ("LAUNCHER", "OTHER"),
        ("a:exported=\"true\"", "a:exported=\"false\""),
    ] {
        fs::write(
            root.join("hosts/android/src/main/AndroidManifest.xml"),
            MANIFEST.replace(old, new),
        )
        .unwrap();
        assert!(app.emit(Target::Android, &root.join("android")).is_err());
        assert!(!root.join("android").exists());
    }
}

#[test]
fn update_restores_the_kit_icon_and_removes_the_scheme_only() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let config = CONFIG.replace("schemes=", "icon='example.png'\nschemes=");
    assert!(manifest(root, &config).is_err());
    let png = root.join("example.png");
    image::RgbImage::new(128, 64).save(&png).unwrap();
    assert!(manifest(root, &config).is_err());
    image::RgbaImage::new(1024, 1024).save(&png).unwrap();
    assert!(manifest(root, &config).unwrap().check(Target::Ios).is_err());
    image::RgbImage::new(1024, 1024).save(&png).unwrap();
    let app = manifest(root, &config).unwrap();
    let plain = manifest(
        root,
        &CONFIG.replace("[\"rnkit-demo\",\"demo+2.test\"]", "[]"),
    )
    .unwrap();
    for (t, name, meta) in [
        (
            Target::Ios,
            "App.xcassets/AppIcon.appiconset/AppIcon.png",
            "Info.plist",
        ),
        (Target::Macos, "rnkit.icns", "Info.plist"),
        (Target::Windows, "rnkit.ico", "RnkitApp.g.cs"),
        (Target::Web, "rnkit-icon.png", "index.html"),
        (
            Target::Android,
            "res/mipmap-xxxhdpi/rnkit_icon.png",
            "AndroidManifest.xml",
        ),
    ] {
        let out = root.join(t.name());
        app.emit(t, &out).unwrap();
        assert!(out.join(name).is_file());
        fs::write(out.join("mine"), "user").unwrap();
        if t == Target::Web {
            fs::write(out.join("rnkit.ico"), "unrelated").unwrap();
        }
        let custom = fs::read(out.join(name)).unwrap();
        plain.emit(t, &out).unwrap();
        // Android draws the kit's icon from an adaptive resource instead.
        if t == Target::Android {
            assert!(!out.join(name).exists());
            assert!(out.join("res/mipmap-anydpi-v26/rnkit_icon.xml").is_file());
        } else {
            assert_ne!(fs::read(out.join(name)).unwrap(), custom);
        }
        if t == Target::Web {
            assert!(out.join("rnkit.ico").exists());
        }
        assert!(
            !fs::read_to_string(out.join(meta))
                .unwrap()
                .contains("rnkit-demo")
        );
        assert_eq!(fs::read_to_string(out.join("mine")).unwrap(), "user");
    }
}

#[test]
fn the_kit_icon_fills_in_until_the_app_or_its_host_has_one() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let app = manifest(root, CONFIG).unwrap();
    let emit = |t: Target| {
        let out = root.join("out").join(t.name());
        app.emit(t, &out).unwrap();
        out
    };
    let image = |bytes: &[u8]| image::load_from_memory(bytes).unwrap().to_rgba8();

    let out = emit(Target::Ios);
    let icon = fs::read(out.join("App.xcassets/AppIcon.appiconset/AppIcon.png")).unwrap();
    let icon = image(&icon);
    assert_eq!(icon.dimensions(), (1024, 1024));
    assert!(icon.pixels().all(|p| p[3] == 255));
    let ring = *icon.get_pixel(262, 512);

    let out = emit(Target::Android);
    let text = fs::read_to_string(out.join("AndroidManifest.xml")).unwrap();
    assert!(text.contains(r#"android:icon="@mipmap/rnkit_icon""#));
    let layers = fs::read_to_string(out.join("res/mipmap-anydpi-v26/rnkit_icon.xml")).unwrap();
    assert!(roxmltree::Document::parse(&layers).is_ok());
    let art = fs::read(out.join("res/drawable-xxxhdpi/rnkit_icon_art.png")).unwrap();
    assert_eq!(image(&art).dimensions(), (288, 288));

    let out = emit(Target::Macos);
    let text = fs::read_to_string(out.join("Info.plist")).unwrap();
    assert!(text.contains("rnkit.icns"));
    // The largest slot comes last. Its margin is clear and its middle is not.
    let icns = fs::read(out.join("rnkit.icns")).unwrap();
    let start = icns.windows(4).rposition(|w| w == b"ic10").unwrap() + 8;
    let icon = image(&icns[start..]);
    assert_eq!(icon.get_pixel(90, 512)[3], 0);
    assert_eq!(icon.get_pixel(512, 120)[3], 255);

    let out = emit(Target::Windows);
    let text = fs::read_to_string(out.join("RnkitApp.g.cs")).unwrap();
    assert!(text.contains("HasIcon = true"));
    let ico = image(&fs::read(out.join("rnkit.ico")).unwrap()[22..]);
    assert_eq!(ico.dimensions(), (256, 256));
    assert_eq!(ico.get_pixel(0, 0)[3], 0);
    assert!(ring[0].abs_diff(ico.get_pixel(65, 128)[0]) < 4);

    let out = emit(Target::Web);
    let text = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(text.contains("./rnkit-favicon.png"));
    assert!(out.join("rnkit-favicon.png").is_file());
    let text = fs::read_to_string(out.join("app.webmanifest")).unwrap();
    assert!(text.contains("./rnkit-icon.png"));

    // A host with its own icon keeps it and drops the generated files.
    let hosts = root.join("hosts");
    fs::create_dir_all(hosts.join("ios/App.xcodeproj")).unwrap();
    fs::write(
        hosts.join("ios/App.xcodeproj/project.pbxproj"),
        "ASSETCATALOG_COMPILER_APPICON_NAME = Mine;",
    )
    .unwrap();
    fs::write(
        hosts.join("macos/Info.plist"),
        "<key>CFBundleIconFile</key>",
    )
    .unwrap();
    fs::write(
        hosts.join("windows/App.csproj"),
        "<ApplicationIcon>mine.ico</ApplicationIcon>",
    )
    .unwrap();
    fs::write(
        hosts.join("web/index.html"),
        HTML.replace("<head>", r#"<head><link rel="icon" href="mine.png">"#),
    )
    .unwrap();
    fs::write(
        hosts.join("android/src/main/AndroidManifest.xml"),
        MANIFEST.replace("a:allowBackup", r#"a:icon="@mipmap/mine" a:allowBackup"#),
    )
    .unwrap();
    for (t, file, meta, name) in [
        (
            Target::Ios,
            "App.xcassets/AppIcon.appiconset/AppIcon.png",
            "Info.plist",
            "AppIcon",
        ),
        (Target::Macos, "rnkit.icns", "Info.plist", "rnkit.icns"),
        (
            Target::Windows,
            "rnkit.ico",
            "RnkitApp.g.cs",
            "HasIcon = true",
        ),
        (
            Target::Web,
            "rnkit-favicon.png",
            "index.html",
            "rnkit-favicon",
        ),
        (
            Target::Android,
            "res/mipmap-anydpi-v26/rnkit_icon.xml",
            "AndroidManifest.xml",
            "rnkit_icon",
        ),
    ] {
        let out = emit(t);
        assert!(!out.join(file).exists(), "{file}");
        let text = fs::read_to_string(out.join(meta)).unwrap();
        assert!(!text.contains(name), "{meta}");
    }
}

#[test]
fn desktop_window_options_have_shared_bounds_and_host_defaults() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let read = |body: &str| {
        manifest(
            root,
            &format!("{CONFIG}\n[package.metadata.rnkit.window]\n{body}\n"),
        )
    };
    for bad in [
        "size=[0,10]",
        "size=[1]",
        "min_size=[-1,1]",
        "max_size=[1,65536]",
        "size=[700,560]\nmin_size=[704,480]",
        "size=[800,530]\nmax_size=[960,500]",
        "min_size=[30,40]\nmax_size=[40,39]",
        "resizable='false'",
        "resize=true",
    ] {
        assert!(read(bad).is_err(), "{bad}");
    }
    let config =
        read("size=[830,540]\nmin_size=[480,340]\nmax_size=[980,610]\nresizable=false").unwrap();
    let folder = root.join("generated");
    let generated = || fs::read_to_string(folder.join("RnkitApp.g.cs")).unwrap();
    config.emit(Target::Windows, &folder).unwrap();
    for field in [
        "WindowWidth = 830, WindowHeight = 540",
        "MinWidth = 480, MinHeight = 340",
        "MaxWidth = 980, MaxHeight = 610",
        "Resizable = false",
    ] {
        assert!(generated().contains(field), "{field}");
    }
    // Removing the configuration must invalidate the previous artifact.
    let plain = manifest(root, CONFIG).unwrap();
    assert!(
        serde_json::to_value(plain.config())
            .unwrap()
            .get("window")
            .is_none()
    );
    plain.emit(Target::Windows, &folder).unwrap();
    assert!(generated().contains("WindowWidth = 0, WindowHeight = 0"));
    assert!(generated().contains("Resizable = true"));
    assert!(
        read("min_size=[100,150]")
            .unwrap()
            .config()
            .window
            .unwrap()
            .resizable
    );
}

#[test]
fn android_abis_distinguish_package_rust_and_clang_names() {
    use rnkit_build::AndroidAbi;
    let tmp = tempdir().unwrap();
    let app = manifest(tmp.path(), CONFIG).unwrap();
    assert_eq!(
        app.rust_targets(Target::Android, false),
        ["aarch64-linux-android"]
    );
    assert_eq!(app.rust_targets(Target::Ios, true), ["aarch64-apple-ios"]);
    let custom = manifest(
        tmp.path(),
        &format!(
            r#"{CONFIG}
abis = ["x86_64","armeabi-v7a","arm64-v8a","x86"]
"#
        ),
    )
    .unwrap();
    assert_eq!(
        custom.rust_targets(Target::Android, false),
        [
            "x86_64-linux-android",
            "armv7-linux-androideabi",
            "aarch64-linux-android",
            "i686-linux-android"
        ]
    );
    assert_eq!(custom.config().android.abis()[0], AndroidAbi::X86_64);
    for abi in AndroidAbi::ALL {
        assert_eq!(serde_json::to_value(abi).unwrap(), abi.name());
        let expected = match abi {
            AndroidAbi::Armv7 => "armv7a-linux-androideabi",
            _ => abi.rust_triple(),
        };
        let suffix = if cfg!(windows) { ".cmd" } else { "" };
        assert!(
            abi.linker(tmp.path())
                .ends_with(format!("bin/{expected}28-clang{suffix}"))
        );
    }
    for invalid in [
        "[]",
        r#"["x86","x86"]"#,
        r#"["arm64"]"#,
        r#"["arm64-v8a", "../lib"]"#,
    ] {
        assert!(manifest(tmp.path(), &format!("{CONFIG}\nabis={invalid}")).is_err());
    }
}

#[test]
fn device_selection_never_changes_the_manifest_or_drops_release_abis() {
    use rnkit_build::AndroidAbi::{Arm64, X86, X86_64};
    let tmp = tempdir().unwrap();
    let read = |settings: &str| manifest(tmp.path(), &format!("{CONFIG}\n{settings}")).unwrap();
    let mut implicit = read("");
    assert_eq!(
        implicit.select_android_abi(&[X86_64, Arm64], true).unwrap(),
        X86_64
    );
    assert_eq!(implicit.config().android.abis(), [X86_64]);
    assert_eq!(
        Project::read(&tmp.path().join("Cargo.toml"))
            .unwrap()
            .config()
            .android
            .abis(),
        [Arm64]
    );

    let mut multi = read(r#"abis=["arm64-v8a", "x86_64"]"#);
    assert_eq!(
        multi.select_android_abi(&[X86_64, Arm64], false).unwrap(),
        X86_64
    );
    assert_eq!(multi.config().android.abis(), [Arm64, X86_64]);
    assert!(multi.select_android_abi(&[X86], true).is_err());
    assert_eq!(
        multi.select_android_abi(&[X86, Arm64], true).unwrap(),
        Arm64
    );
    assert_eq!(multi.config().android.abis(), [Arm64]);
}

#[test]
fn only_configured_android_updates_add_internet_permission() {
    let dir = tempdir().unwrap();
    fixture(dir.path());
    let out = dir.path().join("generated");
    let config = format!(
        r#"{CONFIG}
[package.metadata.rnkit.ota]
app_id = "dev.fixture"
root = "ffbb45597a082a5292e8f4236c4acf8b7ac96e1be67210b2d5811e70b00e36cc"
host_api = 1
code_version = 100
[package.metadata.rnkit.ota.feeds]
android = "https://example.org/updates/android"
"#
    );
    let permissions = |config: &str| {
        manifest(dir.path(), config)
            .unwrap()
            .emit(Target::Android, &out)
            .unwrap();
        fs::read_to_string(out.join("AndroidManifest.xml"))
            .unwrap()
            .matches("android.permission.INTERNET")
            .count()
    };
    assert_eq!(permissions(CONFIG), 0);
    assert_eq!(permissions(&config.replace("android = ", "ios = ")), 0);
    assert_eq!(permissions(&config), 1);
    let with_network = MANIFEST.replace(
        "<application ",
        r#"<uses-permission a:name="android.permission.INTERNET"/><application "#,
    );
    fs::write(
        dir.path()
            .join("hosts/android/src/main/AndroidManifest.xml"),
        with_network,
    )
    .unwrap();
    assert_eq!(
        permissions(&config),
        0,
        "the base manifest already grants access"
    );
    assert!(manifest(dir.path(), &config.replace("https://", "http://")).is_err());
}

#[test]
fn one_permission_reaches_the_plist_the_manifest_and_the_code() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let out = |name: &str| root.join("out").join(name);
    let app = manifest(
        root,
        &format!(
            r#"{CONFIG}
permissions = ["android.permission.FUTURE_THING", {{ name = "com.example.OLD", maxSdkVersion = 30 }}]
features = [{{ name = "android.hardware.camera", required = false }}]
application_xml = '<service android:name=".Sync"/>'
[package.metadata.rnkit.android.application]
allowBackup = true
usesCleartextTraffic = false
[package.metadata.rnkit.android.activity]
windowSoftInputMode = "adjustResize"
[package.metadata.rnkit.android.meta_data]
"com.example.key" = "a & b"
[package.metadata.rnkit.permissions]
camera = "Take <pictures>"
photos = "Pick pictures"
notifications = true
internet = false
[package.metadata.rnkit.ios.plist]
UIBackgroundModes = ["audio", "voip"]
NSFutureThing = {{ Enabled = true, Count = 3 }}
[package.metadata.rnkit.ios.entitlements]
aps-environment = "production"
"#
        ),
    )
    .unwrap();

    app.emit(Target::Ios, &out("ios")).unwrap();
    let plist = fs::read_to_string(out("ios").join("Info.plist")).unwrap();
    for part in [
        "<key>NSCameraUsageDescription</key><string>Take &lt;pictures&gt;</string>",
        "<key>NSPhotoLibraryUsageDescription</key><string>Pick pictures</string>",
        "<key>UIBackgroundModes</key><array><string>audio</string><string>voip</string></array>",
        "<key>NSFutureThing</key><dict><key>Count</key><integer>3</integer><key>Enabled</key><true/></dict>",
    ] {
        assert!(plist.contains(part), "{part}\n{plist}");
    }
    assert!(!plist.contains("NSLocation"));
    let rights = fs::read_to_string(out("ios").join("App.entitlements")).unwrap();
    assert!(rights.contains("<key>aps-environment</key><string>production</string>"));
    // A Mac app has the reasons as well, but nothing that belongs to the phone.
    app.emit(Target::Macos, &out("macos")).unwrap();
    let mac = fs::read_to_string(out("macos").join("Info.plist")).unwrap();
    assert!(mac.contains("NSCameraUsageDescription") && !mac.contains("UIBackgroundModes"));

    app.emit(Target::Android, &out("android")).unwrap();
    let text = fs::read_to_string(out("android").join("AndroidManifest.xml")).unwrap();
    for part in [
        r#"<uses-permission android:name="android.permission.FUTURE_THING"/>"#,
        r#"<uses-permission android:name="com.example.OLD" android:maxSdkVersion="30"/>"#,
        r#"<uses-permission android:name="android.permission.CAMERA"/>"#,
        r#"<uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" android:maxSdkVersion="32"/>"#,
        r#"<uses-permission android:name="android.permission.POST_NOTIFICATIONS"/>"#,
        r#"<uses-feature android:name="android.hardware.camera" android:required="false"/>"#,
        r#"android:usesCleartextTraffic="false""#,
        // The host already sets this one.
        r#"android:allowBackup="true""#,
        r#"tools:replace="android:allowBackup""#,
        r#"android:windowSoftInputMode="adjustResize""#,
        r#"<meta-data android:name="com.example.key" android:value="a &amp; b"/>"#,
        r#"<service android:name=".Sync"/>"#,
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    assert!(!text.contains("INTERNET"));
}

#[test]
fn unclear_permissions_stop_the_build() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let error = |extra: &str| {
        let text = format!("{CONFIG}\n{extra}");
        manifest(root, &text)
            .err()
            .map(|e| format!("{e:#}"))
            .unwrap_or_default()
    };
    let table = "[package.metadata.rnkit.permissions]\n";
    assert!(error(&format!("{table}camera = true")).contains("needs the reason"));
    assert!(error(&format!("{table}camera = ' '")).contains("readable reason"));
    assert!(error(&format!("{table}camrea = 'x'")).contains("unknown permission camrea"));
    assert!(
        error(&format!(
            "{table}camera = 'x'\n[package.metadata.rnkit.ios.plist]\nNSCameraUsageDescription = 'y'"
        ))
        .contains("set twice")
    );
    assert_eq!(error(&format!("{table}camera = false")), "");
}
