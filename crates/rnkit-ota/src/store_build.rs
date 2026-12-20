//! Compare a candidate with the native code that shipped, without running
//! the app. The JSON is a local build artifact, never part of the feed.
use super::{BYTECODE_VERSION, Config, Host, Module, catalog::PREFIX};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StoreBuild {
    schema: u8,
    app_id: String,
    target: String,
    root: String,
    host_api: u32,
    code_version: u64,
    bridge_version: u16,
    bytecode_version: u32,
    apis: BTreeSet<String>,
    views: BTreeSet<String>,
}

impl StoreBuild {
    /// A binary without the header may have been built with an older kit.
    /// Never treat it as an app with zero registrations.
    pub fn from_binary(expected: &Host, mut bytes: &[u8]) -> Result<Option<Self>> {
        let mut config = None;
        let mut formats = None;
        let mut apis = BTreeSet::new();
        let mut views = BTreeSet::new();
        while let Some(offset) = bytes.windows(PREFIX.len()).position(|v| v == PREFIX) {
            bytes = &bytes[offset + PREFIX.len()..];
            let (header, tail) = bytes.split_first_chunk::<7>().context("short OTA record")?;
            let bridge = u16::from_le_bytes([header[0], header[1]]);
            let bytecode = u32::from_le_bytes([header[2], header[3], header[4], header[5]]);
            ensure!(
                *formats.get_or_insert((bridge, bytecode)) == (bridge, bytecode),
                "different OTA formats in one binary"
            );
            let size = tail
                .iter()
                .position(|b| *b == 0)
                .context("unterminated OTA record")?;
            let value = std::str::from_utf8(&tail[..size])?;
            bytes = &tail[size + 1..];
            match header[6] {
                b'H' => {
                    let metadata: Config = serde_json::from_str(value)?;
                    ensure!(
                        config.is_none(),
                        "multiple OTA configurations in one binary"
                    );
                    config = Some(metadata.host(&expected.target)?);
                }
                b'A' => {
                    apis.insert(value.to_owned());
                }
                b'V' => {
                    views.insert(value.to_owned());
                }
                _ => anyhow::bail!("unknown OTA registration"),
            }
        }
        let Some((bridge_version, bytecode_version)) = formats else {
            return Ok(None);
        };
        let host = config.context("no OTA configuration in the native host")?;
        ensure!(
            host.app_id == expected.app_id
                && host.root == expected.root
                && host.host_api == expected.host_api
                && host.code_version == expected.code_version,
            "the linked OTA configuration differs from Cargo.toml"
        );
        Ok(Some(Self {
            schema: 1,
            app_id: host.app_id,
            target: host.target,
            root: hex::encode(host.root),
            host_api: host.host_api,
            code_version: host.code_version,
            bridge_version,
            bytecode_version,
            apis,
            views,
        }))
    }

    /// A single Android feed serves all the ABIs in the app. Only promise
    /// registrations present in every linked library.
    pub fn intersect(&mut self, other: Self) -> Result<()> {
        ensure!(
            self.schema == other.schema
                && self.app_id == other.app_id
                && self.target == other.target
                && self.root == other.root
                && self.host_api == other.host_api
                && self.code_version == other.code_version
                && self.bridge_version == other.bridge_version
                && self.bytecode_version == other.bytecode_version,
            "inconsistent OTA hosts across Android ABIs"
        );
        self.apis.retain(|k| other.apis.contains(k));
        self.views.retain(|k| other.views.contains(k));
        Ok(())
    }

    pub fn code_version(&self) -> u64 {
        self.code_version
    }

    pub fn check_identity(&self, host: &Host) -> Result<()> {
        ensure!(
            self.schema == 1
                && self.host_api > 0
                && self.code_version > 0
                && self.bridge_version > 0,
            "invalid or unsupported OTA store build"
        );
        ensure!(
            self.target == host.target,
            "store build targets {}, expected {}",
            self.target,
            host.target
        );
        ensure!(
            self.app_id == host.app_id,
            "store build belongs to another app"
        );
        ensure!(
            self.root == hex::encode(host.root),
            "store build has a different OTA root key"
        );
        ensure!(
            self.bytecode_version == BYTECODE_VERSION,
            "store build uses VM bytecode {}, expected {BYTECODE_VERSION}",
            self.bytecode_version
        );
        Ok(())
    }

    /// Check actual image imports, including pages not visited on launch.
    /// A name in the CLI's human-readable summary omits the package and
    /// implementation mark. Both are essential for a compatibility check.
    pub fn check_candidate(
        &self,
        host: &Host,
        version: u64,
        bridge: u16,
        image: &[u8],
    ) -> Result<()> {
        self.check_identity(host)?;
        ensure!(
            version > self.code_version,
            "patch must be newer than store build {}",
            self.code_version
        );
        ensure!(
            host.host_api <= self.host_api,
            "patch needs host API {}, store build has {}",
            host.host_api,
            self.host_api
        );
        ensure!(
            bridge == self.bridge_version,
            "patch needs bridge {bridge}, store build has {}",
            self.bridge_version
        );
        let module = Module::load(image).map_err(anyhow::Error::msg)?;
        self.check_imports(module.imports())
    }

    /// Verify signatures and version constraints against the store host
    /// before trusting any import in a supplied image.
    pub fn verify(&self, host: &Host, index: &[u8], image: &[u8]) -> Result<u64> {
        self.check_identity(host)?;
        let installed = Host {
            host_api: self.host_api.min(host.host_api),
            code_version: self.code_version.max(host.code_version),
            ..host.clone()
        };
        let index = installed.index_as(self.bridge_version, index, true)?;
        let module = index.authenticate(image)?;
        self.check_imports(module.imports())?;
        Ok(index.release.code_version)
    }

    fn check_imports<'a>(&self, imports: impl Iterator<Item = (&'a str, &'a str)>) -> Result<()> {
        let mut missing = BTreeSet::new();
        for (from, key) in imports {
            let (kind, registered) = match (from, key) {
                ("rnkit_api", "$take") | ("rnkit_clock", "system" | "steady") => continue,
                ("rnkit_api", _) => ("#[api]", &self.apis),
                ("rnkit_view", _) => ("#[native_view]", &self.views),
                _ => anyhow::bail!("unsupported OTA import {from}::{key}"),
            };
            if !registered.contains(key) {
                let place = key.rsplit_once('#').map_or(key, |(place, _)| place);
                missing.insert(format!("{kind} {place}"));
            }
        }
        ensure!(
            missing.is_empty(),
            "store build {} is missing or has changed registrations: {}. Restore the matching native code or ship a new store build",
            self.code_version,
            missing.into_iter().collect::<Vec<_>>().join(", ")
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{bundle, host};

    const API: &str = "demo/src/api.rs:read#0123456789abcdef";
    const VIEW: &str = "demo/src/map.rs:map@1#1123456789abcdef";

    fn binary() -> Vec<u8> {
        let host = host();
        let config = Config {
            app_id: host.app_id,
            root: hex::encode(host.root),
            host_api: host.host_api,
            code_version: host.code_version,
            feeds: [(host.target, "https://example.org/ios".into())].into(),
        };
        let config = serde_json::to_string(&config).unwrap();
        let mut bytes = Vec::new();
        for (kind, value) in [(b'A', API), (b'H', &config), (b'V', VIEW)] {
            bytes.extend(b"unrelated bytes");
            bytes.extend(PREFIX);
            bytes.extend(rnkit_vm_bridge::VERSION.to_le_bytes());
            bytes.extend(BYTECODE_VERSION.to_le_bytes());
            bytes.push(kind);
            bytes.extend(value.as_bytes());
            bytes.push(0);
        }
        bytes
    }

    fn build() -> StoreBuild {
        StoreBuild::from_binary(&host(), &binary())
            .unwrap()
            .unwrap()
    }

    #[test]
    fn reads_linked_records_and_rejects_incomplete_or_foreign_hosts() {
        let mut bytes = binary();
        let build = build();
        assert!(build.apis.contains(API) && build.views.contains(VIEW));
        let json = serde_json::to_vec(&build).unwrap();
        assert_eq!(serde_json::from_slice::<StoreBuild>(&json).unwrap(), build);
        assert!(
            StoreBuild::from_binary(&host(), b"old kit")
                .unwrap()
                .is_none()
        );
        let wrong = Host {
            code_version: 12,
            ..host()
        };
        assert!(StoreBuild::from_binary(&wrong, &bytes).is_err());
        bytes.pop();
        assert!(StoreBuild::from_binary(&host(), &bytes).is_err());
        assert!(StoreBuild::from_binary(&host(), PREFIX).is_err());
    }

    #[test]
    fn checks_only_requested_imports_and_compares_the_entire_key() {
        let build = build();
        let check = |key| build.check_imports([("rnkit_api", key)].into_iter());
        check(API).unwrap();
        assert!(check("demo/src/api.rs:read#0123456789abcdee").is_err());
        assert!(check("other/src/api.rs:read#0123456789abcdef").is_err());
        assert!(check(VIEW).is_err());
        let error = build
            .check_imports(
                [
                    ("rnkit_api", "demo/src/api.rs:new#1234"),
                    ("rnkit_view", "demo/src/map.rs:map@2#1123456789abcdef"),
                ]
                .into_iter(),
            )
            .unwrap_err()
            .to_string();
        assert!(error.contains("api.rs:new") && error.contains("map.rs:map@2"));
        build
            .check_imports(
                [
                    ("rnkit_clock", "system"),
                    ("rnkit_clock", "steady"),
                    ("rnkit_api", "$take"),
                    ("rnkit_view", VIEW),
                ]
                .into_iter(),
            )
            .unwrap();
        assert!(
            build
                .check_imports([("rnkit_clock", "unknown")].into_iter())
                .is_err()
        );
    }

    #[test]
    fn a_multi_abi_release_only_promises_common_registrations() {
        let mut first = build();
        let mut second = build();
        second.apis.clear();
        second.views.insert("other".into());
        first.intersect(second).unwrap();
        assert!(first.apis.is_empty());
        assert_eq!(first.views, BTreeSet::from([VIEW.to_string()]));
        let mut different = build();
        different.bridge_version += 1;
        assert!(first.intersect(different).is_err());
    }

    #[test]
    fn build_identity_versions_and_authentication_are_all_required() {
        let mut build = build();
        let host = host();
        let (index, mut image) = bundle(11);
        let bridge = build.bridge_version;
        build.check_candidate(&host, 11, bridge, &image).unwrap();
        assert_eq!(build.verify(&host, &index, &image).unwrap(), 11);
        assert!(build.check_candidate(&host, 10, bridge, &image).is_err());
        assert!(
            build
                .check_candidate(&host, 11, bridge + 1, &image)
                .is_err()
        );
        for bad in [
            Host {
                app_id: "other".into(),
                ..host.clone()
            },
            Host {
                target: "windows".into(),
                ..host.clone()
            },
            Host {
                root: [0; 32],
                ..host.clone()
            },
            Host {
                host_api: host.host_api + 1,
                ..host.clone()
            },
        ] {
            assert!(build.check_candidate(&bad, 11, bridge, &image).is_err());
        }
        image[15] ^= 1;
        assert!(build.verify(&host, &index, &image).is_err());
        build.bytecode_version += 1;
        assert!(build.check_identity(&host).is_err());
    }
}
