//! Authored links are ordinary scene data. They carry no filenames, runtime
//! handles or copies of the source tree. Source snapshots live in the editor.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeReference {
    #[serde(rename = "$node")]
    id: NodeId,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    source: NodeId,
    target: NodeReference,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabLink {
    source: AssetId,
    revision: AssetId,
    root: NodeId,
    members: Vec<Member>,
}

impl PrefabLink {
    pub const KEY: &'static str = "rnkit.prefab_link";
    pub fn source(&self) -> &AssetId {
        &self.source
    }
    pub fn revision(&self) -> &AssetId {
        &self.revision
    }
    pub fn source_root(&self) -> NodeId {
        self.root
    }
    pub fn members(&self) -> impl ExactSizeIterator<Item = (NodeId, NodeId)> + '_ {
        self.members.iter().map(|m| (m.source, m.target.id))
    }
    fn from_mapping(version: &PrefabRevision<'_>, ids: &BTreeMap<NodeId, NodeId>) -> Self {
        Self {
            source: version.source.clone(),
            revision: version.revision.clone(),
            root: version.prefab.root,
            members: ids
                .iter()
                .map(|(&source, &id)| Member {
                    source,
                    target: NodeReference { id },
                })
                .collect(),
        }
    }
}

/// Identity is supplied by the caller's asset store. Revisions name immutable
/// snapshots of a single source. Resolve and verify them before editing.
#[derive(Debug, Clone)]
pub struct PrefabRevision<'a> {
    pub source: AssetId,
    pub revision: AssetId,
    pub prefab: &'a Prefab,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    #[default]
    Reject,
    KeepLocal,
    TakeSource,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrefabChanges {
    pub added: usize,
    pub removed: usize,
    pub updated: usize,
}
impl Node {
    pub fn prefab_link(&self) -> SceneResult<Option<PrefabLink>> {
        self.read(PrefabLink::KEY)
    }
}
impl SceneDocument {
    /// Return a flattened document for packaging. Existing instance values,
    /// local additions and all unrelated components keep their original IDs.
    pub fn into_runtime(mut self) -> Self {
        for node in self.nodes.values_mut() {
            if node.components.contains_key(PrefabLink::KEY) {
                node.components.remove(PrefabLink::KEY);
            }
        }
        self
    }
    pub(super) fn validate_links(&self) -> SceneResult<()> {
        let mut claimed = BTreeSet::new();
        for (root, node) in self.nodes() {
            let Some(link) = node.prefab_link()? else {
                continue;
            };
            let invalid = || SceneError::PrefabLink(root);
            let mut source = BTreeSet::new();
            let mut owns_root = false;
            for (src, target) in link.members() {
                if src.0 == 0
                    || !source.insert(src)
                    || !claimed.insert(target)
                    || ((src == link.root) != (target == root))
                {
                    return Err(invalid());
                }
                owns_root |= src == link.root;
                // Hierarchy validation has already excluded cycles and excessive depth.
                let mut current = target;
                while current != root {
                    current = self.node(current)?.parent.ok_or_else(invalid)?;
                }
            }
            if !owns_root {
                return Err(invalid());
            }
        }
        Ok(())
    }
}
impl Edit {
    pub fn instantiate_linked(
        &mut self,
        source: &PrefabRevision<'_>,
        parent: Option<NodeId>,
    ) -> SceneResult<Instance> {
        let instance = self.instantiate(source.prefab, parent)?;
        self.node(instance.root)?.set(
            PrefabLink::KEY,
            PrefabLink::from_mapping(source, &instance.ids),
        )?;
        Ok(instance)
    }
    pub fn unlink_prefab(&mut self, root: NodeId) -> SceneResult<PrefabLink> {
        let link = self
            .doc
            .node(root)?
            .prefab_link()?
            .ok_or(SceneError::PrefabLink(root))?;
        self.node(root)?.components.remove(PrefabLink::KEY);
        Ok(link)
    }
    /// Apply a three-way merge inside the current document edit. Keep matching
    /// IDs, allocate additions before fixing references, and never cascade a
    /// source deletion into a user's unrelated additions or incoming links.
    pub fn sync_prefab(
        &mut self,
        root: NodeId,
        base: &PrefabRevision<'_>,
        next: &PrefabRevision<'_>,
        policy: ConflictPolicy,
    ) -> SceneResult<PrefabChanges> {
        self.doc.hierarchy()?;
        let invalid = || SceneError::PrefabLink(root);
        let node = self.doc.node(root)?;
        let parent = node.parent;
        let link = node.prefab_link()?.ok_or_else(invalid)?;
        let old = &base.prefab.doc;
        let new = &next.prefab.doc;
        let previous: BTreeMap<_, _> = link.members().collect();
        if link.source != base.source
            || link.revision != base.revision
            || base.source != next.source
            || base.prefab.root != next.prefab.root
            || link.root != base.prefab.root
            || previous.get(&link.root) != Some(&root)
            || previous.len() != link.members.len()
            || !previous.keys().eq(old.nodes.keys())
            || base.revision == next.revision && old != new
        {
            return Err(invalid());
        }
        // Stage allocation too. A caller may choose to recover from a field
        // conflict inside a larger transaction without consuming any IDs.
        let mut next_id = self.doc.next_id;
        let mut ids = BTreeMap::new();
        for &src in new.nodes.keys() {
            let target = if let Some(id) = previous.get(&src) {
                *id
            } else {
                let free = NodeId(next_id);
                next_id = next_id.checked_add(1).ok_or(SceneError::InvalidIds)?;
                free
            };
            ids.insert(src, target);
        }
        let resolve = |source: &Node, mapping: &BTreeMap<NodeId, NodeId>| -> SceneResult<Node> {
            let mut n = source.clone();
            n.parent = if let Some(p) = source.parent {
                Some(*mapping.get(&p).ok_or_else(invalid)?)
            } else {
                parent
            };
            for v in n.components.values_mut() {
                remap(v, mapping);
            }
            Ok(n)
        };
        let mut changes = PrefabChanges::default();
        let mut removals = vec![];
        let mut writes = vec![];
        for (&src, &dst) in &previous {
            if ids.contains_key(&src) {
                continue;
            }
            let prior = resolve(old.node(src)?, &previous)?;
            if self.doc.node(dst)? != &prior {
                match policy {
                    ConflictPolicy::Reject => return Err(conflict(dst, "deleted by source")),
                    ConflictPolicy::KeepLocal => continue,
                    ConflictPolicy::TakeSource => {}
                }
            }
            removals.push(dst);
        }
        changes.removed = removals.len();
        let inserted = ids.keys().filter(|src| !previous.contains_key(src)).count();
        if self.doc.nodes.len() - changes.removed + inserted > MAX_NODES {
            return Err(SceneError::Limit("65,536 nodes"));
        }
        for (&src, &dst) in &ids {
            let incoming = resolve(new.node(src)?, &ids)?;
            let merged = if previous.contains_key(&src) {
                let prior = resolve(old.node(src)?, &previous)?;
                let mut local = self.doc.node(dst)?.clone();
                if dst == root {
                    local.components.remove(PrefabLink::KEY);
                }
                let merged = merge_node(dst, &prior, &local, &incoming, policy)?;
                if merged != local {
                    changes.updated += 1;
                }
                merged
            } else {
                changes.added += 1;
                incoming
            };
            writes.push((dst, merged));
        }
        for dst in removals {
            if self.selection == Some(dst) {
                self.selection = Some(root);
            }
            self.doc.nodes.remove(&dst);
        }
        self.doc.next_id = next_id;
        self.doc
            .nodes
            .extend(writes.into_iter().map(|(id, node)| (id, node.into())));
        self.node(root)?
            .set(PrefabLink::KEY, PrefabLink::from_mapping(next, &ids))?;
        // SceneDocument::modified validates the final graph, including any
        // external references that the enclosing edit needs to repair.
        Ok(changes)
    }
}

fn conflict(node: NodeId, field: &str) -> SceneError {
    SceneError::PrefabConflict {
        node,
        field: field.to_owned(),
    }
}
struct Merge {
    node: NodeId,
    policy: ConflictPolicy,
}
impl Merge {
    fn field<T: PartialEq + Clone>(
        &self,
        path: &str,
        base: &T,
        local: &T,
        new: &T,
    ) -> SceneResult<T> {
        if local == base || local == new {
            return Ok(new.clone());
        }
        if new == base {
            return Ok(local.clone());
        }
        match self.policy {
            ConflictPolicy::Reject => Err(conflict(self.node, path)),
            ConflictPolicy::KeepLocal => Ok(local.clone()),
            ConflictPolicy::TakeSource => Ok(new.clone()),
        }
    }
    fn vector(&self, name: &str, b: Vec3, l: Vec3, n: Vec3) -> SceneResult<Vec3> {
        let mut out = Vec3::ZERO;
        for (axis, label) in ["x", "y", "z"].into_iter().enumerate() {
            out[axis] = self.field(&format!("{name}.{label}"), &b[axis], &l[axis], &n[axis])?;
        }
        Ok(out)
    }
    fn property(
        &self,
        path: &str,
        b: Option<&Value>,
        l: Option<&Value>,
        n: Option<&Value>,
    ) -> SceneResult<Option<Value>> {
        // Arrays, references and changes in property type are indivisible.
        if let (Some(Value::Object(bo)), Some(Value::Object(lo)), Some(Value::Object(no))) =
            (b, l, n)
            && [bo, lo, no]
                .into_iter()
                .all(|m| !m.contains_key("$node") && !m.contains_key("$asset"))
            && l != b
            && n != b
            && l != n
        {
            let mut output = serde_json::Map::new();
            for key in bo
                .keys()
                .chain(lo.keys())
                .chain(no.keys())
                .collect::<BTreeSet<_>>()
            {
                if let Some(v) = self.property(
                    &format!("{path}.{key}"),
                    bo.get(key),
                    lo.get(key),
                    no.get(key),
                )? {
                    output.insert(key.clone(), v);
                }
            }
            Ok(Some(Value::Object(output)))
        } else {
            Ok(self.field(path, &b, &l, &n)?.cloned())
        }
    }
}
fn merge_node(
    id: NodeId,
    b: &Node,
    l: &Node,
    n: &Node,
    policy: ConflictPolicy,
) -> SceneResult<Node> {
    let m = Merge { node: id, policy };
    let mut components = BTreeMap::new();
    for k in b
        .components
        .keys()
        .chain(l.components.keys())
        .chain(n.components.keys())
        .collect::<BTreeSet<_>>()
    {
        if let Some(v) = m.property(
            k,
            b.components.get(k),
            l.components.get(k),
            n.components.get(k),
        )? {
            components.insert(k.clone(), v);
        }
    }
    Ok(Node {
        name: m.field("name", &b.name, &l.name, &n.name)?,
        visible: m.field("visible", &b.visible, &l.visible, &n.visible)?,
        parent: m.field("parent", &b.parent, &l.parent, &n.parent)?,
        local: LocalTransform {
            translation: m.vector(
                "translation",
                b.local.translation,
                l.local.translation,
                n.local.translation,
            )?,
            scale: m.vector("scale", b.local.scale, l.local.scale, n.local.scale)?,
            rotation: m.field(
                "rotation",
                &b.local.rotation,
                &l.local.rotation,
                &n.local.rotation,
            )?,
        },
        components,
    })
}
