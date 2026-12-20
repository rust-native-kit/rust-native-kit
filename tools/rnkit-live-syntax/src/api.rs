//! The watcher and both expansions of #[api] must agree on what a screen can
//! change independently. Include potential helpers from other source files.
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};
use syn::Item;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApiSource {
    pub has_api: bool,
    /// An out-of-line module declared only under `#[cfg(test)]`.
    pub test_only: bool,
    mark: Option<u64>,
}

fn test_cfg(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg") && attr.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
    })
}

// Keep the same tree for property updates and for the two builds of an API.
// Retain external declarations so moving a module into or out of cfg(test)
// invalidates an existing build.
pub(super) fn strip_tests(items: &mut Vec<Item>) {
    items.retain_mut(|item| match item {
        Item::Fn(f) => !test_cfg(&f.attrs) && !f.attrs.iter().any(|a| a.path().is_ident("test")),
        Item::Mod(m) if m.content.is_some() => {
            if test_cfg(&m.attrs) {
                return false;
            }
            if let Some((_, nested)) = &mut m.content {
                strip_tests(nested);
            }
            true
        }
        _ => true,
    });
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
        let mut tree = syn::parse_file(source).ok()?;
        strip_tests(&mut tree.items);
        Some(Self::from_tree(tree))
    }

    pub(super) fn from_tree(mut tree: syn::File) -> Self {
        let mut has_api = false;
        filter(&mut tree.items, &mut has_api);
        let tokens = tree.into_token_stream().to_string();
        Self {
            has_api,
            test_only: false,
            mark: (!tokens.is_empty()).then(|| mix(SEED, tokens.as_bytes())),
        }
    }
}

/// The non-screen part of a file that declares an API function.
pub fn api_part(source: &str) -> Option<u64> {
    let part = ApiSource::parse(source)?;
    part.mark.filter(|_| part.has_api)
}

#[derive(Default)]
struct Sources {
    files: BTreeMap<PathBuf, ApiSource>,
    modules: BTreeMap<PathBuf, bool>,
    indirect: BTreeSet<PathBuf>,
}

// A #[path] alias or an include can make a test module a production input
// under a second name. In that case keep the conservative package check.
fn indirect_source(tokens: TokenStream, attribute: bool) -> bool {
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Group(group)
                if indirect_source(
                    group.stream(),
                    attribute || group.delimiter() == proc_macro2::Delimiter::Bracket,
                ) =>
            {
                return true;
            }
            TokenTree::Ident(id) => {
                let Some(TokenTree::Punct(next)) = tokens.peek() else {
                    continue;
                };
                if (attribute && id == "path" && next.as_char() == '=')
                    || (next.as_char() == '!'
                        && (id == "include" || id == "include_str" || id == "include_bytes"))
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

impl Sources {
    fn record(&mut self, file: &Path, mut tree: syn::File) {
        // Resolve the ordinary Rust module layout only. A file named tests.rs
        // is a production input unless its parent actually gates it on test.
        let mut dir = file.parent().unwrap().to_owned();
        if !file.ends_with("mod.rs")
            && file != Path::new("src/lib.rs")
            && file != Path::new("src/main.rs")
        {
            dir.push(file.file_stem().unwrap());
        }
        strip_tests(&mut tree.items);
        if indirect_source(tree.to_token_stream(), false) {
            self.indirect.insert(file.to_owned());
        }
        for item in &tree.items {
            let Item::Mod(m) = item else { continue };
            if m.content.is_some() {
                continue;
            }
            let base = dir.join(m.ident.to_string().trim_start_matches("r#"));
            for path in [base.with_extension("rs"), base.join("mod.rs")] {
                *self.modules.entry(path).or_insert(true) &=
                    test_cfg(&m.attrs) && !named(&m.attrs, "cfg_attr");
            }
        }
        self.files
            .insert(file.to_owned(), ApiSource::from_tree(tree));
    }

    fn scan(&mut self, root: &Path, dir: &Path) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                self.scan(root, &path)?;
            } else if kind.is_file() && path.extension().is_some_and(|e| e == "rs") {
                let source = fs::read_to_string(&path)?;
                let file = path.strip_prefix(root).unwrap();
                if let Ok(tree) = syn::parse_file(&source) {
                    self.record(file, tree);
                } else {
                    // Generated snippets need not be standalone Rust files.
                    self.files.insert(
                        file.to_owned(),
                        ApiSource {
                            mark: Some(mix(SEED, source.as_bytes())),
                            ..ApiSource::default()
                        },
                    );
                }
            }
        }
        Ok(())
    }
}

pub fn api_sources(root: &Path) -> io::Result<BTreeMap<PathBuf, ApiSource>> {
    let mut sources = Sources::default();
    sources.scan(root, &root.join("src"))?;
    if sources
        .indirect
        .iter()
        .any(|p| sources.modules.get(p) != Some(&true))
    {
        return Ok(sources.files);
    }
    for (path, test_only) in sources.modules {
        if test_only && let Some(part) = sources.files.get_mut(&path) {
            *part = ApiSource {
                test_only: true,
                ..ApiSource::default()
            };
        }
    }
    Ok(sources.files)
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
