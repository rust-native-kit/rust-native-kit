//! The watcher and both expansions of #[api] must agree on what a screen can
//! change independently. Include potential helpers from other source files.
use quote::ToTokens;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use syn::Item;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApiSource {
    pub has_api: bool,
    mark: Option<u64>,
}

fn named(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs
        .iter()
        .any(|attr| attr.path().segments.last().is_some_and(|s| s.ident == name))
}

fn filter(items: &mut Vec<Item>, has_api: &mut bool) {
    items.retain_mut(|item| match item {
        Item::Fn(f) if named(&f.attrs, "screen") || named(&f.attrs, "component") => false,
        Item::Fn(f) => {
            *has_api |= named(&f.attrs, "api") || named(&f.attrs, "native_view");
            true
        }
        Item::Mod(m) => {
            let Some((_, nested)) = &mut m.content else {
                return true;
            };
            filter(nested, has_api);
            !nested.is_empty()
        }
        _ => true,
    });
}

fn mix(mark: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(mark, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3))
}
const SEED: u64 = 0xcbf29ce484222325;

impl ApiSource {
    pub fn parse(source: &str) -> Option<Self> {
        Some(Self::from_tree(syn::parse_file(source).ok()?))
    }

    pub(super) fn from_tree(mut tree: syn::File) -> Self {
        let mut has_api = false;
        filter(&mut tree.items, &mut has_api);
        let tokens = tree.into_token_stream().to_string();
        Self {
            has_api,
            mark: (!tokens.is_empty()).then(|| mix(SEED, tokens.as_bytes())),
        }
    }
}

/// The non-screen part of a file that declares an API function.
pub fn api_part(source: &str) -> Option<u64> {
    let part = ApiSource::parse(source)?;
    part.mark.filter(|_| part.has_api)
}

pub fn api_sources(root: &Path) -> io::Result<BTreeMap<PathBuf, ApiSource>> {
    fn scan(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, ApiSource>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                scan(root, &path, files)?;
            } else if kind.is_file() && path.extension().is_some_and(|e| e == "rs") {
                let source = fs::read_to_string(&path)?;
                // Generated snippets need not be standalone Rust files.
                let part = ApiSource::parse(&source).unwrap_or_else(|| ApiSource {
                    has_api: false,
                    mark: Some(mix(SEED, source.as_bytes())),
                });
                files.insert(path.strip_prefix(root).unwrap().to_owned(), part);
            }
        }
        Ok(())
    }
    let mut files = BTreeMap::new();
    scan(root, &root.join("src"), &mut files)?;
    Ok(files)
}

/// The same package can be built on another machine or for another target.
/// Sort relative, slash-separated names before combining their marks.
pub fn package_mark(files: &BTreeMap<PathBuf, ApiSource>) -> u64 {
    let mut entries = files
        .iter()
        .filter_map(|(file, part)| Some((file.to_string_lossy().replace('\\', "/"), part.mark?)))
        .collect::<Vec<_>>();
    entries.sort_unstable();
    entries.into_iter().fold(SEED, |hash, (name, mark)| {
        let hash = mix(hash, name.as_bytes());
        mix(hash, &mark.to_le_bytes())
    })
}
