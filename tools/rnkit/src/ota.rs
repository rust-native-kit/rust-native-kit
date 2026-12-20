//! Signing is a CLI-only capability. Inputs are secret-file paths, never
//! secret values in arguments, generated app sources, logs or bundle files.
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use rnkit_build::Target;
use rnkit_ota::{Host, sign};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub struct Options {
    #[command(subcommand)]
    operation: Action,
}
#[derive(Args)]
struct Identity {
    #[arg(long)]
    app_id: Option<String>,
    #[arg(long)]
    target: Target,
    #[arg(long)]
    host_api: Option<u32>,
    /// Pinned offline root public key in hex.
    #[arg(long)]
    root: Option<String>,
}
impl Identity {
    fn host(&self, manifest: &Path, installed: Option<u64>) -> Result<Host> {
        let project = if manifest.is_file() && rnkit_build::Project::is_app(manifest)? {
            Some(rnkit_build::Project::read(&manifest.canonicalize()?)?)
        } else {
            None
        };
        if let Some(config) = project.as_ref().and_then(|app| app.config().ota.as_ref()) {
            let mut host = config.host(self.target.name())?;
            ensure!(
                self.app_id.as_ref().is_none_or(|id| id == &host.app_id)
                    && self
                        .root
                        .as_ref()
                        .is_none_or(|root| root.eq_ignore_ascii_case(&config.root))
                    && self.host_api.is_none_or(|v| v == host.host_api),
                "OTA identity conflicts with package.metadata.rnkit.ota"
            );
            if let Some(v) = installed {
                host.code_version = v;
            }
            return Ok(host);
        }
        Ok(Host {
            app_id: self.app_id.clone().context("set ota.app_id or --app-id")?,
            target: self.target.name().into(),
            code_version: installed.unwrap_or(0),
            host_api: self.host_api.context("set ota.host_api or --host-api")?,
            root: public(self.root.as_deref().context("set ota.root or --root")?)?,
        })
    }
}
#[derive(Subcommand)]
enum Action {
    /// Print a public key from a raw 32-byte secret file.
    Public {
        #[arg(long)]
        seed_file: PathBuf,
    },
    /// Run offline with the authority key. Output a public certificate.
    Authorize {
        #[arg(long)]
        root_seed_file: PathBuf,
        #[arg(long)]
        app_id: String,
        #[arg(long)]
        signer: String,
        #[arg(long)]
        epoch: u64,
        /// Expiration as a UTC Unix timestamp in seconds.
        #[arg(long)]
        expires: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compile the app without dev hooks and create a signed release directory.
    Pack {
        #[command(flatten)]
        identity: Identity,
        #[arg(long)]
        code_version: u64,
        #[arg(long)]
        certificate: PathBuf,
        #[arg(long)]
        signer_seed_file: PathBuf,
        #[arg(long)]
        expires: u64,
        #[arg(long, default_value_t = 100)]
        rollout: u8,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_delimiter = ',')]
        features: Vec<String>,
    },
    /// Authenticate metadata and image for a specific installed host.
    Verify {
        #[command(flatten)]
        identity: Identity,
        #[arg(long)]
        installed: Option<u64>,
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        image: PathBuf,
    },
}
fn public(value: &str) -> Result<[u8; 32]> {
    hex::decode(value)?
        .try_into()
        .ok()
        .context("expected a 32-byte public key")
}
fn seed(file: &Path) -> Result<[u8; 32]> {
    let meta = fs::metadata(file)?;
    ensure!(
        meta.is_file() && meta.len() == 32,
        "expected exactly 32 random bytes"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            meta.permissions().mode() & 0o077 == 0,
            "restrict signing key permissions to its owner"
        );
    }
    fs::read(file)?
        .try_into()
        .ok()
        .context("invalid secret file")
}
fn create(path: &Path, body: &[u8]) -> Result<()> {
    let mut file = fs::File::create_new(path)?;
    file.write_all(body)?;
    file.sync_all()?;
    Ok(())
}
impl Options {
    pub fn execute(self, manifest: &Path) -> Result<()> {
        match self.operation {
            Action::Public { seed_file } => {
                println!("{}", hex::encode(sign::public(seed(&seed_file)?)?))
            }
            Action::Authorize {
                root_seed_file,
                app_id,
                signer,
                epoch,
                expires,
                out,
            } => {
                let cert = sign::authorize(
                    seed(&root_seed_file)?,
                    app_id,
                    public(&signer)?,
                    epoch,
                    expires,
                )?;
                create(&out, &serde_json::to_vec_pretty(&cert)?)?;
            }
            Action::Pack {
                identity,
                code_version,
                certificate,
                signer_seed_file,
                expires,
                rollout,
                out,
                features,
            } => {
                ensure!(!out.exists(), "choose a new release directory");
                let host = identity.host(manifest, None)?;
                ensure!(
                    code_version > host.code_version,
                    "patch must be newer than the bundled code_version"
                );
                let cert = serde_json::from_slice(&fs::read(certificate)?)?;
                rnkit_build::Project::read(&manifest.canonicalize()?)?.check(identity.target)?;
                let update = rnkit_dev::release_image(manifest, &features)?;
                let image = update.image;
                let package = sign::Package {
                    code_version,
                    host_api: host.host_api,
                    target: host.target.clone(),
                    expires,
                    rollout_percent: rollout,
                    bridge_version: update.bridge,
                };
                let (name, index) = package.sign(cert, seed(&signer_seed_file)?, &image)?;
                host.verify_as(update.bridge, &index, &image)?;
                if !update.apis.is_empty() {
                    println!(
                        "The update calls {} #[api] function{} of the app: {}.\nAn app takes it only if it was built with each of them as it is now.",
                        update.apis.len(),
                        if update.apis.len() == 1 { "" } else { "s" },
                        update.apis.join(", ")
                    );
                }
                if !update.views.is_empty() {
                    println!(
                        "The installed app must provide matching #[native_view] factories for {}.",
                        update.views.join(", ")
                    );
                }
                fs::create_dir_all(out.join("patches"))?;
                create(&out.join(&name), &image)?;
                create(&out.join("latest.json"), &index)?;
                println!(
                    "Signed {name} ({} bytes). No upload performed.",
                    image.len()
                );
            }
            Action::Verify {
                identity,
                installed,
                index,
                image,
            } => {
                ensure!(
                    fs::metadata(&index)?.len() <= rnkit_ota::MAX_INDEX as u64
                        && fs::metadata(&image)?.len() <= rnkit_ota::MAX_PATCH as u64,
                    "oversized update"
                );
                let host = identity.host(manifest, installed)?;
                ensure!(
                    installed.is_some() || host.code_version > 0,
                    "set ota.code_version or pass --installed to verify an update"
                );
                let version = host.verify(&fs::read(index)?, &fs::read(image)?)?;
                println!("Verified code version {version}");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_controls_pack_and_verify_identity() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let manifest = tmp.path().join("Cargo.toml");
        let root = hex::encode(sign::public([7; 32])?);
        fs::write(
            &manifest,
            format!(
                r#"
[package]
name = "fixture"
version = "0.1.0"
[package.metadata.rnkit]
targets = ["ios"]
[package.metadata.rnkit.app]
display_name = "Test"
[package.metadata.rnkit.ota]
app_id = "dev.fixture"
host_api = 2
code_version = 12
root = "{root}"
[package.metadata.rnkit.ota.feeds]
ios = "https://example.org/updates"
"#
            ),
        )?;
        let mut id = Identity {
            target: Target::Ios,
            app_id: None,
            host_api: None,
            root: None,
        };
        let host = id.host(&manifest, None)?;
        assert_eq!(host.code_version, 12);
        assert_eq!(host.host_api, 2);
        assert_eq!(host.app_id, "dev.fixture");
        assert_eq!(host.root, sign::public([7; 32])?);
        assert_eq!(id.host(&manifest, Some(15))?.code_version, 15);
        id.app_id = Some("dev.other".into());
        assert!(id.host(&manifest, None).is_err());
        id.app_id = Some(host.app_id);
        id.host_api = Some(1);
        assert!(id.host(&manifest, None).is_err());
        id.host_api = Some(2);
        id.root = Some(hex::encode(sign::public([8; 32])?));
        assert!(id.host(&manifest, None).is_err());
        id.root = Some(root.to_uppercase());
        assert!(id.host(&manifest, None).is_ok());
        id.target = Target::Windows;
        assert!(id.host(&manifest, None).is_err());
        Ok(())
    }
}
