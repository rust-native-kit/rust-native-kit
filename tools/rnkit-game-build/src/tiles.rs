//! Export a read-only visual layer from saved Studio documents. Never modify sources.
use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use rnkit_game_scene::{NodeId, SceneDocument, TileArchive, TileArchiveBuilder, TileMap2D};
use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(
    name = "tiles",
    about = "List or export Studio tile layers to .rntiles"
)]
pub(crate) struct Tiles {
    source: PathBuf,
    #[arg(short, long)]
    out: Option<PathBuf>,
    #[arg(long, conflicts_with = "node", requires = "out")]
    layer: Option<String>,
    #[arg(long, requires = "out")]
    node: Option<u64>,
    #[arg(long, requires = "out")]
    page: Vec<PathBuf>,
    #[arg(long, requires = "out")]
    replace: bool,
}

fn quantity(n: usize, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}
struct Layer {
    id: NodeId,
    name: String,
    map: TileMap2D,
}
impl Layer {
    fn describe(&self) -> String {
        let grid = self.map.sheet().map_or_else(
            || "palette".to_owned(),
            |s| format!("{} ({}×{})", s.image.id, s.columns, s.rows),
        );
        format!(
            "#{}  {}    {}, {}, {grid}",
            self.id,
            self.name,
            quantity(self.map.len(), "tile"),
            quantity(self.map.chunk_count(), "chunk")
        )
    }
}
fn scene(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join("scenes/main.scene")
    } else {
        path.to_owned()
    }
}
fn layers(src: &Path) -> Result<Vec<Layer>> {
    let doc = SceneDocument::load(src).with_context(|| {
        format!(
            "Read {}. Save the scene in Studio before exporting.",
            src.display()
        )
    })?;
    let mut list = Vec::new();
    for (id, node) in doc.nodes() {
        if let Some(map) = doc.tilemap(id)?.cloned() {
            list.push(Layer {
                id,
                name: node.name.clone(),
                map,
            });
        }
    }
    ensure!(
        !list.is_empty(),
        "No tile layers in {}. In Studio choose Create → 2D tilemap, paint and save.",
        src.display()
    );
    Ok(list)
}
impl Tiles {
    fn selected(&self, path: &Path) -> Result<Layer> {
        let list = layers(path)?;
        let mut candidates = list.iter().enumerate().filter(|(_, l)| {
            self.layer.as_ref().is_none_or(|name| name == &l.name)
                && self.node.is_none_or(|id| id == l.id.0)
        });
        if let Some((index, _)) = candidates.next()
            && candidates.next().is_none()
        {
            return Ok(list.into_iter().nth(index).unwrap());
        }
        let choices = list
            .iter()
            .map(Layer::describe)
            .collect::<Vec<_>>()
            .join("\n");
        bail!(
            "Choose one tile layer in {} with --layer NAME or --node ID.\n{choices}",
            path.display()
        )
    }

    pub(crate) fn run(&self) -> Result<()> {
        let src = scene(&self.source);
        let Some(out) = self.out.as_deref() else {
            for l in layers(&src)? {
                println!("{}", l.describe());
            }
            println!(
                "Export with --out world.rntiles. For multiple layers, select with --node ID."
            );
            return Ok(());
        };
        ensure!(
            out.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rntiles")),
            "Choose a new .rntiles output file."
        );
        if let Ok(meta) = fs::symlink_metadata(out) {
            ensure!(
                meta.file_type().is_file(),
                "Choose a regular .rntiles output file."
            );
            ensure!(
                self.replace,
                "{} exists. Choose another path or use --replace.",
                out.display()
            );
        }
        let existing = out.canonicalize().ok();
        let separate = |path: &Path| -> Result<()> {
            if let Some(out) = &existing {
                ensure!(
                    &path.canonicalize()? != out,
                    "Keep the output separate from {}",
                    path.display()
                );
            }
            Ok(())
        };
        separate(&src)?;
        let root = self.selected(&src)?;
        let mut builder = TileArchiveBuilder::new(&root.map);
        builder.add(&root.map)?;
        for page in &self.page {
            let path = scene(page);
            separate(&path)?;
            let layer = self.selected(&path)?;
            builder
                .add(&layer.map)
                .with_context(|| format!("Add page {}", path.display()))?;
        }

        let directory = out
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(directory)?;
        let mut temp = tempfile::NamedTempFile::new_in(directory)?;
        builder.write(BufWriter::new(temp.as_file_mut()))?;
        temp.as_file().sync_all()?;
        let (count, chunks) = {
            let mut archive = TileArchive::read(temp.as_file_mut())?;
            archive.verify_all()?;
            (archive.tile_count(), archive.chunk_count())
        };
        let size = temp.as_file().metadata()?.len();
        if self.replace {
            temp.persist(out)
        } else {
            temp.persist_noclobber(out)
        }
        .with_context(|| format!("Save {}", out.display()))?;
        println!(
            "{}   {} in {}, {} bytes checked",
            out.display(),
            quantity(count, "tile"),
            quantity(chunks, "chunk"),
            size
        );
        println!(
            "Exported local cell coordinates. The original scenes and collision settings are unchanged."
        );
        if let Some(sheet) = root.map.sheet() {
            println!(
                "Include {} in the project assets for this sheet.",
                sheet.image.id
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_selection_atomic_pages_and_read_only_sources() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let input = root.join("scenes/main.scene");
        fs::create_dir_all(input.parent().unwrap())?;
        let page = root.join("other.scene");
        let out = root.join("terrain/trees.rntiles");
        let make = |x: i32| -> Result<_> {
            let mut doc = SceneDocument::new("Forest")?;
            let id = doc.edit(|e| {
                e.add_tilemap("Sky", TileMap2D::default())?;
                let id = e.add_tilemap("Trees", TileMap2D::default())?;
                e.edit_tiles(id, |m| m.line([x, 0], [x + 15, 0], 3))?;
                Ok(id)
            })?;
            Ok((doc.bytes()?, id))
        };
        let (source, id) = make(0)?;
        fs::write(&input, &source)?;
        fs::write(&page, make(-16)?.0)?;
        let mut cmd = Tiles {
            source: root.into(),
            out: None,
            layer: None,
            node: None,
            page: vec![],
            replace: false,
        };
        cmd.run()?;
        cmd.out = Some(out.clone());
        let error = cmd.run().unwrap_err().to_string();
        assert!(
            error.contains("Trees") && error.contains("Sky") && error.contains("--node"),
            "{error}"
        );
        assert!(!out.exists());
        cmd.node = Some(id.0);
        cmd.run()?;
        let first = fs::read(&out)?;
        assert!(cmd.run().is_err());
        assert_eq!(fs::read(&out)?, first);
        cmd.replace = true;
        cmd.node = None;
        cmd.layer = Some("Trees".into());
        cmd.page.push(page.clone());
        cmd.run()?;
        let good = fs::read(&out)?;
        assert_ne!(first, good);
        let mut archive = TileArchive::open(&out)?;
        archive.verify_all()?;
        assert_eq!((archive.tile_count(), archive.chunk_count()), (32, 2));
        drop(archive);
        fs::write(&page, make(1)?.0)?;
        assert!(format!("{:#}", cmd.run().unwrap_err()).contains("overlap"));
        fs::write(&page, b"truncated")?;
        assert!(cmd.run().is_err());
        assert_eq!(fs::read(&out)?, good);
        cmd.out = Some(input.clone());
        assert!(cmd.run().is_err());
        assert_eq!(fs::read(&input)?, source);
        Ok(())
    }

    #[test]
    fn selectors_require_explicit_output_and_are_exclusive() {
        for bad in [
            vec!["--node", "5"],
            vec!["--replace"],
            vec!["--out", "t.rntiles", "--node", "4", "--layer", "Road"],
        ] {
            assert!(Tiles::try_parse_from(["tiles", "path"].into_iter().chain(bad)).is_err());
        }
    }
}
