//! Linked sources are resolved inside the project. The revision archive is
//! durable authoring data, separate from the disposable asset cache.
use super::{Editor, Project, project::under};
use anyhow::{Context, Result, ensure};
use rnkit_asset_compiler::Kind;
use rnkit_game::{
    level::MAX_SCENE_BYTES,
    save::{checked_replace_if, read_bounded},
    scene::*,
};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

fn digest(bytes: &[u8]) -> AssetId {
    AssetId::new(blake3::hash(bytes).to_hex().to_string()).expect("hex digest is a valid revision")
}
fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    let validate = |v: &[u8]| {
        SceneDocument::parse(v)
            .and_then(Prefab::from_scene)
            .map(drop)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    };
    match checked_replace_if(path, bytes, MAX_SCENE_BYTES, None, validate) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            ensure!(
                read_bounded(path, MAX_SCENE_BYTES)? == bytes,
                "Existing prefab differs. Open {} to edit its source",
                path.display()
            );
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}
impl Project {
    pub(crate) fn validate_document(&self, doc: &SceneDocument) -> Result<()> {
        self.catalog.validate(doc)?;
        if self.file.extension().is_some_and(|x| x == "prefab") {
            ensure!(
                doc.nodes()
                    .all(|(_, n)| !n.components.contains_key(PrefabLink::KEY)),
                "Unlink nested instances before saving a prefab"
            );
            Prefab::from_scene(doc.clone())?;
        }
        Ok(())
    }

    pub(crate) fn export_new(&self, path: &Path, prefab: &Prefab) -> Result<()> {
        self.verify_catalog()?;
        self.catalog.validate(prefab.scene())?;
        create(path, &prefab.scene().bytes()?)
    }

    /// Prefer the manifest's permanent identity. Unregistered files in the
    /// prefab library get a local name-based identity, removed on rename.
    fn sources(&self) -> Result<BTreeMap<AssetId, PathBuf>> {
        let mut by_id = BTreeMap::new();
        let mut by_path = BTreeMap::new();
        if let Some(manifest) = self.manifest()? {
            for spec in manifest
                .assets
                .into_iter()
                .filter(|a| a.kind == Kind::Prefab)
            {
                let path = under(&self.root, &spec.source)?;
                ensure!(
                    by_id.insert(spec.id.clone(), path.clone()).is_none(),
                    "Duplicate prefab id {}",
                    spec.id
                );
                ensure!(
                    by_path.insert(path.clone(), spec.id).is_none(),
                    "Multiple ids for {}",
                    path.display()
                );
            }
        }
        for path in self.prefabs()? {
            if by_path.contains_key(&path) {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .context("Use a UTF-8 prefab filename")?;
            let id = AssetId::new(format!("local.{}", digest(name.as_bytes())))?;
            ensure!(
                by_id.insert(id.clone(), path).is_none(),
                "Duplicate prefab id {id}"
            );
        }
        Ok(by_id)
    }
    pub fn prefab_sources(&self) -> Result<Vec<PathBuf>> {
        let mut paths: Vec<_> = self
            .sources()?
            .into_values()
            .filter(|p| p.is_file())
            .collect();
        paths.sort();
        Ok(paths)
    }

    fn revision_path(&self, revision: &AssetId) -> Result<PathBuf> {
        ensure!(
            revision.as_str().len() == 64
                && revision.as_str().bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid prefab revision"
        );
        under(
            &self.root,
            &Path::new("prefabs/.revisions").join(format!("{revision}.prefab")),
        )
    }
    fn archive(&self, prefab: &Prefab) -> Result<AssetId> {
        let data = prefab.scene().bytes()?;
        let rev = digest(&data);
        let path = self.revision_path(&rev)?;
        if path.try_exists()? {
            ensure!(
                read_bounded(&path, MAX_SCENE_BYTES)? == data,
                "Damaged prefab revision {}",
                path.display()
            );
        } else {
            create(&path, &data)?;
        }
        Ok(rev)
    }
    fn original(&self, id: &AssetId) -> Result<Prefab> {
        let path = self.revision_path(id)?;
        let data = read_bounded(&path, MAX_SCENE_BYTES)
            .with_context(|| format!("Missing prefab revision {}", path.display()))?;
        ensure!(
            digest(&data) == *id,
            "Changed prefab revision {}",
            path.display()
        );
        Ok(Prefab::from_scene(SceneDocument::parse(&data)?)?)
    }
}
impl Editor {
    pub fn link_prefab(&mut self, path: &Path, parent: Option<NodeId>) -> Result<NodeId> {
        self.require_edit()?;
        ensure!(
            !self.project.file.extension().is_some_and(|s| s == "prefab"),
            "Use Insert to flatten a prefab inside another prefab"
        );
        let path = std::path::absolute(path)?;
        let (source, path) = self
            .project
            .sources()?
            .into_iter()
            .find(|(_, p)| *p == path)
            .context("Select a prefab registered with this project")?;
        let prefab = Prefab::load(&path)?;
        let version = PrefabRevision {
            source,
            revision: self.project.archive(&prefab)?,
            prefab: &prefab,
        };
        self.edit("Link prefab", |e| {
            let instance = e.instantiate_linked(&version, parent)?;
            e.node(instance.root)?.local.translation.x += 1.25;
            Ok(instance.root)
        })
    }
    pub fn linked_source(&self) -> Result<Option<PrefabLink>> {
        let Some(id) = self.selected() else {
            return Ok(None);
        };
        Ok(self.history.scene().node(id)?.prefab_link()?)
    }
    /// No conflict policy is chosen on the user's behalf. Studio's Sync
    /// action passes Reject. A caller can explicitly resolve conflicts.
    pub fn sync_prefab(&mut self, policy: ConflictPolicy) -> Result<PrefabChanges> {
        self.require_edit()?;
        let root = self.id()?;
        let link = self
            .linked_source()?
            .context("Select a linked prefab root")?;
        let source = link.source();
        let sources = self.project.sources()?;
        let path = sources.get(source).with_context(|| {
            format!("Prefab {source} is missing. Restore its original name or unlink the instance")
        })?;
        let old = self.project.original(link.revision())?;
        let next = Prefab::load(path)?;
        let base = PrefabRevision {
            source: source.clone(),
            revision: link.revision().clone(),
            prefab: &old,
        };
        let incoming = PrefabRevision {
            source: source.clone(),
            revision: self.project.archive(&next)?,
            prefab: &next,
        };
        self.edit("Sync prefab", |e| {
            e.sync_prefab(root, &base, &incoming, policy)
        })
    }
    pub fn unlink_prefab(&mut self) -> Result<()> {
        let root = self.id()?;
        self.edit("Unlink prefab", |e| e.unlink_prefab(root).map(drop))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ViewMode;
    use rnkit_game::TickRate;
    fn edit(path: &Path) -> Result<Editor> {
        Editor::open(Project::open(path)?, ViewMode::Spatial, TickRate::HZ_60)
    }
    #[test]
    fn sync_is_a_single_undoable_edit_after_closing_and_reopening() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut e = edit(temp.path())?;
        let source = e.add(Some(Shape::Box), false)?;
        let path = e.export_prefab()?;
        let linked = e.link_prefab(&path, None)?;
        assert_eq!(e.player().omitted_components().len(), 0);
        let original = e.linked_source()?.unwrap();
        assert!(e.project.revision_path(original.revision())?.exists());
        let mut props = e.inspect()?.unwrap();
        props.position.x = 7.;
        e.apply(props)?;
        e.save()?;
        drop(e);

        let mut src = edit(&path)?;
        assert_eq!(src.selected(), Some(source));
        let mut props = src.inspect()?.unwrap();
        props.name = "Revised source".into();
        props.position.y = 3.;
        src.apply(props)?;
        src.add(None, true)?;
        src.save()?;
        drop(src);
        let mut reopened = edit(temp.path())?;
        reopened.select(Some(linked))?;
        let old_revision = reopened.history().revision();
        let delta = reopened.sync_prefab(ConflictPolicy::Reject)?;
        assert_eq!((delta.updated, delta.added), (1, 1));
        let props = reopened.inspect()?.unwrap();
        assert_eq!(props.name, "Revised source");
        assert_eq!((props.position.x, props.position.y), (7., 3.));
        assert_ne!(reopened.linked_source()?.unwrap(), original);
        reopened.undo()?;
        assert_eq!(reopened.history().revision(), old_revision);
        assert_eq!(reopened.linked_source()?.unwrap(), original);
        reopened.redo()?;
        reopened.unlink_prefab()?;
        assert!(reopened.linked_source()?.is_none());
        assert_eq!(reopened.inspect()?.unwrap().position.x, 7.);
        Ok(())
    }

    #[test]
    fn source_and_revision_damage_leave_user_edits_intact() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut e = edit(temp.path())?;
        e.add(Some(Shape::Sphere), false)?;
        let path = e.export_prefab()?;
        let before = std::fs::read(&path)?;
        e.toggle_visibility()?;
        assert!(e.export_prefab().is_err());
        assert_eq!(std::fs::read(&path)?, before);
        e.link_prefab(&path, None)?;
        let link = e.linked_source()?.unwrap();
        let id = e.history().revision();
        let doc = e.history().scene().clone();
        let alt = path.with_extension("moved");
        std::fs::rename(&path, &alt)?;
        assert!(e.sync_prefab(ConflictPolicy::Reject).is_err());
        std::fs::rename(alt, &path)?;
        std::fs::write(e.project.revision_path(link.revision())?, b"damaged")?;
        assert!(e.sync_prefab(ConflictPolicy::Reject).is_err());
        assert_eq!(e.history().revision(), id);
        assert_eq!(e.history().scene(), &doc);
        e.unlink_prefab()?;
        Ok(())
    }
}
