use super::*;

pub(super) fn configure(command: &mut Command) {
    command.env("IPHONEOS_DEPLOYMENT_TARGET", "16.0");
    for (key, value) in [
        (
            "CFLAGS_aarch64_apple_ios_sim",
            "-mios-simulator-version-min=16.0",
        ),
        ("CFLAGS_aarch64_apple_ios", "-miphoneos-version-min=16.0"),
    ] {
        if env::var_os(key).is_none() {
            command.env(key, value);
        }
    }
}
fn info(target: Target, cfg: &Config) -> String {
    let platform = match target {
        Target::Ios => {
            "<key>CFBundleSupportedPlatforms</key><array><string>iPhoneOS</string></array>"
        }
        Target::IosSim => {
            "<key>CFBundleSupportedPlatforms</key><array><string>iPhoneSimulator</string></array>"
        }
        _ => {
            "<key>NSHighResolutionCapable</key><true/><key>NSPrincipalClass</key><string>NSApplication</string>"
        }
    };
    let ios = if target == Target::Macos {
        ""
    } else {
        r#"
<key>MinimumOSVersion</key><string>16.0</string>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
<key>UIApplicationSceneManifest</key><dict>
<key>UIApplicationSupportsMultipleScenes</key><false/>
<key>UISceneConfigurations</key><dict><key>UIWindowSceneSessionRoleApplication</key><array><dict>
<key>UISceneConfigurationName</key><string>Game</string></dict></array></dict></dict>
<key>UIStatusBarHidden</key><true/>
<key>CADisableMinimumFrameDurationOnPhone</key><true/>
ORIENTATIONS"#
    };
    let sides = match cfg.orientation {
        Orientation::Landscape => &["LandscapeLeft", "LandscapeRight"][..],
        Orientation::Portrait => &["Portrait"],
        Orientation::Any => &[
            "Portrait",
            "PortraitUpsideDown",
            "LandscapeLeft",
            "LandscapeRight",
        ],
    };
    let sides: String = sides
        .iter()
        .map(|side| format!("<string>UIInterfaceOrientation{side}</string>"))
        .collect();
    // Without all four, an iPad would show the game beside other apps.
    let sides = format!(
        "<key>UISupportedInterfaceOrientations</key><array>{sides}</array>\n<key>UIRequiresFullScreen</key><true/>"
    );
    let ios = ios.replace("ORIENTATIONS", &sides);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>{}</string>
<key>CFBundleName</key><string>{}</string>
<key>CFBundleExecutable</key><string>{}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>{}</string>
<key>CFBundleShortVersionString</key><string>{}</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
{platform}{ios}
</dict></plist>"#,
        cfg.bundle_id,
        xml(&cfg.title),
        cfg.bin(),
        cfg.build(),
        cfg.release()
    )
}

pub(super) fn bundle(
    target: Target,
    cfg: &Config,
    products: &Path,
    stage: &Path,
) -> Result<PathBuf> {
    let sign = if target == Target::Ios {
        env::var_os("IOS_SIGN_IDENTITY").filter(|s| !s.is_empty())
    } else {
        Some("-".into())
    };
    let suffix = if sign.is_some() { "" } else { "-unsigned" };
    let app = stage.join(format!("{}{suffix}.app", cfg.bin()));
    let (contents, dir) = if target == Target::Macos {
        (app.join("Contents"), app.join("Contents/MacOS"))
    } else {
        (app.clone(), app.clone())
    };
    fs::create_dir_all(&dir)?;
    let plist = contents.join("Info.plist");
    fs::write(&plist, info(target, cfg))?;
    if target != Target::Macos {
        if target == Target::Ios {
            toolchain(&plist)?;
        }
        // The store asks what the system calls of the engine are for.
        let own = cfg.root.join("PrivacyInfo.xcprivacy");
        let text = if own.is_file() {
            fs::read_to_string(&own)?
        } else {
            include_str!("PrivacyInfo.xcprivacy").into()
        };
        fs::write(contents.join("PrivacyInfo.xcprivacy"), text)?;
    }
    if let Some(icon) = &cfg.icon {
        add_icon(target, &cfg.root.join(icon), &contents, &plist, stage)?;
    }
    execute(Command::new("plutil").arg("-lint").arg(&plist))?;
    let executable = dir.join(cfg.bin());
    fs::copy(products.join(cfg.bin()), &executable)?;
    if Command::new("codesign")
        .arg("-d")
        .arg(&executable)
        .output()?
        .status
        .success()
    {
        execute(
            Command::new("codesign")
                .arg("--remove-signature")
                .arg(&executable),
        )?;
    }
    execute(Command::new("xcrun").args(["strip", "-x"]).arg(&executable))?;
    if let Some(identity) = sign {
        let mut signer = Command::new("codesign");
        if target == Target::Ios {
            fs::copy(
                env::var_os("IOS_PROFILE")
                    .context("set IOS_PROFILE to a matching development profile")?,
                app.join("embedded.mobileprovision"),
            )?;
            signer
                .arg("--entitlements")
                .arg(env::var_os("IOS_ENTITLEMENTS").context("set IOS_ENTITLEMENTS")?);
        }
        execute(signer.args(["--force", "--sign"]).arg(identity).arg(&app))?;
        execute(
            Command::new("codesign")
                .args(["--verify", "--strict"])
                .arg(&app),
        )?;
    } else {
        eprintln!(
            "Built for iOS without a development signature. Installation requires a signing identity, provisioning profile and entitlements."
        );
    }
    if target == Target::Ios && app.join("embedded.mobileprovision").is_file() {
        // What Transporter and `altool` upload.
        let load = tempfile::tempdir_in(stage)?;
        let payload = load.path().join("Payload");
        fs::create_dir(&payload)?;
        execute(
            Command::new("ditto")
                .arg(&app)
                .arg(payload.join(app.file_name().unwrap())),
        )?;
        execute(
            Command::new("ditto")
                .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
                .arg(&payload)
                .arg(stage.join(format!("{}.ipa", cfg.bin()))),
        )?;
    }
    Ok(app)
}
fn answer(command: &mut Command) -> Result<String> {
    let out = command.output()?;
    ensure!(out.status.success(), "{command:?} failed");
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}
/// The store refuses an app that does not say what it was built with.
fn toolchain(plist: &Path) -> Result<()> {
    let sdk = |what: &str| answer(Command::new("xcrun").args(["--sdk", "iphoneos", what]));
    let (version, build) = (sdk("--show-sdk-version")?, sdk("--show-sdk-build-version")?);
    let xcode = answer(Command::new("xcodebuild").arg("-version"))?;
    let mut words = xcode
        .split_whitespace()
        .filter(|w| !matches!(*w, "Xcode" | "Build" | "version"));
    // 26.1.1 is written as 2611.
    let digits: Vec<u32> = words
        .next()
        .unwrap_or("0")
        .split('.')
        .filter_map(|n| n.parse().ok())
        .collect();
    let part = |i: usize| digits.get(i).copied().unwrap_or(0);
    let number = format!("{:04}", part(0) * 100 + part(1) * 10 + part(2));
    let system = answer(Command::new("sw_vers").arg("-buildVersion"))?;
    for (key, value) in [
        ("DTPlatformName", "iphoneos".to_owned()),
        ("DTPlatformVersion", version.clone()),
        ("DTPlatformBuild", build.clone()),
        ("DTSDKName", format!("iphoneos{version}")),
        ("DTSDKBuild", build),
        ("DTXcode", number),
        ("DTXcodeBuild", words.next().unwrap_or_default().to_owned()),
        (
            "DTCompiler",
            "com.apple.compilers.llvm.clang.1_0".to_owned(),
        ),
        ("BuildMachineOSBuild", system),
    ] {
        execute(
            Command::new("plutil")
                .args(["-replace", key, "-string", &value])
                .arg(plist),
        )?;
    }
    Ok(())
}
/// Every size is made from one image.
fn add_icon(
    target: Target,
    icon: &Path,
    contents: &Path,
    plist: &Path,
    stage: &Path,
) -> Result<()> {
    let about = answer(
        Command::new("sips")
            .args(["-g", "pixelWidth", "-g", "pixelHeight", "-g", "hasAlpha"])
            .arg(icon),
    )
    .with_context(|| format!("read the icon {}", icon.display()))?;
    ensure!(
        about.contains("pixelWidth: 1024") && about.contains("pixelHeight: 1024"),
        "The icon has to be a PNG of 1024 x 1024 pixels."
    );
    let phone = target != Target::Macos;
    ensure!(
        !phone || about.contains("hasAlpha: no"),
        "The icon must not be transparent. Save it without an alpha channel."
    );
    let temp = tempfile::tempdir_in(stage)?;
    let catalog = temp.path().join("Assets.xcassets");
    let set = catalog.join("AppIcon.appiconset");
    fs::create_dir_all(&set)?;
    let info = serde_json::json!({"author": "rnkit", "version": 1});
    let mut images = Vec::new();
    if phone {
        fs::copy(icon, set.join("icon.png"))?;
        images.push(serde_json::json!({
            "filename": "icon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"
        }));
    } else {
        for points in [16, 32, 128, 256, 512] {
            for scale in [1, 2] {
                let (pixels, name) = (points * scale, format!("{points}-{scale}.png"));
                let pixels = pixels.to_string();
                execute(
                    Command::new("sips")
                        .args(["-z", &pixels, &pixels])
                        .arg(icon)
                        .arg("--out")
                        .arg(set.join(&name))
                        .stdout(std::process::Stdio::null()),
                )?;
                images.push(serde_json::json!({
                    "filename": name, "idiom": "mac", "scale": format!("{scale}x"),
                    "size": format!("{points}x{points}")
                }));
            }
        }
    }
    let list = serde_json::json!({"images": images, "info": info});
    fs::write(set.join("Contents.json"), serde_json::to_vec(&list)?)?;
    fs::write(
        catalog.join("Contents.json"),
        serde_json::to_vec(&serde_json::json!({"info": info}))?,
    )?;
    let out = if phone {
        contents.to_owned()
    } else {
        contents.join("Resources")
    };
    fs::create_dir_all(&out)?;
    let partial = temp.path().join("icon.plist");
    let (platform, oldest) = match target {
        Target::Ios => ("iphoneos", "16.0"),
        Target::IosSim => ("iphonesimulator", "16.0"),
        _ => ("macosx", "11.0"),
    };
    let mut tool = Command::new("xcrun");
    tool.args([
        "actool",
        "--app-icon",
        "AppIcon",
        "--errors",
        "--platform",
        platform,
    ])
    .args([
        "--minimum-deployment-target",
        oldest,
        "--output-partial-info-plist",
    ])
    .arg(&partial)
    .arg("--compile")
    .arg(&out);
    if phone {
        tool.args(["--target-device", "iphone", "--target-device", "ipad"]);
    }
    execute(tool.arg(&catalog).stdout(std::process::Stdio::null()))?;
    execute(
        Command::new("/usr/libexec/PlistBuddy")
            .arg("-c")
            .arg(format!("Merge {}", partial.display()))
            .arg(plist),
    )
}
pub(super) fn launch(
    target: Target,
    cfg: &Config,
    path: &Path,
    device: Option<&str>,
) -> Result<()> {
    if target == Target::Macos {
        return execute(Command::new("open").arg(path));
    }
    if target == Target::IosSim {
        let id = device.unwrap_or("booted");
        execute(
            Command::new("xcrun")
                .args(["simctl", "install", id])
                .arg(path),
        )?;
        execute(Command::new("xcrun").args([
            "simctl",
            "launch",
            "--terminate-running-process",
            id,
            &cfg.bundle_id,
        ]))
    } else {
        let id = device.context("pass --device with the development iPhone or iPad identifier")?;
        ensure!(
            path.join("embedded.mobileprovision").is_file(),
            "cannot install unsigned build"
        );
        execute(
            Command::new("xcrun")
                .args(["devicectl", "device", "install", "app", "--device", id])
                .arg(path),
        )?;
        execute(Command::new("xcrun").args([
            "devicectl",
            "device",
            "process",
            "launch",
            "--device",
            id,
            &cfg.bundle_id,
        ]))
    }
}
