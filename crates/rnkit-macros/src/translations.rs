//! One function for each entry of the language files.
use crate::kit_path;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use syn::{Error, Ident, LitStr, Result, Token, parse::Parse};

const FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

pub struct Input {
    folder: LitStr,
    base: Option<LitStr>,
}
impl Parse for Input {
    fn parse(input: syn::parse::ParseStream) -> Result<Self> {
        let folder = input.parse()?;
        let mut base = None;
        if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let name: Ident = input.parse()?;
            if name != "base" {
                return Err(Error::new(name.span(), "expected base = \"en\""));
            }
            input.parse::<Token![=]>()?;
            base = Some(input.parse()?);
            input.parse::<Option<Token![,]>>()?;
        }
        Ok(Self { folder, base })
    }
}

enum Entry {
    Text(String),
    Plural(BTreeMap<String, String>),
}
impl Entry {
    fn texts(&self) -> Vec<&String> {
        match self {
            Self::Text(text) => vec![text],
            Self::Plural(forms) => forms.values().collect(),
        }
    }
}
type Entries = BTreeMap<String, Entry>;

fn collect(
    table: toml::Table,
    prefix: &str,
    into: &mut Entries,
) -> std::result::Result<(), String> {
    for (key, value) in table {
        let name = if prefix.is_empty() {
            key
        } else {
            format!("{prefix}_{key}")
        };
        let entry = match value {
            toml::Value::String(text) => Entry::Text(text),
            toml::Value::Table(table)
                if table.contains_key("other")
                    && table
                        .iter()
                        .all(|(key, text)| FORMS.contains(&key.as_str()) && text.is_str()) =>
            {
                Entry::Plural(
                    table
                        .into_iter()
                        .filter_map(|(key, text)| Some((key, text.as_str()?.to_owned())))
                        .collect(),
                )
            }
            toml::Value::Table(table) => {
                collect(table, &name, into)?;
                continue;
            }
            _ => return Err(format!("{name} is not a text")),
        };
        if into.insert(name.clone(), entry).is_some() {
            return Err(format!("{name} is there twice"));
        }
    }
    Ok(())
}

/// The names between braces. `{{` and `}}` are plain braces.
fn arguments(text: &str) -> std::result::Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '{' => {
                let name: String = chars.by_ref().take_while(|c| *c != '}').collect();
                if syn::parse_str::<Ident>(&name).is_err() {
                    return Err(format!("{{{name}}} is not a name. Write {{{{ for a brace"));
                }
                names.insert(name);
            }
            '}' => return Err("a } without its {. Write }} for a brace".into()),
            _ => {}
        }
    }
    Ok(names)
}

fn read(file: &Path) -> std::result::Result<Entries, String> {
    let text = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|error| error.to_string())?;
    let mut entries = Entries::new();
    collect(table, "", &mut entries)?;
    for (name, entry) in &entries {
        for text in entry.texts() {
            arguments(text).map_err(|error| format!("{name}: {error}"))?;
        }
    }
    Ok(entries)
}

fn write(text: &str) -> Tokens {
    let names = arguments(text).unwrap_or_default();
    let names = names.iter().map(|name| format_ident!("{name}"));
    quote!(::std::format!(#text #(, #names = #names)*))
}

pub fn expand(input: Input) -> Result<Tokens> {
    let span = input.folder.span();
    let fail = |text: String| Error::new(span, text);
    let root = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| fail("no package folder".into()))?;
    let folder = root.join(input.folder.value());
    let mut files = BTreeMap::new();
    let listed =
        std::fs::read_dir(&folder).map_err(|e| fail(format!("{}: {e}", folder.display())))?;
    for file in listed.flatten().map(|entry| entry.path()) {
        if file.extension().is_some_and(|ext| ext == "toml")
            && let Some(name) = file.file_stem().and_then(|name| name.to_str())
        {
            files.insert(name.replace('_', "-"), file);
        }
    }
    let base = match &input.base {
        Some(base) => base.value(),
        None if files.len() == 1 => files.keys().next().cloned().unwrap_or_default(),
        None => "en".into(),
    };
    if !files.contains_key(&base) {
        return Err(fail(format!(
            "no {base}.toml in {}. Name the language that has every text with base = \"ko\"",
            folder.display()
        )));
    }
    let mut languages = Vec::new();
    for (name, file) in &files {
        let entries = read(file).map_err(|e| fail(format!("{}: {e}", file.display())))?;
        languages.push((name.clone(), file.clone(), entries));
    }
    // The base comes first and stands in where another file has no text.
    languages.sort_by_key(|(name, ..)| *name != base);
    let (_, _, first) = &languages[0];
    for (_, file, entries) in &languages[1..] {
        for (name, entry) in entries {
            let Some(known) = first.get(name) else {
                return Err(fail(format!(
                    "{}: {name} is not in {base}.toml",
                    file.display()
                )));
            };
            let known: BTreeSet<_> = used(known);
            if let Some(extra) = used(entry).difference(&known).next() {
                return Err(fail(format!(
                    "{}: {name} uses {{{extra}}}, which {base}.toml does not have",
                    file.display()
                )));
            }
        }
    }
    let kit = kit_path();
    let mut functions = Vec::new();
    for (name, entry) in first {
        let function = syn::parse_str::<Ident>(name)
            .map_err(|_| fail(format!("{name} cannot be the name of a function")))?;
        let plural = languages
            .iter()
            .any(|(_, _, all)| matches!(all.get(name), Some(Entry::Plural(_))));
        let mut names = used(entry);
        if plural {
            names.remove("count");
        }
        let names: Vec<_> = names.iter().map(|name| format_ident!("{name}")).collect();
        let count = plural.then(|| quote!(, count: u64));
        let arms = languages
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(at, (tag, _, all))| {
                let text = body(all.get(name)?, tag, &kit);
                Some(quote!(#at => #text,))
            });
        let arms: Vec<_> = arms.collect();
        let fallback = body(entry, &base, &kit);
        let text = if arms.is_empty() {
            fallback
        } else {
            quote!(match self.0.pick(LANGUAGES) { #(#arms)* _ => #fallback })
        };
        let doc = entry
            .texts()
            .last()
            .map(|text| text.to_string())
            .unwrap_or_default();
        functions.push(quote! {
            #[doc = #doc]
            pub fn #function(self #count #(, #names: impl ::std::fmt::Display)*) -> ::std::string::String {
                #text
            }
        });
    }
    let tags = languages.iter().map(|(name, ..)| name);
    let paths = languages
        .iter()
        .map(|(_, file, _)| LitStr::new(&file.to_string_lossy(), Span::call_site()));
    Ok(quote! {
        /// The languages of the app. The first one has every text.
        pub const LANGUAGES: &[&str] = &[#(#tags),*];
        // Cargo compiles this again after a change in one of the files.
        #(const _: &[u8] = ::core::include_bytes!(#paths);)*
        /// The texts of the app in the language of the window.
        #[derive(Clone, Copy)]
        pub struct Words(#kit::language::Language);
        /// Call from a screen or component.
        pub fn words() -> Words {
            Words(#kit::language::language())
        }
        #[allow(dead_code, unused_variables)]
        impl Words {
            #(#functions)*
        }
    })
}

fn used(entry: &Entry) -> BTreeSet<String> {
    let mut names: BTreeSet<_> = entry
        .texts()
        .iter()
        .flat_map(|text| arguments(text).unwrap_or_default())
        .collect();
    if matches!(entry, Entry::Plural(_)) {
        names.insert("count".into());
    }
    names
}

fn body(entry: &Entry, tag: &str, kit: &Tokens) -> Tokens {
    match entry {
        Entry::Text(text) => write(text),
        Entry::Plural(forms) => {
            let other = forms.get("other").map(|text| write(text));
            let arms = forms
                .iter()
                .filter(|(form, _)| *form != "other")
                .map(|(form, text)| {
                    let text = write(text);
                    quote!(#form => #text,)
                });
            quote!(match #kit::language::plural(#tag, count) { #(#arms)* _ => #other })
        }
    }
}
