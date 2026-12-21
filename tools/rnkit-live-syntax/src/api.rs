//! The watcher and both expansions of #[api] must agree on what a screen can
//! change independently. Include potential helpers from other source files.
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};
use syn::{ImplItem, Item};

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

fn identifiers(tokens: TokenStream, out: &mut BTreeSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Group(g) => identifiers(g.stream(), out),
            TokenTree::Ident(id) => {
                out.insert(id.to_string().trim_start_matches("r#").to_string());
            }
            _ => {}
        }
    }
}

// Never strip a trait import, wildcard or re-export. Even an apparently
// unused trait can change method resolution in native code. A child module
// can also read private bindings via super, including out-of-line modules.
fn screen_import(tree: &syn::UseTree, ui: &BTreeSet<String>, native: &BTreeSet<String>) -> bool {
    let (original, local) = match tree {
        syn::UseTree::Path(p) => return screen_import(&p.tree, ui, native),
        syn::UseTree::Name(n) => (&n.ident, &n.ident),
        syn::UseTree::Rename(n) => (&n.ident, &n.rename),
        syn::UseTree::Group(g) => {
            return !g.items.is_empty() && g.items.iter().all(|i| screen_import(i, ui, native));
        }
        syn::UseTree::Glob(_) => return false,
    };
    let local = local.to_string();
    matches!(
        original.to_string().as_str(),
        "switch_view"
            | "when"
            | "fit_box"
            | "button"
            | "view"
            | "text"
            | "image"
            | "spacer"
            | "row"
            | "col"
            | "stack"
            | "scroll"
            | "press_feedback"
            | "press_motion"
    ) && local != "_"
        && ui.contains(&local)
        && !native.contains(&local)
}

fn filter(items: &mut Vec<Item>, has_api: &mut bool) {
    let mut ui = BTreeSet::new();
    let mut native = BTreeSet::new();
    let can_drop = !items.iter().any(|item| {
        matches!(item,Item::Mod(m) if !test_cfg(&m.attrs)) || matches!(item, Item::Macro(_))
    });
    if can_drop {
        for item in items.iter() {
            match item {
                Item::Fn(f) if named(&f.attrs, "screen") || named(&f.attrs, "component") => {
                    identifiers(item.to_token_stream(), &mut ui)
                }
                Item::Use(u) if matches!(u.vis, syn::Visibility::Inherited) => {}
                _ => identifiers(item.to_token_stream(), &mut native),
            }
        }
    }

    items.retain_mut(|item| match item {
        Item::Use(u) if can_drop && u.attrs.is_empty() && matches!(u.vis,syn::Visibility::Inherited)
            && matches!(&u.tree,syn::UseTree::Path(p) if p.ident=="rust_native" || p.ident=="crate")
            && screen_import(&u.tree,&ui,&native)=>false,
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
        Self::filtered(tree, has_api)
    }

    fn filtered(tree: syn::File, has_api: bool) -> Self {
        let tokens = tree.into_token_stream().to_string();
        Self {
            has_api,
            test_only: false,
            mark: (!tokens.is_empty()).then(|| mix(SEED, tokens.as_bytes())),
        }
    }
}

/// Locate the changed declaration only after the shared import key has changed.
/// Do not print function bodies, constants or configuration values.
pub fn native_change(before: &str, after: &str) -> Option<(usize, String)> {
    use syn::spanned::Spanned;
    fn declarations(s: &str) -> Option<Vec<(String, usize, String)>> {
        let mut tree = syn::parse_file(s).ok()?;
        strip_tests(&mut tree.items);
        filter(&mut tree.items, &mut false);
        Some(
            tree.items
                .iter()
                .map(|item| {
                    let description = match item {
                        Item::Fn(f) => {
                            let kind = if named(&f.attrs, "api") {
                                "#[api]"
                            } else if named(&f.attrs, "native_view") {
                                "#[native_view]"
                            } else {
                                "helper"
                            };
                            format!("{kind} fn {}", f.sig.ident)
                        }
                        Item::Use(_) => "import".into(),
                        Item::Mod(m) => format!("module {}", m.ident),
                        Item::Const(c) => format!("constant {}", c.ident),
                        Item::Struct(t) => format!("struct {}", t.ident),
                        Item::Impl(_) => "impl".into(),
                        _ => "native declaration".into(),
                    };
                    (
                        item.to_token_stream().to_string(),
                        item.span().start().line,
                        description,
                    )
                })
                .collect(),
        )
    }
    let before = declarations(before)?;
    let after = declarations(after)?;
    let index = before
        .iter()
        .zip(&after)
        .take_while(|(a, b)| a.0 == b.0)
        .count();
    if let Some((_, line, kind)) = after.get(index) {
        return Some((*line, kind.clone()));
    }
    before
        .get(index)
        .map(|(_, line, kind)| (*line, format!("removed {kind}")))
}

/// The non-screen part of a file that declares an API function.
pub fn api_part(source: &str) -> Option<u64> {
    let part = ApiSource::parse(source)?;
    part.mark.filter(|_| part.has_api)
}

// A model may be declared in one module and have several inherent impls in
// others. Only its UI-only method bodies can be left out of the host key.
// Resolve by spelling, deliberately keeping every overload on a collision.
// Trait impls, functions, signatures, fields and unknown attributes stay native.
#[derive(Default)]
struct ModelMethods {
    models: BTreeSet<String>,
    other_types: BTreeSet<String>,
    native: BTreeSet<String>,
    calls: BTreeMap<String, BTreeSet<String>>,
}

fn name(id: &syn::Ident) -> String {
    id.to_string().trim_start_matches("r#").to_owned()
}

impl ModelMethods {
    fn declarations(&mut self, items: &[Item]) {
        for item in items {
            let other = match item {
                Item::Mod(m) => {
                    if let Some((_, nested)) = &m.content {
                        self.declarations(nested);
                    }
                    continue;
                }
                Item::Struct(s)
                    if named(&s.attrs, "model") && self.models.insert(name(&s.ident)) =>
                {
                    continue;
                }
                Item::Struct(s) => &s.ident,
                Item::Enum(s) => &s.ident,
                Item::Type(s) => &s.ident,
                Item::Union(s) => &s.ident,
                _ => continue,
            };
            self.other_types.insert(name(other));
        }
    }

    fn eligible(&self, item: &syn::ItemImpl) -> bool {
        if item.trait_.is_some() || !item.attrs.is_empty() || !item.generics.params.is_empty() {
            return false;
        }
        let syn::Type::Path(ty) = &*item.self_ty else {
            return false;
        };
        ty.path.get_ident().is_some_and(|id| {
            self.models.contains(&name(id)) && !self.other_types.contains(&name(id))
        })
    }

    fn candidate(item: &ImplItem) -> Option<&syn::ImplItemFn> {
        match item {
            ImplItem::Fn(f) if f.attrs.is_empty() && f.sig.constness.is_none() => Some(f),
            _ => None,
        }
    }

    fn collect(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Mod(m) if m.content.is_some() => self.collect(&m.content.as_ref().unwrap().1),
                Item::Impl(block) if self.eligible(block) => {
                    // Never infer a call from the declaration's own name.
                    let mut rest = block.clone();
                    rest.items.retain(|item| {
                        let Some(f) = Self::candidate(item) else {
                            return true;
                        };
                        identifiers(
                            f.block.to_token_stream(),
                            self.calls.entry(name(&f.sig.ident)).or_default(),
                        );
                        false
                    });
                    identifiers(rest.into_token_stream(), &mut self.native);
                }
                _ => identifiers(item.to_token_stream(), &mut self.native),
            }
        }
    }

    fn follow_calls(&mut self) {
        let mut pending: Vec<_> = self
            .calls
            .keys()
            .filter(|k| self.native.contains(*k))
            .cloned()
            .collect();
        while let Some(method) = pending.pop() {
            for called in self.calls.remove(&method).unwrap_or_default() {
                if self.native.insert(called.clone()) && self.calls.contains_key(&called) {
                    pending.push(called);
                }
            }
        }
    }

    fn strip(&self, items: &mut [Item]) {
        for item in items {
            match item {
                Item::Mod(m) => {
                    if let Some((_, nested)) = &mut m.content {
                        self.strip(nested);
                    }
                }
                Item::Impl(block) if self.eligible(block) => {
                    for method in &mut block.items {
                        if let Some(f) = Self::candidate(method)
                            && self.calls.contains_key(&name(&f.sig.ident))
                            && let ImplItem::Fn(f) = method
                        {
                            f.block.stmts.clear();
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

#[derive(Default)]
struct Sources {
    parsed: BTreeMap<PathBuf, (syn::File, bool)>,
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
        let mut has_api = false;
        filter(&mut tree.items, &mut has_api);
        self.parsed.insert(file.to_owned(), (tree, has_api));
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
    let indirect = sources
        .indirect
        .iter()
        .any(|p| sources.modules.get(p) != Some(&true));
    if !indirect {
        for (path, test_only) in sources.modules {
            if test_only
                && (sources.parsed.remove(&path).is_some() || sources.files.contains_key(&path))
            {
                sources.files.insert(
                    path,
                    ApiSource {
                        test_only: true,
                        ..ApiSource::default()
                    },
                );
            }
        }
    }
    let mut methods = ModelMethods::default();
    if !indirect && sources.files.values().all(|part| part.test_only) {
        for (tree, _) in sources.parsed.values() {
            methods.declarations(&tree.items);
        }
        if !methods.models.is_empty() {
            for (tree, _) in sources.parsed.values() {
                methods.collect(&tree.items);
            }
            methods.follow_calls();
        }
    }
    for (path, (mut tree, has_api)) in sources.parsed {
        if !methods.calls.is_empty() {
            methods.strip(&mut tree.items);
        }
        sources
            .files
            .insert(path, ApiSource::filtered(tree, has_api));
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
