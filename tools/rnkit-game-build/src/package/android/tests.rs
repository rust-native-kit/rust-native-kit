use super::*;

const LOAD: &str = "  LOAD 0x000000 0x000000 0x000000 0x01f5a0 0x01f5a0 R E 0x4000\n";
const ACTIVITY: &str = "  201: 000000005954 76 FUNC GLOBAL DEFAULT 13 ANativeActivity_onCreate\n";

#[test]
fn apk_requires_a_loadable_native_activity() {
    let valid = format!("{LOAD}{ACTIVITY}");
    // A custom native host may implement onCreate directly.
    validate_elf(&valid).unwrap();
    validate_elf(&format!(
        "{valid}  202: 00000120 4 FUNC GLOBAL DEFAULT 13 android_main\n"
    ))
    .unwrap();
    for bad_entry in [
        String::new(),
        ACTIVITY.replace("GLOBAL", "LOCAL"),
        ACTIVITY.replace("DEFAULT", "HIDDEN"),
        ACTIVITY.replace("13", "UND"),
        ACTIVITY.replace("FUNC", "OBJECT"),
        ACTIVITY.replace("onCreate", "onCreateTest"),
    ] {
        let error = validate_elf(&format!("{LOAD}{bad_entry}")).unwrap_err();
        assert!(error.to_string().contains("ANativeActivity_onCreate"));
    }
    let broken = format!("{valid}  202: 00000000 0 NOTYPE GLOBAL DEFAULT UND android_main\n");
    let error = validate_elf(&broken).unwrap_err();
    assert!(error.to_string().contains("unresolved android_main"));
    assert!(validate_elf(&broken.replace("GLOBAL DEFAULT UND", "WEAK DEFAULT UND")).is_ok());
}

#[test]
fn every_load_segment_must_support_16k_pages() {
    assert!(validate_elf(ACTIVITY).is_err());
    let short = LOAD.replace("0x4000", "0x1000");
    assert!(validate_elf(&format!("{ACTIVITY}{LOAD}{short}")).is_err());
    validate_elf(&format!("{ACTIVITY}{LOAD}{LOAD}")).unwrap();
}

#[test]
#[ignore = "needs Android SDK, NDK, JDK, a local game project and its ARM64 cdylib"]
fn bundle_prebuilt_game() -> Result<()> {
    let project = Project::read(&env_path("RNKIT_TEST_GAME").context("set RNKIT_TEST_GAME")?)?;
    let products = env_path("RNKIT_TEST_PRODUCTS").context("set RNKIT_TEST_PRODUCTS")?;
    let dir = tempfile::tempdir()?;
    // A dedicated, initially absent directory can keep a signed fixture
    // across emulator restarts. Only the normal packaging flow publishes
    // the app and paired receipts, just as for a full Android build.
    let output = if let Some(path) = env_path("RNKIT_TEST_PUBLISHED") {
        fs::create_dir(&path)?;
        path
    } else {
        dir.path().to_owned()
    };
    let builder = BundleArgs::try_parse_from([
        "bundle",
        "--project",
        project.root.to_str().context("project path")?,
        "--target",
        "android",
        "--qa-replay",
    ])?;
    let (cfg, artifact) = builder.package(project.cfg.clone(), &products, &output)?;
    let (reused, same) =
        super::super::reuse::latest(project.cfg.clone(), Target::Android, "play", &output)?;
    ensure!(
        same == artifact && reused.bundle_id == cfg.bundle_id,
        "did not recover the published verification build"
    );
    // Exercise the same transport, timing report and app teardown as the
    // normal profiler. The packaged fixture must have qa-replay enabled.
    if let Ok(id) = env::var("RNKIT_TEST_ACTIVITY_EMULATOR") {
        ensure!(
            id.strip_prefix("emulator-")
                .and_then(|n| n.parse::<u16>().ok())
                .is_some(),
            "select an emulator serial for this test"
        );
        let args = BundleArgs::try_parse_from([
            "bundle",
            "--project",
            project.root.to_str().context("project path")?,
            "--target",
            "android",
            "--device",
            &id,
            "--qa-replay",
            "--measure",
            "--render-stats",
            "--frames",
            "240",
            "--rounds",
            "2",
            "--target-hz",
            "120",
        ])?;
        args.capture.validate(&args)?;
        let session = args
            .capture
            .prepare(&args, &project.root, project.cfg.simulation_hz)?
            .context("missing measurement session")?;
        session.run(&args.capture, &cfg, &artifact)?;
    }
    // The optional copy lets a device check use exactly this verified APK.
    // A local debug signing identity never leaves the temporary directory.
    if let Some(out) = env_path("RNKIT_TEST_APK") {
        let mut dst = fs::File::create_new(&out)?;
        std::io::copy(&mut fs::File::open(artifact)?, &mut dst)?;
    }
    Ok(())
}
