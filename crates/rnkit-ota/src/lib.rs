//! One application per private update directory. Downloads never replace a
//! running screen. Every launch authenticates the exact bytes it will execute.
#[cfg(feature = "automatic")]
pub mod automatic;
pub mod catalog;
#[cfg(any(test, feature = "catalog"))]
mod store_build;
#[cfg(any(test, feature = "catalog"))]
pub use store_build::StoreBuild;
mod config;
pub use config::Config;
mod store;
use anyhow::{Context, Result, ensure};
use ed25519_compact::{PublicKey, Signature};
use rnkit_vm_engine::{BYTECODE_VERSION, Module};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
pub use store::{Launch, Store};

pub const MAX_PATCH: usize = 16 << 20;
pub const MAX_INDEX: usize = 16 << 10;

#[derive(Debug, Clone)]
pub struct Host {
    pub app_id: String,
    pub target: String,
    pub host_api: u32,
    pub code_version: u64,
    pub root: [u8; 32],
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct Grant {
    app_id: String,
    public_key: String,
    epoch: u64,
    expires: u64,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    grant: Grant,
    signature: String,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct Release {
    app_id: String,
    target: String,
    epoch: u64,
    code_version: u64,
    host_api: u32,
    bytecode_version: u32,
    bridge_version: u16,
    size: usize,
    sha256: String,
    url: String,
    rollout_percent: u8,
    expires: u64,
    patch_signature: String,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct Index {
    certificate: Certificate,
    release: Release,
    signature: String,
}

fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
fn message(tag: &[u8], fields: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = tag.to_vec();
    serde_json::to_writer(&mut bytes, fields)?;
    Ok(bytes)
}
fn verify(pk: &PublicKey, msg: &[u8], sig: &str) -> Result<()> {
    pk.validate().context("invalid OTA public key")?;
    let sig = Signature::from_slice(&hex::decode(sig)?)?;
    pk.verify(msg, &sig).context("invalid OTA signature")
}
fn patch_path(version: u64, hash: &str) -> String {
    format!("patches/{version}-{hash}.patch")
}
impl Host {
    fn index(&self, body: &[u8], fresh: bool) -> Result<Index> {
        self.index_as(rnkit_vm_bridge::VERSION, body, fresh)
    }
    /// `bridge` is the format that the installed app speaks with its screens.
    fn index_as(&self, bridge: u16, body: &[u8], fresh: bool) -> Result<Index> {
        ensure!(body.len() <= MAX_INDEX, "oversized OTA index");
        let index: Index = serde_json::from_slice(body)?;
        let cert = &index.certificate;
        verify(
            &PublicKey::new(self.root),
            &message(b"RNK-delegation-1\0", &cert.grant)?,
            &cert.signature,
        )?;
        let grant = &cert.grant;
        let release = &index.release;
        ensure!(
            !self.app_id.is_empty() && grant.app_id == self.app_id && grant.epoch > 0,
            "incorrect OTA certificate"
        );
        let key = PublicKey::from_slice(&hex::decode(&grant.public_key)?)?;
        verify(
            &key,
            &message(b"RNK-release-1\0", release)?,
            &index.signature,
        )?;
        ensure!(
            release.epoch == grant.epoch
                && release.app_id == self.app_id
                && !self.target.is_empty()
                && release.target == self.target,
            "incorrect OTA target"
        );
        ensure!(
            release.host_api > 0
                && release.host_api <= self.host_api
                && release.bytecode_version == BYTECODE_VERSION
                && release.bridge_version == bridge,
            "incompatible host or VM"
        );
        ensure!(
            release.code_version > self.code_version,
            "obsolete OTA version"
        );
        ensure!(
            release.expires <= grant.expires && (!fresh || now()? < release.expires),
            "expired OTA metadata"
        );
        ensure!(
            release.rollout_percent <= 100
                && release.size > 0
                && release.size <= MAX_PATCH
                && release.sha256.len() == 64
                && release.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                && release.url == patch_path(release.code_version, &release.sha256),
            "invalid OTA artifact"
        );
        Ok(index)
    }
    /// Verify independently of installation, for CI and local release checks.
    pub fn verify(&self, metadata: &[u8], image: &[u8]) -> Result<u64> {
        self.verify_as(rnkit_vm_bridge::VERSION, metadata, image)
    }
    /// Like [`Self::verify`], for an app that was built with another release
    /// of the kit than this code: `bridge` is the format that app speaks.
    pub fn verify_as(&self, bridge: u16, metadata: &[u8], image: &[u8]) -> Result<u64> {
        let index = self.index_as(bridge, metadata, true)?;
        index.authenticate(image)?;
        Ok(index.release.code_version)
    }
}
impl Index {
    fn authenticate(&self, image: &[u8]) -> Result<Module> {
        self.authenticate_bytes(image)?;
        Module::load(image).map_err(anyhow::Error::msg)
    }
    fn authenticate_bytes(&self, image: &[u8]) -> Result<()> {
        let r = &self.release;
        ensure!(
            image.len() == r.size && hex::encode(Sha256::digest(image)) == r.sha256,
            "OTA hash or size mismatch"
        );
        let pk = PublicKey::from_slice(&hex::decode(&self.certificate.grant.public_key)?)?;
        verify(&pk, image, &r.patch_signature)
    }
}

#[cfg(any(test, feature = "sign"))]
pub mod sign;
#[cfg(test)]
mod tests;
