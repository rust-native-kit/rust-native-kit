//! Capture only the public reference types used at the boundary of the pinned
//! libraries. No method of a transitive dependency is advertised as bound.
//! The snapshot makes ordinary generation independent of a Gradle installation.
use super::{Api, CORE, MATERIAL, exposed, library_types, read_aar};
use crate::{
    Error, Result,
    android::{Kind, MemberKind, Type, descriptor},
    classfile, err,
    zip::Archive,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

const HEADER: &str = "artifact\tkind\tclass\tparent\tinterfaces";
const OBJECT: &str = "java/lang/Object";

fn dependency(name: &str) -> bool {
    (name.starts_with("androidx/") && !name.starts_with(CORE.package))
        || name == "com/google/common/util/concurrent/ListenableFuture"
        || name == "kotlinx/coroutines/flow/Flow"
}

#[derive(Default)]
struct Index {
    owners: BTreeMap<String, String>,
    types: BTreeMap<String, Type>,
    // Follow a package-private base to its first accessible ancestor. It
    // must never become a public handle or a valid argument type itself.
    bases: BTreeMap<String, String>,
}
impl Index {
    fn add(&mut self, artifact: &str, file: &Path) -> Result<()> {
        let data = fs::read(file)?;
        let jar = if file.extension().is_some_and(|ext| ext == "aar") {
            let aar = Archive::open(&data)?;
            let Some(classes) = aar.entries().iter().find(|item| item.name == "classes.jar") else {
                return Ok(());
            };
            aar.read(classes)?
        } else {
            data
        };
        let archive = Archive::open(&jar)?;
        for entry in archive.entries() {
            let Some(name) = entry.name.strip_suffix(".class") else {
                continue;
            };
            if !dependency(name)
                && !name.starts_with(CORE.package)
                && !name.starts_with(MATERIAL.package)
            {
                continue;
            }
            let bytes = archive.read(entry)?;
            if let Some(parent) = classfile::superclass(&bytes)? {
                self.bases.insert(name.into(), parent);
            }
            if dependency(name)
                && let Some(ty) = classfile::parse(&bytes, true)?
            {
                if ty.name != name
                    || self
                        .owners
                        .insert(name.into(), artifact.to_owned())
                        .is_some()
                {
                    return err(format!("duplicate or misplaced dependency {name}"));
                }
                self.types.insert(name.into(), ty);
            }
        }
        Ok(())
    }
    fn parent(&self, ty: &Type, direct: &BTreeMap<String, Type>) -> Result<String> {
        let mut name = ty.superclass.as_deref().unwrap_or(OBJECT);
        let mut visited = BTreeSet::new();
        while (dependency(name)
            || name.starts_with(CORE.package)
            || name.starts_with(MATERIAL.package))
            && !direct.contains_key(name)
            && !exposed(&self.types, name)
        {
            if !visited.insert(name) {
                return err(format!("circular superclass {name}"));
            }
            name = self
                .bases
                .get(name)
                .ok_or_else(|| Error(format!("missing superclass {name} of {}", ty.name)))?;
        }
        Ok(name.into())
    }
}

/// The list comes from the *resolved* runtime classpath of the test host.
pub fn capture(list: &Path) -> Result<String> {
    let mut index = Index::default();
    let mut direct = BTreeMap::new();
    for row in fs::read_to_string(list)?.lines().collect::<BTreeSet<_>>() {
        let (id, path) = row
            .split_once('\t')
            .ok_or_else(|| Error("expected artifact and path".into()))?;
        let file = Path::new(path);
        if !matches!(
            file.extension().and_then(|s| s.to_str()),
            Some("aar" | "jar")
        ) {
            continue;
        }
        if file.extension().is_some_and(|s| s == "aar") {
            for artifact in [&CORE, &MATERIAL] {
                if id.replace(':', "_") == format!("{}_{}", artifact.identity, artifact.version) {
                    direct.extend(library_types(read_aar(file, artifact)?, artifact)?.types);
                }
            }
        }
        index.add(id, file)?;
    }
    if ![CORE.package, MATERIAL.package]
        .iter()
        .all(|p| direct.keys().any(|name| name.starts_with(*p)))
    {
        return err("missing the pinned Core or Material AAR on the runtime classpath");
    }
    let mut output = format!("{HEADER}\n");
    let mut pending = BTreeSet::new();
    for ty in direct.values() {
        let parent = index.parent(ty, &direct)?;
        if ty.superclass.as_deref() != Some(&parent) {
            let _ = writeln!(output, "-\tvia\t{}\t{parent}\t", ty.name);
        }
        pending.insert(parent);
        pending.extend(ty.interfaces.iter().cloned());
        for member in &ty.members {
            let types = if member.kind == MemberKind::Field {
                vec![descriptor::field(&member.descriptor)?]
            } else {
                let (mut args, result) = descriptor::method(&member.descriptor)?;
                args.push(result);
                args
            };
            pending.extend(types.iter().filter_map(|ty| ty.class().map(str::to_owned)));
        }
    }
    let mut seen = BTreeSet::new();
    while let Some(name) = pending.pop_first() {
        if !dependency(&name) || !seen.insert(name.clone()) {
            continue;
        }
        let Some(ty) = index.types.get(&name) else {
            if index.bases.contains_key(&name) {
                continue;
            }
            return err(format!("missing dependency {name}"));
        };
        if !exposed(&index.types, &name) {
            continue;
        }
        let parent = index.parent(ty, &direct)?;
        let interfaces: Vec<_> = ty
            .interfaces
            .iter()
            .filter(|face| !dependency(face) || exposed(&index.types, face))
            .cloned()
            .collect();
        let _ = writeln!(
            output,
            "{}\t{:?}\t{name}\t{parent}\t{}",
            index.owners[&name],
            ty.kind,
            interfaces.join(",")
        );
        pending.insert(parent);
        pending.extend(interfaces);
    }
    Ok(output)
}

#[derive(Default)]
pub(super) struct References {
    pub opaque: BTreeSet<String>,
    pub skipped_base: BTreeSet<String>,
}
pub(super) fn insert(api: &mut Api, text: &str) -> Result<References> {
    let mut refs = References::default();
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return err("reference snapshot header");
    }
    for line in lines {
        let fields = line.split('\t').collect::<Vec<_>>();
        let [owner, kind, name, parent, faces] = fields.as_slice() else {
            return err("bad reference snapshot row");
        };
        if *kind == "via" {
            if *owner != "-"
                || !(name.starts_with(CORE.package) || name.starts_with(MATERIAL.package))
                || !refs.skipped_base.insert(name.to_string())
            {
                return err("invalid inherited base");
            }
            let ty = api
                .types
                .get_mut(*name)
                .ok_or_else(|| Error(format!("missing owner {name}")))?;
            ty.superclass = Some(parent.to_string());
            continue;
        }
        if !dependency(name) || api.types.contains_key(*name) || owner.split(':').count() != 3 {
            return err(format!("invalid reference {name}"));
        }
        let kind = match *kind {
            "Class" => Kind::Class,
            "Interface" => Kind::Interface,
            "Enum" => Kind::Enum,
            "Annotation" => Kind::Annotation,
            _ => return err("unknown reference kind"),
        };
        let ty = Type {
            name: name.to_string(),
            kind,
            is_abstract: kind == Kind::Interface,
            is_final: true,
            superclass: Some(parent.to_string()),
            interfaces: faces
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            deprecated: false,
            since: None,
            deprecated_in: None,
            removed: None,
            members: vec![],
            bridges: vec![],
        };
        refs.opaque.insert(ty.name.clone());
        api.types.insert(ty.name.clone(), ty);
    }
    for name in refs.opaque.iter().chain(&refs.skipped_base) {
        let mut seen = BTreeSet::new();
        let mut next = Some(name);
        while let Some(class) = next {
            if !seen.insert(class) {
                return err(format!("cyclic base of {name}"));
            }
            let base = api
                .types
                .get(class)
                .ok_or_else(|| Error(format!("unknown superclass {class}")))?;
            next = base.superclass.as_ref();
        }
    }
    Ok(refs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependencies_cannot_replace_a_platform_class_or_direct_library() {
        for name in [
            "android/widget/TextView",
            "java/lang/Object",
            "androidx/core/graphics/ColorUtils",
            "com/google/android/material/button/MaterialButton",
        ] {
            let mut api = Api::default();
            assert!(
                insert(
                    &mut api,
                    &format!("{HEADER}\na:b:1\tClass\t{name}\t{OBJECT}\t\n")
                )
                .is_err()
            );
            assert!(api.types.is_empty());
        }
    }

    #[test]
    fn broken_parent_links_fail_at_generation() {
        let owner = "androidx/test/Owner";
        for parent in [owner, "unknown/Missing"] {
            let mut api = Api::default();
            assert!(
                insert(
                    &mut api,
                    &format!("{HEADER}\na:b:1\tClass\t{owner}\t{parent}\t\n")
                )
                .is_err()
            );
        }
    }

    #[test]
    fn capture_requires_pinned_artifacts() {
        let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(capture(&missing).is_err());
    }
}
