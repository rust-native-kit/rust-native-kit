//! Native host inputs travel inside their adapter crates. A registry cache,
// git dependency or patch need not share the workspace directory layout.
use super::{graph::Graph, stage::Tree};
use crate::Target;
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

const WINDOWS: &[&str] = &[
    "WinUIViews.cs",
    "RnkitImage.cs",
    "RnkitList.cs",
    "src/Action.xaml",
];
const ANDROID: &[&str] = &[
    "kotlin/dev/rnkit/AndroidViews.kt",
    "kotlin/dev/rnkit/RnkitImages.kt",
    "kotlin/dev/rnkit/RnkitList.kt",
    "kotlin/dev/rnkit/RnkitNotices.kt",
    "kotlin/dev/rnkit/RnkitResults.kt",
];
const ANDROID_SDK: &[&str] = &["java/dev/rnkit/Components.java"];

impl Graph {
    /// Keep the source layout used by editable Gradle/MSBuild host projects.
    /// This is a small, explicit set. No other files from a package are globbed.
    pub(crate) fn stage_sdk(&self, target: Target, generated: &Path) -> Result<PathBuf> {
        let mut tree = Tree::default();
        let mut add = |chain: &[&str], sources: &[&str]| -> Result<()> {
            let package = self.package_directory(chain)?;
            let adapter = chain.last().context("missing platform adapter")?;
            for source in sources {
                let file = package.join(source);
                ensure!(
                    file.is_file() && !file.is_symlink(),
                    "missing required {adapter} host source {}",
                    file.display()
                );
                tree.add(
                    &format!("platforms/{}/{adapter}/{source}", target.name()),
                    fs::read(&file).with_context(|| format!("reading {}", file.display()))?,
                )?;
            }
            Ok(())
        };
        match target {
            Target::Windows => add(&["rust-native-kit", "rnkit-windows"], WINDOWS)?,
            Target::Android => {
                add(&["rust-native-kit", "rnkit-android"], ANDROID)?;
                add(
                    &["rust-native-kit", "rnkit-android", "rnkit-android-sdk"],
                    ANDROID_SDK,
                )?;
            }
            _ => bail!("{} does not need separate host sources", target.name()),
        }
        let destination = generated.join("sdk");
        tree.save(&destination)?;
        Ok(destination)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn package_routes_follow_the_host_and_exclude_dev_only_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let package = |id: &str, name: &str| {
            let path = tmp.path().join(id);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("Cargo.toml"), "").unwrap();
            json!({"id": id, "name": name, "version": "0.1.0-dev",
                "manifest_path": path.join("Cargo.toml"), "metadata": {},
                "source": "registry+test"})
        };
        let edge = |id: &str| json!({"name": "alias", "pkg":id, "dep_kinds":[{"kind":null}]});
        let mut data = json!({
            "packages":[package("host","app"),package("ui","rust-native-kit"),
                package("adapter","rnkit-android"),package("bindings","rnkit-android-sdk"),
                package("legacy","rnkit-android-sdk")],
            "resolve":{"root":"host","nodes":[
                {"id":"host","deps":[edge("ui"),edge("legacy")]},
                {"id":"ui","deps":[edge("adapter")]},
                {"id":"adapter","deps":[edge("bindings"),
                    {"name":"mock","pkg":"legacy","dep_kinds":[{"kind":"dev"}]}]}]}
        });
        let parse = |v: &serde_json::Value| {
            Graph::parse(
                &serde_json::to_vec(v).unwrap(),
                &tmp.path().join("host/Cargo.toml"),
            )
            .unwrap()
        };
        let gen_dir = tmp.path().join("generated");
        for (dir, list) in [("adapter", ANDROID), ("bindings", ANDROID_SDK)] {
            for file in list {
                let dst = tmp.path().join(dir).join(file);
                fs::create_dir_all(dst.parent().unwrap()).unwrap();
                fs::write(dst, dir).unwrap();
            }
        }
        let g = parse(&data);
        let kit = g.stage_sdk(Target::Android, &gen_dir).unwrap();
        let java = kit
            .join("platforms/android/rnkit-android-sdk")
            .join(ANDROID_SDK[0]);
        assert_eq!(fs::read_to_string(&java).unwrap(), "bindings");
        fs::write(java.parent().unwrap().join("Extra.java"), "unknown").unwrap();
        assert!(g.stage_sdk(Target::Android, &gen_dir).is_err());
        data["resolve"]["nodes"][2]["deps"][1] = edge("legacy");
        assert!(
            parse(&data)
                .package_directory(&["rust-native-kit", "rnkit-android", "rnkit-android-sdk"])
                .is_err()
        );
    }
}
