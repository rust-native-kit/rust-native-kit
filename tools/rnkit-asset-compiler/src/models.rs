//! Scene-level checks also run on cache hits. A different clip can be
//! selected without changing a byte of the GLB itself.
use super::*;
use rnkit_game_assets::{MAX_GLB_BYTES, ModelInfo, ModelUsage};
use rnkit_game_scene::{AnimatorGraph, Model3D, ModelSelection};

#[derive(Default)]
pub(super) struct Uses {
    pub nodes: usize,
    selections: BTreeMap<AssetId, BTreeMap<ModelSelection, String>>,
}

impl Uses {
    pub fn read(scene: &SceneDocument) -> io::Result<Self> {
        let mut refs = Self::default();
        for (id, node) in scene.nodes() {
            let Some(model) = node
                .read::<Model3D>(Model3D::KEY)
                .map_err(|e| invalid(e.to_string()))?
            else {
                continue;
            };
            let animator = node
                .read::<AnimatorGraph>(AnimatorGraph::KEY)
                .map_err(|e| invalid(e.to_string()))?;
            refs.nodes += 1;
            let selections = model.selections(animator.as_ref());
            let uses = refs.selections.entry(model.asset.id).or_default();
            for select in selections {
                uses.entry(select)
                    .or_insert_with(|| format!("{} #{}", node.name, id.0));
            }
        }
        Ok(refs)
    }
    pub fn check_kinds(&self, tasks: &BTreeMap<AssetId, Task>) -> io::Result<()> {
        for (id, uses) in &self.selections {
            if !tasks.get(id).is_some_and(|t| t.spec.kind == Kind::Glb) {
                let name = uses.values().next().map_or("node", String::as_str);
                return Err(invalid(format!(
                    "{name} needs GLB model {id}. Add a model in Project and choose Assign."
                )));
            }
        }
        Ok(())
    }
    fn check(&self, id: &AssetId, info: &ModelInfo) -> io::Result<()> {
        for (selection, name) in &self.selections[id] {
            selection
                .check(id, info)
                .map_err(|e| invalid(format!("{name}: {e}")))?;
        }
        Ok(())
    }
    pub fn check_build(&self, assets: &BTreeMap<&AssetId, (usize, &ModelInfo)>) -> io::Result<()> {
        let mut usage = ModelUsage::default();
        for id in self.selections.keys() {
            let &(bytes, info) = assets
                .get(id)
                .ok_or_else(|| invalid(format!("Missing model {id}")))?;
            usage.add(id, bytes, info).map_err(invalid)?;
            self.check(id, info)?;
        }
        Ok(())
    }
}

/// Fast launch planning checks IDs, paths and source file sizes. Studio
/// validation additionally checks geometry and each selected scene/clip.
pub fn check_scene_models(
    root: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    scene: &SceneDocument,
    decode: bool,
) -> io::Result<ModelUsage> {
    let refs = Uses::read(scene)?;
    let files = rnkit_game_assets::model_paths(root, manifest, refs.selections.keys().cloned())?;
    let mut usage = ModelUsage::default();
    for (id, path) in files {
        let mut check = || -> io::Result<()> {
            let bytes = usize::try_from(fs::metadata(&path)?.len())
                .map_err(|_| invalid("file too large"))?;
            usage.check_source(&id, bytes).map_err(invalid)?;
            if decode {
                let data = read_bounded(&path, MAX_GLB_BYTES)?;
                let info = rnkit_game_assets::inspect_glb(&data)?;
                refs.check(&id, &info)?;
                usage.add(&id, data.len(), &info).map_err(invalid)?;
            } else {
                usage.files += 1;
                usage.source_bytes += bytes;
            }
            Ok(())
        };
        check().map_err(|e| invalid(format!("{} at {} ({e})", id, path.display())))?;
    }
    Ok(usage)
}
