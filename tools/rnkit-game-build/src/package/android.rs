use super::*;
pub(crate) mod app;
fn env_path(name: &str) -> Option<PathBuf> {
    env::var_os(name).filter(|v| !v.is_empty()).map(Into::into)
}
pub(super) fn sdk() -> Result<PathBuf> {
    env_path("ANDROID_HOME")
        .or_else(|| env_path("ANDROID_SDK_ROOT"))
        .or_else(|| env_path("HOME").map(|v| v.join("Library/Android/sdk")))
        .filter(|p| p.is_dir())
        .context("set ANDROID_HOME to the Android SDK")
}
fn root() -> Result<PathBuf> {
    if let Some(p) = env_path("ANDROID_NDK_HOME").or_else(|| env_path("ANDROID_NDK_ROOT")) {
        return Ok(p);
    }
    latest(&sdk()?.join("ndk"))
}
fn latest(dir: &Path) -> Result<PathBuf> {
    fs::read_dir(dir)
        .with_context(|| format!("open {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .filter_map(|p| {
            let nums = p
                .file_name()?
                .to_str()?
                .split('.')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            Some((nums, p))
        })
        .max()
        .map(|(_, p)| p)
        .with_context(|| format!("no stable tools in {}", dir.display()))
}
fn ndk_binary(name: &str) -> Result<PathBuf> {
    let exe = format!("{name}{}", env::consts::EXE_SUFFIX);
    fs::read_dir(root()?.join("toolchains/llvm/prebuilt"))?
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("bin").join(&exe))
        .find(|p| p.is_file())
        .with_context(|| format!("missing NDK tool {exe}"))
}
pub(super) fn ndk(command: &mut Command) -> Result<()> {
    command
        .args(["ndk", "-t", "arm64-v8a", "-P", "26"])
        .env("ANDROID_NDK_HOME", root()?)
        .env("ANDROID_HOME", sdk()?);
    let name = "CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS";
    let mut flags = env::var(name).unwrap_or_default();
    flags.push_str(" -C link-arg=-Wl,-z,max-page-size=16384");
    command.env(name, flags);
    Ok(())
}
pub(super) fn java(name: &str) -> Command {
    match env_path("JAVA_HOME") {
        Some(root) => Command::new(root.join("bin").join(name)),
        None => Command::new(name),
    }
}
fn build_tools(sdk: &Path) -> Result<PathBuf> {
    let dir = sdk.join("build-tools");
    if let Ok(version) = env::var("BUILD_TOOLS") {
        Ok(dir.join(version))
    } else {
        latest(&dir)
    }
}

pub(super) fn check_sdk() -> Result<String> {
    let sdk = sdk()?;
    let tools = build_tools(&sdk)?;
    let mut files = vec![sdk.join("platforms/android-36/android.jar")];
    for name in ["aapt2", "zipalign"] {
        files.push(tools.join(format!("{name}{}", env::consts::EXE_SUFFIX)));
    }
    files.push(tools.join(if cfg!(windows) {
        "apksigner.bat"
    } else {
        "apksigner"
    }));
    let missing = files
        .iter()
        .filter(|p| !p.is_file())
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>();
    ensure!(missing.is_empty(), "Missing {}", missing.join(", "));
    Ok(format!("Android 36 and build tools in {}", tools.display()))
}
pub(super) fn check_ndk() -> Result<String> {
    let root = root()?;
    for name in ["clang", "llvm-strip", "llvm-readelf"] {
        ndk_binary(name).with_context(|| format!("Find {name} in {}", root.display()))?;
    }
    Ok(format!("NDK in {}", root.display()))
}

fn manifest(cfg: &Config) -> String {
    format!(
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{}" android:versionCode="{}" android:versionName="{}">
<uses-sdk android:minSdkVersion="26" android:targetSdkVersion="36"/>
<uses-feature android:name="android.hardware.vulkan.version" android:version="0x00401000" android:required="false"/>
<application android:label="{}"{} android:hasCode="false" android:debuggable="true" android:theme="@android:style/Theme.Material.NoActionBar.Fullscreen">
<activity android:name="android.app.NativeActivity" android:exported="true" android:screenOrientation="{}" android:configChanges="orientation|screenSize|keyboardHidden|keyboard|density|uiMode|screenLayout|smallestScreenSize">
<meta-data android:name="android.app.lib_name" android:value="{}"/>
<intent-filter>
<action android:name="android.intent.action.MAIN"/>
<category android:name="android.intent.category.LAUNCHER"/>
</intent-filter>
</activity>
</application>
</manifest>"#,
        cfg.bundle_id,
        cfg.build(),
        cfg.release(),
        xml(&cfg.title),
        if cfg.icon.is_some() {
            " android:icon=\"@mipmap/icon\""
        } else {
            ""
        },
        match cfg.orientation {
            Orientation::Landscape => "sensorLandscape",
            Orientation::Portrait => "sensorPortrait",
            Orientation::Any => "fullSensor",
        },
        cfg.lib()
    )
}
// A cdylib may link with unresolved symbols. Check the file that actually
// goes into the APK, after stripping, using the loader's dynamic symbols.
fn check_native_activity(elf: &Path) -> Result<()> {
    let result = Command::new(ndk_binary("llvm-readelf")?)
        .args(["-lW", "--dyn-syms"])
        .arg(elf)
        .output()?;
    ensure!(
        result.status.success(),
        "could not read Android ELF headers"
    );
    validate_elf(&String::from_utf8_lossy(&result.stdout))
        .with_context(|| format!("invalid Android library {}", elf.display()))
}

fn validate_elf(data: &str) -> Result<()> {
    let mut found = false;
    let mut entry = false;
    for line in data
        .lines()
        .filter(|s| s.contains("android_main") || s.contains("ANativeActivity_onCreate"))
    {
        // Num: Value Size Type Bind Vis Ndx Name
        let mut columns = line.split_whitespace().skip(3);
        let (Some(kind), Some(bind), Some(vis), Some(section), Some(name)) = (
            columns.next(),
            columns.next(),
            columns.next(),
            columns.next(),
            columns.next(),
        ) else {
            continue;
        };
        let name = name.split('@').next().unwrap_or_default();
        if name == "android_main" && section == "UND" && bind != "WEAK" {
            bail!(
                "unresolved android_main. Provide the Android entry from `rnkit game init` for a standalone game, or use `rnkit build android` for an embedded RNKit screen"
            );
        }
        if name == "ANativeActivity_onCreate"
            && kind == "FUNC"
            && matches!(bind, "GLOBAL" | "WEAK")
            && matches!(vis, "DEFAULT" | "PROTECTED")
            && section != "UND"
        {
            entry = true;
        }
    }
    for line in data
        .lines()
        .map(str::trim_start)
        .filter(|v| v.starts_with("LOAD "))
    {
        let value = line
            .split_whitespace()
            .last()
            .context("missing alignment")?;
        let alignment = u64::from_str_radix(value.trim_start_matches("0x"), 16)?;
        ensure!(alignment >= 16384, "insufficient segment alignment {value}");
        found = true;
    }
    ensure!(found, "missing ELF LOAD headers");
    ensure!(
        entry,
        "missing exported ANativeActivity_onCreate. This APK starts android.app.NativeActivity. Use `rnkit build android` for a regular RNKit Activity"
    );
    Ok(())
}
pub(super) fn bundle(
    cfg: &Config,
    products: &Path,
    stage: &Path,
    output: &Path,
) -> Result<PathBuf> {
    let tmp = tempfile::tempdir_in(stage)?;
    let temp = tmp.path();
    let manifest_path = temp.join("AndroidManifest.xml");
    fs::write(&manifest_path, manifest(cfg))?;
    let sdk = sdk()?;
    let tools = build_tools(&sdk)?;
    let lib = format!("lib{}.so", cfg.lib());
    let archive = format!("lib/arm64-v8a/{lib}");
    let native = temp.join(&archive);
    fs::create_dir_all(native.parent().unwrap())?;
    // Write straight to the disposable staging area. Preserve the Cargo
    // product (including its symbols) without first copying it in full.
    execute(
        Command::new(ndk_binary("llvm-strip")?)
            .args(["--strip-unneeded", "-o"])
            .arg(&native)
            .arg(products.join(&lib)),
    )?;
    check_native_activity(&native)?;
    let unsigned = temp.join("unsigned.apk");
    let mut resources = None;
    if let Some(icon) = &cfg.icon {
        let folder = temp.join("res/mipmap-xxxhdpi");
        fs::create_dir_all(&folder)?;
        let icon = cfg.root.join(icon);
        fs::copy(&icon, folder.join("icon.png"))
            .with_context(|| format!("read the icon {}", icon.display()))?;
        let packed = temp.join("res.zip");
        execute(
            Command::new(tools.join("aapt2"))
                .args(["compile", "--dir"])
                .arg(temp.join("res"))
                .arg("-o")
                .arg(&packed),
        )?;
        resources = Some(packed);
    }
    execute(
        Command::new(tools.join("aapt2"))
            .args(["link", "-I"])
            .arg(sdk.join("platforms/android-36/android.jar"))
            .arg("--manifest")
            .arg(manifest_path)
            .arg("-o")
            .arg(&unsigned)
            .args(resources),
    )?;
    execute(
        java("jar")
            .current_dir(temp)
            .args(["--update", "--file"])
            .arg(&unsigned)
            .args(["--no-compress", &archive]),
    )?;
    // The APK now contains the stripped library. Drop temporary copies
    // before creating the next large file, especially for 3D debug builds.
    fs::remove_file(&native)?;
    let apk = stage.join(format!("{}-debug.apk", cfg.bin()));
    sign(&unsigned, &apk, output)?;
    Ok(apk)
}
/// Sign with the key of this computer, which only tests on devices.
fn sign(unsigned: &Path, apk: &Path, output: &Path) -> Result<()> {
    let tools = build_tools(&sdk()?)?;
    let tmp = tempfile::tempdir_in(output)?;
    let temp = tmp.path();
    let aligned = temp.join("aligned.apk");
    let align = tools.join("zipalign");
    execute(
        Command::new(&align)
            .args(["-P", "16", "4"])
            .arg(unsigned)
            .arg(&aligned),
    )?;
    // Local debug identity only. Always kept outside the published directory.
    let key = output.join("android-debug.jks");
    if !key.exists() {
        let new = temp.join("android-debug.jks");
        execute(
            java("keytool")
                .args(["-genkeypair", "-keystore"])
                .arg(&new)
                .args([
                    "-storepass",
                    "android",
                    "-keypass",
                    "android",
                    "-alias",
                    "androiddebugkey",
                    "-keyalg",
                    "RSA",
                    "-validity",
                    "3650",
                    "-dname",
                    "CN=RNKit Local Debug",
                ]),
        )?;
        fs::rename(new, &key)?;
    }
    let signer = tools.join(if cfg!(windows) {
        "apksigner.bat"
    } else {
        "apksigner"
    });
    execute(
        Command::new(&signer)
            .args(["sign", "--ks"])
            .arg(key)
            .args(["--ks-pass", "pass:android", "--out"])
            .arg(apk)
            .arg(aligned),
    )?;
    execute(Command::new(signer).arg("verify").arg(apk))?;
    execute(Command::new(align).args(["-c", "-P", "16", "4"]).arg(apk))?;
    Ok(())
}
pub(super) fn launch(cfg: &Config, path: &Path, device: Option<&str>) -> Result<()> {
    let activity = format!("{}/android.app.NativeActivity", cfg.bundle_id);
    start(path, device, &["am", "start", "-n", &activity])
}
pub(super) fn launch_app(cfg: &Config, path: &Path, device: Option<&str>) -> Result<()> {
    // The name that the starter gives to the Activity of an app.
    let name = format!("{}_app", cfg.package.replace('-', "_"));
    let activity = format!("{}/dev.rnkit.app_{name}.MainActivity", cfg.bundle_id);
    start(path, device, &["am", "start", "-n", &activity])
}
fn start(path: &Path, device: Option<&str>, open: &[&str]) -> Result<()> {
    let adb = sdk()?.join("platform-tools/adb");
    let command = || {
        let mut cmd = Command::new(&adb);
        if let Some(v) = device {
            cmd.args(["-s", v]);
        }
        cmd
    };
    execute(
        command()
            .args(["install", "--no-incremental", "-r"])
            .arg(path),
    )?;
    execute(command().arg("shell").args(open))
}

#[cfg(test)]
mod tests;
