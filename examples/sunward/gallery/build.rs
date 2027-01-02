//! Freeze authored maps into a distributable build. Iteration uses external
//! files, so saving in Studio does not trigger a full link on every edit.
use rnkit_game_scene::Level;
use std::{env, fs, path::PathBuf};
#[path = "src/strip.rs"]
mod strip;
fn main() {
    println!("cargo:rerun-if-changed=src/strip.rs");
    println!("cargo:rerun-if-changed=art/player.png");
    let image = strip::read(std::path::Path::new("art/player.png"))
        .unwrap_or_else(|e| panic!("art/player.png — {e}"));
    assert_eq!(image.rgba.len(), (image.width * image.height * 4) as usize);
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RNKIT_BAKE_LEVELS");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = env::var_os("RNKIT_BAKE_LEVELS").map(PathBuf::from);
    if let Some(dir) = &source {
        assert!(dir.is_dir(), "Map folder does not exist: {}", dir.display());
        println!("cargo:rerun-if-changed={}", dir.display());
    }
    for name in ["grove.json", "harbor.json"] {
        let dest = out.join(name);
        if let Some(path) = source
            .as_ref()
            .map(|base| base.join(name))
            .filter(|p| p.exists())
        {
            let map = Level::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                map.size(),
                (15, 9),
                "{} needs a 15 x 9 grid",
                path.display()
            );
            map.save(&dest).expect("write validated map");
        } else {
            fs::write(dest, []).expect("write bundled map placeholder");
        }
    }
}
