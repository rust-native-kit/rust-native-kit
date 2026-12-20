//! Save the native interface beside the build products, outside the signed
//! application and the update feed.
use crate::Target;
use anyhow::{Context, Result};
use rnkit_ota::{Config, StoreBuild};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub fn ota_store_path(root: &Path, target: Target, version: u64) -> PathBuf {
    root.join("target/rnkit/ota/hosts")
        .join(target.name())
        .join(format!("{version}.json"))
}

pub(crate) fn record(
    root: &Path,
    target: Target,
    config: &Config,
    binaries: &[PathBuf],
) -> Result<()> {
    let host = config.host(target.name())?;
    let path = ota_store_path(root, target, host.code_version);
    let mut common: Option<StoreBuild> = None;
    for binary in binaries {
        let data =
            fs::read(binary).with_context(|| format!("reading OTA host {}", binary.display()))?;
        let Some(build) = StoreBuild::from_binary(&host, &data)? else {
            // An older SDK can still build an app. Never reuse a previous
            // build's registration list for an unrecognized executable.
            anyhow::ensure!(
                !path.try_exists()?,
                "no OTA records in {}. Archive the previous store build {} before rebuilding with an older kit",
                binary.display(),
                path.display()
            );
            eprintln!(
                "No OTA store build record available for {}. Update the app's kit to enable compatibility checks.",
                binary.display()
            );
            return Ok(());
        };
        if let Some(common) = &mut common {
            common.intersect(build)?;
        } else {
            common = Some(build);
        }
    }
    let build = common.context("no linked OTA host")?;
    let dir = path.parent().context("missing record directory")?;
    fs::create_dir_all(dir)?;
    let bytes = serde_json::to_vec_pretty(&build)?;
    if path.try_exists()? && fs::read(&path)? != bytes {
        eprintln!(
            "Replacing the OTA store build record for code version {}. Use a new code version for each published build.",
            host.code_version
        );
    }
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    file.persist(&path)?;
    eprintln!("OTA store build record: {}", path.display());
    Ok(())
}
