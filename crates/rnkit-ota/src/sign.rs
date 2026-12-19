//! Build machine only. The offline authority and the online signer use
//! separate seeds. Never copy either seed into an app bundle.
use super::*;
use ed25519_compact::{KeyPair, Seed};

fn keys(seed: [u8; 32]) -> Result<KeyPair> {
    ensure!(seed != [0; 32], "invalid empty key");
    Ok(KeyPair::from_seed(Seed::new(seed)))
}
pub fn public(seed: [u8; 32]) -> Result<[u8; 32]> {
    Ok(*keys(seed)?.pk)
}
pub fn authorize(
    root_seed: [u8; 32],
    app_id: String,
    signer: [u8; 32],
    epoch: u64,
    expires: u64,
) -> Result<Certificate> {
    let root = keys(root_seed)?;
    PublicKey::new(signer).validate()?;
    ensure!(
        *root.pk != signer && epoch > 0 && expires > now()? && !app_id.is_empty(),
        "invalid delegation"
    );
    let grant = Grant {
        app_id,
        public_key: hex::encode(signer),
        epoch,
        expires,
    };
    let signature = hex::encode(root.sk.sign(message(b"RNK-delegation-1\0", &grant)?, None));
    Ok(Certificate { grant, signature })
}
pub struct Package {
    pub target: String,
    pub code_version: u64,
    pub host_api: u32,
    pub rollout_percent: u8,
    pub expires: u64,
    /// The format that the screens of this update speak with the app. It
    /// comes from the kit that the app was compiled with, which can be
    /// another release than the tool that signs.
    pub bridge_version: u16,
}
impl Package {
    /// Returns the immutable artifact path and the signed latest.json.
    pub fn sign(
        &self,
        cert: Certificate,
        seed: [u8; 32],
        image: &[u8],
    ) -> Result<(String, Vec<u8>)> {
        let signer = keys(seed)?;
        ensure!(
            hex::encode(*signer.pk) == cert.grant.public_key,
            "incorrect signing key"
        );
        ensure!(
            now()? < self.expires,
            "the update has to expire later than now (--expires {})",
            self.expires
        );
        ensure!(
            self.expires <= cert.grant.expires,
            "the update expires after its certificate ({} > {}). Use an earlier --expires, or authorize the signer for longer",
            self.expires,
            cert.grant.expires
        );
        ensure!(
            self.rollout_percent <= 100
                && self.code_version > 0
                && self.host_api > 0
                && !self.target.is_empty()
                && image.len() <= MAX_PATCH,
            "invalid release"
        );
        Module::load(image).map_err(anyhow::Error::msg)?;
        let sha256 = hex::encode(Sha256::digest(image));
        let url = patch_path(self.code_version, &sha256);
        let release = Release {
            app_id: cert.grant.app_id.clone(),
            epoch: cert.grant.epoch,
            target: self.target.clone(),
            code_version: self.code_version,
            host_api: self.host_api,
            rollout_percent: self.rollout_percent,
            expires: self.expires,
            bytecode_version: BYTECODE_VERSION,
            bridge_version: self.bridge_version,
            size: image.len(),
            sha256,
            url: url.clone(),
            patch_signature: hex::encode(signer.sk.sign(image, None)),
        };
        let signature = hex::encode(signer.sk.sign(message(b"RNK-release-1\0", &release)?, None));
        Ok((
            url,
            serde_json::to_vec(&Index {
                certificate: cert,
                release,
                signature,
            })?,
        ))
    }
}
