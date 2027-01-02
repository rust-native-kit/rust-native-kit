//! Select the last *published* verification package of a trusted project.
//! The build directory is immutable. The atomic latest receipt can change
//! while we read it, but this capture always uses the single selected build.
use super::*;

const MAX_RECEIPT: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u32,
    package: String,
    app_id: String,
    profile: String,
    platform: String,
    verification: bool,
    triple: Option<String>,
    artifact: PathBuf,
    // Optional for packages produced before the extra metadata was recorded.
    #[serde(default)]
    simulation_hz: Option<u32>,
    #[serde(default)]
    dimension: Option<String>,
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "expected a regular {}",
        path.display()
    );
    Ok(read_bounded(path, MAX_RECEIPT)?)
}
fn directory(path: &Path) -> Result<()> {
    ensure!(
        path.symlink_metadata()?.is_dir(),
        "expected a local directory {}",
        path.display()
    );
    Ok(())
}

pub(super) fn build_name(value: &str) -> bool {
    value.strip_prefix("build-").is_some_and(|s| {
        !s.is_empty() && s.len() <= 64 && s.bytes().all(|v| v.is_ascii_alphanumeric())
    })
}

pub(super) fn latest(
    mut cfg: Config,
    target: Target,
    profile: &str,
    output: &Path,
) -> Result<(Config, PathBuf)> {
    let root = output.join(&cfg.package);
    let dest = root.join("verification");
    directory(&root)?;
    directory(&dest)?;
    let bytes = regular(&dest.join("latest.json"))?;
    let receipt: Receipt = serde_json::from_value(unique_json(&bytes)?)?;
    cfg.bundle_id.push_str(".qa");
    cfg.title.push_str(" QA");
    ensure!(
        receipt.version == 1
            && receipt.verification
            && receipt.package == cfg.package
            && receipt.app_id == cfg.bundle_id
            && receipt.profile == profile
            && receipt.platform == target.platform().name()
            && receipt.triple.as_deref() == target.triple(),
        "the last package does not match this project, QA identifier, target and profile"
    );
    if let Some(rate) = receipt.simulation_hz {
        ensure!(
            Some(rate) == cfg.simulation_hz,
            "simulation_hz changed since the last build ({rate})"
        );
    }
    if let Some(dim) = &receipt.dimension {
        ensure!(
            Some(dim) == cfg.dimension.as_ref(),
            "dimension changed since the last build ({dim})"
        );
    }
    let path = &receipt.artifact;
    // Reconstruct the expected local filename instead of accepting a command
    // or an arbitrary path from a receipt. Never fall back to a regular app.
    let build = path
        .parent()
        .and_then(Path::to_str)
        .filter(|s| build_name(s))
        .context("invalid QA build directory")?;
    let mut name = cfg.bin().to_owned();
    name.push_str(match target {
        Target::Android => "-debug.apk",
        Target::Windows => ".exe",
        Target::Ios | Target::IosSim | Target::Macos => ".app",
    });
    if target == Target::Ios
        && path
            .file_name()
            .is_some_and(|v| v.to_string_lossy().ends_with("-unsigned.app"))
    {
        bail!("the last iOS app was unsigned. Build it with a development signing identity first");
    }
    let relative = Path::new(build).join(name);
    ensure!(
        path.as_os_str() == relative.as_os_str(),
        "unexpected filename in QA receipt"
    );
    let stage = dest.join(build);
    directory(&stage)?;
    ensure!(
        regular(&stage.join("build.json"))? == bytes,
        "the two build receipts do not match"
    );
    let artifact = dest.join(relative);
    let executable = match target {
        Target::Macos | Target::IosSim | Target::Ios => {
            directory(&artifact)?;
            let mut app = artifact.clone();
            if target == Target::Macos {
                app.push("Contents");
                directory(&app)?;
            }
            ensure!(
                app.join("Info.plist").symlink_metadata()?.is_file(),
                "missing app Info.plist"
            );
            if target == Target::Macos {
                app.push("MacOS");
                directory(&app)?;
            }
            app.join(cfg.bin())
        }
        _ => artifact.clone(),
    };
    let info = executable
        .symlink_metadata()
        .with_context(|| format!("missing {}", executable.display()))?;
    ensure!(
        info.is_file() && info.len() > 0,
        "expected a non-empty local app"
    );
    Ok((cfg, artifact))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn config() -> Config {
        serde_json::from_value(json!({
            "version":1,"package":"walk","bundle_id":"dev.local.walk","title":"Walk",
            "dimension":"2d","simulation_hz":120,
        }))
        .unwrap()
    }
    fn prepare(target: Target) -> Result<(tempfile::TempDir, PathBuf, PathBuf)> {
        let tmp = tempfile::tempdir()?;
        let dest = tmp.path().join("walk/verification");
        let folder = dest.join("build-Aq2Kc5");
        fs::create_dir_all(&folder)?;
        let path = folder.join(match target {
            Target::Android => "walk-debug.apk",
            Target::Windows => "walk.exe",
            _ => "walk.app",
        });
        match target {
            Target::Android | Target::Windows => fs::write(&path, b"test")?,
            _ => {
                let inside = if target == Target::Macos {
                    path.join("Contents")
                } else {
                    path.clone()
                };
                let dir = if target == Target::Macos {
                    inside.join("MacOS")
                } else {
                    inside.clone()
                };
                fs::create_dir_all(&dir)?;
                fs::write(inside.join("Info.plist"), b"test")?;
                fs::write(dir.join("walk"), b"test")?;
            }
        }
        let receipt = json!({
            "version":1,"package":"walk","app_id":"dev.local.walk.qa","profile":"play","verification":true,
            "platform":target.platform().name(),"triple":target.triple(),"artifact":path.strip_prefix(&dest)?,
            "dimension":"2d","simulation_hz":120
        });
        let bytes = serde_json::to_vec_pretty(&receipt)?;
        fs::write(folder.join("build.json"), &bytes)?;
        fs::write(dest.join("latest.json"), &bytes)?;
        Ok((tmp, dest, path))
    }
    #[test]
    fn selects_only_the_requested_platform_and_matching_qa_package() -> Result<()> {
        for t in [
            Target::Windows,
            Target::Macos,
            Target::Android,
            Target::IosSim,
            Target::Ios,
        ] {
            let (tmp, _, expected) = prepare(t)?;
            let (cfg, path) = latest(config(), t, "play", tmp.path())?;
            assert_eq!(cfg.bundle_id, "dev.local.walk.qa");
            assert_eq!(path, expected);
            assert!(latest(config(), t, "release", tmp.path()).is_err());
            let mut changed = config();
            changed.simulation_hz = Some(60);
            assert!(latest(changed, t, "play", tmp.path()).is_err());
            if t != Target::Ios {
                assert!(latest(config(), Target::Ios, "play", tmp.path()).is_err());
            }
        }
        Ok(())
    }
    #[test]
    fn missing_mismatched_or_escaped_receipts_never_fall_back_to_a_game_build() -> Result<()> {
        let t = Target::Android;
        let (tmp, dest, artifact) = prepare(t)?;
        let select = || latest(config(), t, "play", tmp.path());
        let file = dest.join("latest.json");
        let copy = artifact.with_file_name("build.json");
        let original = fs::read(&file)?;
        let mut receipt = unique_json(&original)?;
        fs::write(&copy, b"{}")?;
        assert!(select().is_err());
        for (key, v) in [
            ("verification", json!(false)),
            ("app_id", json!("dev.local.walk")),
            ("package", json!("other")),
            ("platform", json!("macos")),
            ("artifact", json!("../walk-debug.apk")),
            ("artifact", json!("build-Aq2Kc5/../walk-debug.apk")),
            ("artifact", json!("/build-Aq2Kc5/walk-debug.apk")),
        ] {
            let mut data = receipt.clone();
            data[key] = v;
            let bytes = serde_json::to_vec(&data)?;
            fs::write(&file, &bytes)?;
            fs::write(&copy, &bytes)?;
            assert!(select().is_err(), "{key}");
        }
        // Older QA builds can be rerun without repackaging.
        receipt.as_object_mut().unwrap().remove("simulation_hz");
        receipt.as_object_mut().unwrap().remove("dimension");
        let bytes = serde_json::to_vec(&receipt)?;
        fs::write(&file, &bytes)?;
        fs::write(&copy, &bytes)?;
        select()?;
        fs::remove_file(&artifact)?;
        assert!(select().is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&file, &artifact)?;
            assert!(select().is_err());
        }
        Ok(())
    }
    #[test]
    fn reusing_is_explicitly_limited_to_measurement() {
        let a = [
            "bundle",
            "--project",
            ".",
            "--target",
            "android",
            "--reuse-build",
        ];
        assert!(BundleArgs::try_parse_from(a).is_err());
        let b = a.into_iter().chain(["--measure", "--qa-replay"]);
        assert!(BundleArgs::try_parse_from(b).is_ok());
    }
}
