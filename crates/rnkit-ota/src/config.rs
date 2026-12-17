//! The same public metadata is checked when building, packing and launching.
use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app_id: String,
    pub root: String,
    pub host_api: u32,
    pub code_version: u64,
    pub feeds: BTreeMap<String, String>,
}

pub(crate) fn validate_url(url: &str) -> Result<()> {
    let parsed = url
        .parse::<http::Uri>()
        .context("expected HTTPS update directory")?;
    ensure!(
        parsed.scheme_str() == Some("https")
            && parsed.host().is_some_and(|h| !h.is_empty())
            && !url.contains(['?', '#', '@', '\\'])
            && !url.chars().any(char::is_whitespace)
            && !parsed.path().split('/').any(|p| p == ".." || p == "."),
        "expected HTTPS update directory without credentials, query or fragment"
    );
    Ok(())
}
impl Config {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.feeds.is_empty(),
            "ota.feeds needs at least one native target"
        );
        ensure!(
            (1..=160).contains(&self.app_id.len())
                && self.app_id.split('.').all(|s| !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))),
            "invalid ota.app_id"
        );
        ensure!(
            self.code_version > 0 && self.host_api > 0,
            "ota.code_version and ota.host_api must be positive"
        );
        let key = PublicKey::from_slice(&hex::decode(&self.root).context("invalid ota.root")?)?;
        key.validate().context("invalid OTA root public key")?;
        for (target, feed) in &self.feeds {
            ensure!(
                matches!(target.as_str(), "ios" | "macos" | "android" | "windows"),
                "unsupported OTA target {target}"
            );
            validate_url(feed)?;
        }
        Ok(())
    }
    pub fn host(&self, target: &str) -> Result<Host> {
        self.validate()?;
        ensure!(self.feeds.contains_key(target), "no OTA feed for {target}");
        Ok(Host {
            app_id: self.app_id.clone(),
            target: target.into(),
            host_api: self.host_api,
            code_version: self.code_version,
            root: hex::decode(&self.root)?
                .try_into()
                .map_err(|_| anyhow::anyhow!("invalid root public key"))?,
        })
    }
}
