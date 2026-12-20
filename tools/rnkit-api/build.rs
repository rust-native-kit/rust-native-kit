//! Build a small, versioned index of the public Rust facade from source.
//! No user application, environment variables or native SDK tables are embedded.
use proc_macro2::{Ident, Span};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};
use syn::{Item, UseTree, Visibility, spanned::Spanned};

#[derive(Clone, Default)]
struct Export {
    name: String,
    cfg: Vec<String>,
    prelude: bool,
}
type Exports = BTreeMap<String, BTreeMap<String, Export>>;

fn raw(src: &str, span: Span) -> String {
    src[span.byte_range()]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn cfg(src: &str, attrs: &[syn::Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .map(|a| raw(src, a.span()))
        .collect()
}

fn public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn uses(tree: &UseTree, root: Option<&str>, visit: &mut impl FnMut(&str, &Ident, &Ident)) {
    match tree {
        UseTree::Path(path) => {
            let name = path.ident.to_string();
            uses(&path.tree, root.or(Some(&name)), visit)
        }
        UseTree::Group(g) => {
            for entry in &g.items {
                uses(entry, root, visit)
            }
        }
        UseTree::Name(name) => visit(root.unwrap_or_default(), &name.ident, &name.ident),
        UseTree::Rename(alias) => visit(root.unwrap_or_default(), &alias.ident, &alias.rename),
        _ => (),
    }
}
fn exports(source: &str) -> Exports {
    let file = syn::parse_file(source).expect("parse rust-native-kit facade");
    let mut prelude = BTreeSet::new();
    for item in &file.items {
        if let Item::Mod(m) = item
            && m.ident == "prelude"
            && let Some((_, items)) = &m.content
        {
            for item in items {
                if let Item::Use(u) = item
                    && public(&u.vis)
                {
                    uses(&u.tree, None, &mut |_, _, n| {
                        prelude.insert(n.to_string());
                    });
                }
            }
        }
    }
    // Public items can also be re-exported from a local facade module.
    let locals: BTreeSet<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(m) if m.content.is_none() => Some(m.ident.to_string()),
            _ => None,
        })
        .collect();
    let mut map = Exports::new();
    for item in &file.items {
        if let Item::Use(u) = item
            && public(&u.vis)
        {
            uses(&u.tree, None, &mut |lib, n, alias| {
                let source_crate = if lib.starts_with("rnkit_") {
                    lib.replace('_', "-")
                } else if locals.contains(lib) {
                    "rust-native-kit".to_owned()
                } else {
                    return;
                };
                let e = Export {
                    name: alias.to_string(),
                    cfg: cfg(source, &u.attrs),
                    prelude: prelude.contains(&alias.to_string()),
                };
                map.entry(source_crate)
                    .or_default()
                    .insert(n.to_string(), e);
            });
        }
    }
    // Resolve forwarding exports at their defining crate so a query for
    // a value type finds its inherent methods as well as the public alias.
    for (src, dst, names) in [
        ("rnkit-input", "rnkit-platform", &["Edit"][..]),
        (
            "rnkit-runtime",
            "rnkit-platform",
            &["PressChange", "EventSink"][..],
        ),
        (
            "rnkit-renderer",
            "rnkit-layout",
            &["ScrollSpec", "ScrollTarget"][..],
        ),
        (
            "rnkit-navigation",
            "rnkit-core",
            &["PresentationSpec", "PresentationStyle", "SheetHeight"][..],
        ),
    ] {
        for &name in names {
            if let Some(e) = map.get_mut(src).and_then(|m| m.remove(name)) {
                map.entry(dst.into()).or_default().insert(name.into(), e);
            }
        }
    }
    map
}

struct File<'a> {
    lib: &'a str,
    path: &'a str,
    src: &'a str,
    names: &'a BTreeMap<String, Export>,
    entries: &'a mut Vec<Value>,
}

impl File<'_> {
    fn record(
        &mut self,
        parent: Option<&str>,
        name: &Ident,
        kind: &str,
        signature: String,
        attrs: &[syn::Attribute],
    ) {
        let line = name.span().start().line;
        let local = name.to_string();
        let Some(exp) = self.names.get(parent.unwrap_or(&local)) else {
            return;
        };
        if attrs
            .iter()
            .any(|a| a.path().is_ident("doc") && raw(self.src, a.span()).contains("doc(hidden)"))
        {
            return;
        }
        let mut conditions = exp.cfg.clone();
        conditions.extend(cfg(self.src, attrs));
        // What a development guest runs in place of threads and timers has
        // the same names. An app is written against the two others.
        if self.lib == "rnkit-task" && self.path.ends_with("/guest.rs") {
            return;
        }
        if self.lib == "rnkit-task" {
            if self.path.ends_with("/browser.rs") {
                conditions.push(
                    r#"#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]"#.to_string(),
                );
            } else if self.path.ends_with("/native.rs") && conditions.is_empty() {
                conditions.push(
                    r#"#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]"#
                        .to_string(),
                );
            }
        }
        let name = if parent.is_some() {
            format!("{}::{local}", exp.name)
        } else {
            exp.name.clone()
        };
        let mut item = json!({"name":name,"kind":kind,"crate":self.lib,
            "path":format!("rust_native::{name}"),"signature":signature,
            "prelude":exp.prelude, "source":self.path,"line":line,
            "conditions":conditions,"runtime":"unverified"});
        if kind == "macro" {
            item["name"] = json!(format!("{name}!"));
        }
        self.entries.push(item);
    }

    fn scan(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Fn(f) if public(&f.vis) => {
                    let name = &f.sig.ident;
                    let (kind, signature) = if f
                        .attrs
                        .iter()
                        .any(|a| a.path().is_ident("proc_macro_attribute"))
                    {
                        ("attribute", format!("#[{name}]"))
                    } else {
                        ("function", raw(self.src, f.sig.span()))
                    };
                    self.record(None, name, kind, signature, &f.attrs);
                }
                Item::Struct(s) if public(&s.vis) => self.record(
                    None,
                    &s.ident,
                    "struct",
                    format!("struct {}{}", s.ident, raw(self.src, s.generics.span())),
                    &s.attrs,
                ),
                Item::Enum(s) if public(&s.vis) => self.record(
                    None,
                    &s.ident,
                    "enum",
                    format!("enum {}{}", s.ident, raw(self.src, s.generics.span())),
                    &s.attrs,
                ),
                Item::Type(s) if public(&s.vis) => self.record(
                    None,
                    &s.ident,
                    "type",
                    raw(self.src, s.span())
                        .split("pub type ")
                        .last()
                        .unwrap_or("")
                        .into(),
                    &s.attrs,
                ),
                Item::Trait(s) if public(&s.vis) => {
                    let owner = s.ident.to_string();
                    self.record(None, &s.ident, "trait", format!("trait {owner}"), &s.attrs);
                    for t in &s.items {
                        if let syn::TraitItem::Fn(f) = t {
                            self.record(
                                Some(&owner),
                                &f.sig.ident,
                                "trait method",
                                raw(self.src, f.sig.span()),
                                &f.attrs,
                            );
                        }
                    }
                }
                Item::Impl(i) if i.trait_.is_none() => {
                    if let syn::Type::Path(t) = i.self_ty.as_ref()
                        && let Some(seg) = t.path.segments.last()
                    {
                        let owner = seg.ident.to_string();
                        for entry in &i.items {
                            if let syn::ImplItem::Fn(f) = entry
                                && public(&f.vis)
                            {
                                self.record(
                                    Some(&owner),
                                    &f.sig.ident,
                                    "method",
                                    raw(self.src, f.sig.span()),
                                    &f.attrs,
                                );
                            }
                        }
                    }
                }
                Item::Macro(m) if self.lib == "rnkit-core" && m.mac.path.is_ident("id") => {
                    if let Ok(name) = m.mac.parse_body::<Ident>() {
                        self.record(None, &name, "struct", format!("struct {name}"), &m.attrs);
                    }
                }
                Item::Macro(m) if m.attrs.iter().any(|a| a.path().is_ident("macro_export")) => {
                    if let Some(name) = &m.ident {
                        self.record(None, name, "macro", format!("{name}!(...)"), &m.attrs);
                    }
                }
                _ => (),
            }
        }
    }
}

fn files(path: &Path) -> Vec<PathBuf> {
    println!("cargo:rerun-if-changed={}", path.display());
    let mut paths = vec![];
    for p in fs::read_dir(path).unwrap() {
        let p = p.unwrap().path();
        if p.is_symlink() {
            continue;
        }
        if p.is_dir() {
            paths.extend(files(&p));
        } else if p.extension().is_some_and(|v| v == "rs") {
            paths.push(p);
        }
    }
    paths.sort();
    paths
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .expect("workspace file")
        .to_str()
        .unwrap()
        .replace('\\', "/")
}

fn examples(root: &Path, entries: &mut [Value]) {
    let dir = root.join("examples/counter/src");
    if !dir.is_dir() {
        return;
    }
    let mut paths = files(&dir);
    for name in ["conversation", "list-tabs", "router", "tabs", "routing"] {
        let samples = root
            .join("tools/rnkit-build/templates")
            .join(name)
            .join("src");
        if samples.is_dir() {
            paths.extend(files(&samples));
        }
    }
    let sources = paths
        .into_iter()
        .map(|path| (relative(root, &path), fs::read_to_string(path).unwrap()))
        .collect::<Vec<_>>();
    for entry in entries {
        let name = entry["name"].as_str().unwrap().rsplit("::").next().unwrap();
        let needle = match entry["kind"].as_str().unwrap() {
            "trait method" | "method" => format!(".{name}("),
            "attribute" => format!("#[{name}"),
            "macro" => name.to_owned(),
            "function" => format!("{name}("),
            _ => continue,
        };
        let uses=sources.iter().filter_map(|(file,src)|{
            let (index,_)=src.match_indices(&needle).find(|(i,_)|{
                !src[..*i].chars().next_back().is_some_and(|c| (c.is_alphanumeric()||c=='_') && !needle.starts_with('.'))
            })?;
            Some(json!({"source":file,"line":1+src[..index].bytes().filter(|b|*b==b'\n').count()}))
        }).take(3).collect::<Vec<_>>();
        if !uses.is_empty() {
            entry["examples"] = json!(uses);
        }
    }
}

// The link points to the native factory that handles the default
// control. Options such as a styled button may select a different branch.
fn adapters(root: &Path, entries: &mut [Value]) {
    for (target, path) in [
        ("android", "platforms/android/rnkit-android/src/views.rs"),
        ("ios", "platforms/apple/rnkit-ios/src/lib.rs"),
        ("macos", "platforms/apple/rnkit-macos/src/lib.rs"),
        ("web", "platforms/web/rnkit-web/src/lib.rs"),
        ("windows", "platforms/windows/rnkit-windows/src/views.rs"),
    ] {
        let file = root.join(path);
        if !file.is_file() {
            continue;
        }
        println!("cargo:rerun-if-changed={}", file.display());
        let src = fs::read_to_string(file).expect("read adapter source");
        for entry in entries.iter_mut() {
            let marker = match entry["name"].as_str().unwrap() {
                "text" => "Kind::Text =>",
                "button" => match target {
                    "android" => "Button::new_context(env, context)",
                    "ios" => "UIButton::buttonWithType(",
                    "macos" => "Kind::Button | Kind::Pressable { .. }",
                    "web" => "Kind::Button | Kind::StyledButton",
                    _ => "let button = Button::new()?",
                },
                "text_field" => "Kind::TextField(",
                "text_area" => "Kind::TextArea(",
                "switch" | "slider" => {
                    if target == "web" {
                        "Kind::Level(_) =>"
                    } else {
                        "Kind::Level("
                    }
                }
                "progress" => "Kind::Level(",
                "col!" | "view" | "spacer" => {
                    if target == "web" {
                        "Kind::Stack(Axis::Vertical)"
                    } else {
                        "Kind::Stack(axis) =>"
                    }
                }
                "row!" => {
                    if target == "web" {
                        "Kind::Stack(Axis::Horizontal)"
                    } else {
                        "Kind::Stack(axis) =>"
                    }
                }
                "stack!" => "Kind::Overlay =>",
                "image" => "create.get::<rnkit_image::Frame>()",
                "scroll_view" => "Kind::Scroll(",
                "canvas" => "create.get::<rnkit_canvas::Surface>()",
                "list" => "create.get::<rnkit_list::Source>()",
                "modal" | "sheet" => "Kind::Presentation(",
                _ => continue,
            };
            if let Some((line, code)) = src.lines().enumerate().find(|(_, s)| {
                s.contains(marker) && (!marker.starts_with("Kind::") || s.contains("=>"))
            }) {
                entry["native"][target] =
                    json!({"source":path,"line":line+1,"factory":code.trim()});
            }
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("api.json");
    let facade = root.join("crates/rust-native-kit/src/lib.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if !facade.is_file() {
        println!("cargo:rustc-env=RNKIT_API_CHECKOUT=");
        println!("cargo:rerun-if-changed=api.json");
        fs::copy("api.json", out).expect("need the RNKit workspace or the packaged API snapshot");
        return;
    }
    println!("cargo:rustc-env=RNKIT_API_CHECKOUT={}", root.display());
    println!("cargo:rerun-if-changed={}", facade.display());
    let facade_src = fs::read_to_string(&facade).unwrap();
    let exported = exports(&facade_src);
    let mut entries = vec![];
    let facade_items = syn::parse_file(&facade_src).unwrap().items;
    let mut functions = |items: &[Item], prefix: &str| {
        let names = items
            .iter()
            .filter_map(|i| match i {
                Item::Fn(f) if public(&f.vis) => {
                    let n = f.sig.ident.to_string();
                    Some((
                        n.clone(),
                        Export {
                            name: format!("{prefix}{n}"),
                            ..Default::default()
                        },
                    ))
                }
                _ => None,
            })
            .collect();
        File {
            lib: "rust-native-kit",
            path: "crates/rust-native-kit/src/lib.rs",
            src: &facade_src,
            names: &names,
            entries: &mut entries,
        }
        .scan(items);
    };
    functions(&facade_items, "");
    for item in &facade_items {
        if let Item::Mod(m) = item
            && m.ident == "dev"
            && let Some((_, items)) = &m.content
        {
            functions(items, "dev::");
        }
    }
    for (lib, names) in exported {
        let dir = root.join("crates").join(&lib).join("src");
        for path in files(&dir) {
            let src = fs::read_to_string(&path).unwrap();
            let file = syn::parse_file(&src).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            File {
                lib: &lib,
                path: &relative(&root, &path),
                src: &src,
                names: &names,
                entries: &mut entries,
            }
            .scan(&file.items);
        }
    }
    entries.sort_by_key(|e| e["path"].as_str().unwrap().to_owned());
    examples(&root, &mut entries);
    adapters(&root, &mut entries);
    fs::write(out, serde_json::to_vec(&entries).unwrap()).unwrap();
}
