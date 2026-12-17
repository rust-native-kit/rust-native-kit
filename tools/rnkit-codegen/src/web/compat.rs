//! Reads the browser compatibility data of MDN: since which version each
//! browser has had what the standards declare, and what the language itself
//! has, which no standard declares in a form that a program reads.
use crate::{Error, Result, err, json::Json};
use std::path::Path;

/// Since when the three browser engines have had something. Each is a
/// version, `-` when the browser does not have it, and nothing when the data
/// does not say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Support {
    pub chrome: String,
    pub firefox: String,
    pub safari: String,
    pub deprecated: bool,
}

impl Support {
    /// Whether all three have it.
    pub fn everywhere(&self) -> bool {
        [&self.chrome, &self.firefox, &self.safari]
            .iter()
            .all(|since| !since.is_empty() && *since != "-" && *since != "preview")
    }

    /// Whether none of the three has it.
    pub fn nowhere(&self) -> bool {
        [&self.chrome, &self.firefox, &self.safari]
            .iter()
            .all(|since| *since == "-" || *since == "preview")
    }
}

/// What the data lists of the language itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// An object that has members: `Array`, `Math`, `Intl.Collator`.
    Object,
    /// What is in no object: `parseInt`, `globalThis`, `NaN`.
    Global,
    /// What makes an object.
    Constructor,
    /// The data does not say whether a member is a function or a value,
    /// or whether it is of the object or of what the object makes.
    Member,
}

/// One thing of the language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builtin {
    /// The object, with the objects that it is in: `Intl.Collator`. What is
    /// in no object is here by its own name.
    pub owner: String,
    pub part: Part,
    /// The name of a member, as the data has it: `at`, `@@iterator`.
    pub name: String,
    /// The standard, by the name in the address of its text.
    pub spec: String,
    /// What the data says of the browsers, when it says anything.
    pub support: Option<Support>,
}

pub struct Compat {
    pub version: String,
    root: Json,
}

impl Compat {
    /// Reads `data.json` of `@mdn/browser-compat-data`.
    pub fn read(file: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| Error(format!("{}: {error}", file.display())))?;
        Self::parse(&text).map_err(|error| Error(format!("{}: {}", file.display(), error.0)))
    }

    pub(crate) fn parse(text: &str) -> Result<Self> {
        let root = Json::read(text)?;
        let version = root
            .get("__meta")
            .map(|meta| meta.text_of("version").to_owned())
            .unwrap_or_default();
        let language = root.get("javascript").and_then(|all| all.get("builtins"));
        if version.is_empty() || root.get("api").is_none() || language.is_none() {
            return err("not the data of `@mdn/browser-compat-data`");
        }
        Ok(Self { version, root })
    }

    /// The objects of the language and what is in them, in the order of
    /// the data, which lists them under `javascript.builtins`.
    pub fn builtins(&self) -> Vec<Builtin> {
        let objects = self
            .root
            .get("javascript")
            .and_then(|all| all.get("builtins"));
        let mut found = Vec::new();
        for (name, node) in objects.into_iter().flat_map(children) {
            if has_members(node, None) {
                object(&[name], node, None, &mut found);
            } else {
                found.push(builtin(name.to_owned(), Part::Global, "", node));
            }
        }
        found
    }

    /// What the data lists of `WebAssembly` that the standards do not
    /// declare in Web IDL: its errors, which are specified as the language
    /// specifies its own. `declared` says whether an object, or a member of
    /// one, is in the standards that were read.
    pub fn beside(&self, declared: &dyn Fn(&str, Option<&str>) -> bool) -> Vec<Builtin> {
        const OWNER: &str = "WebAssembly";
        let api = self.root.get("webassembly").and_then(|all| all.get("api"));
        let mut found = Vec::new();
        for (key, node) in api.into_iter().flat_map(children) {
            // The data has what is of `WebAssembly` itself as `name_static`.
            match key.strip_suffix("_static") {
                Some(name) if !declared(OWNER, Some(name)) => {
                    found.push(builtin(OWNER.to_owned(), Part::Member, name, node));
                }
                None if !declared(&format!("{OWNER}.{key}"), None) => {
                    object(&[OWNER, key], node, None, &mut found);
                }
                _ => {}
            }
        }
        found
    }

    /// What the data says about a path such as `api`, `Element`, `id`.
    pub fn support(&self, path: &[&str]) -> Option<Support> {
        let mut node = &self.root;
        for part in path {
            node = node.get(part)?;
        }
        supported(node)
    }
}

/// What a node of the data says of the browsers.
fn supported(node: &Json) -> Option<Support> {
    let compat = node.get("__compat")?;
    let support = compat.get("support")?;
    let deprecated = compat
        .get("status")
        .and_then(|status| status.get("deprecated"))
        .is_some_and(Json::is_true);
    Some(Support {
        chrome: since(support.get("chrome")),
        firefox: since(support.get("firefox")),
        safari: since(support.get("safari")),
        deprecated,
    })
}

/// What the data lists under a node.
fn children(node: &Json) -> impl Iterator<Item = (&str, &Json)> {
    let entries: &[(String, Json)] = match node {
        Json::Map(entries) => entries,
        _ => &[],
    };
    entries
        .iter()
        .filter(|(key, _)| key != "__compat")
        .map(|(key, child)| (key.as_str(), child))
}

/// The page of MDN on what a node is.
fn page(node: &Json) -> Option<&str> {
    node.get("__compat")?.get("mdn_url")?.text()
}

/// Whether what the data lists under an object is a member of it, and not
/// a note on how it behaves, such as "Stable sorting". A note has a
/// description and no page of its own under the page of the object.
fn is_member(node: &Json, base: Option<&str>) -> bool {
    let described = node
        .get("__compat")
        .is_some_and(|compat| compat.get("description").is_some());
    if !described {
        return true;
    }
    match (page(node), base) {
        (Some(page), Some(base)) => {
            !page.contains('#')
                && page
                    .strip_prefix(base)
                    .is_some_and(|rest| rest.starts_with('/'))
        }
        _ => false,
    }
}

fn has_members(node: &Json, base: Option<&str>) -> bool {
    let base = page(node).or(base);
    children(node).any(|(_, child)| is_member(child, base))
}

/// An object, what makes it, its members, and the objects in it.
fn object(path: &[&str], node: &Json, base: Option<&str>, found: &mut Vec<Builtin>) {
    let base = page(node).or(base);
    let owner = path.join(".");
    found.push(builtin(owner.clone(), Part::Object, "", node));
    for (key, child) in children(node) {
        // The data has what makes an object under the name of the object.
        let makes = path.last() == Some(&key);
        if !makes && has_members(child, base) {
            let mut inner = path.to_vec();
            inner.push(key);
            object(&inner, child, base, found);
        } else if is_member(child, base) {
            let (part, name) = if makes {
                (Part::Constructor, "")
            } else {
                (Part::Member, key)
            };
            found.push(builtin(owner.clone(), part, name, child));
        }
    }
}

fn builtin(owner: String, part: Part, name: &str, node: &Json) -> Builtin {
    let address = match node
        .get("__compat")
        .and_then(|compat| compat.get("spec_url"))
    {
        Some(Json::Text(address)) => address.as_str(),
        Some(list @ Json::List(_)) => list.items().first().and_then(Json::text).unwrap_or(""),
        _ => "",
    };
    Builtin {
        owner,
        part,
        name: name.to_owned(),
        spec: standard(address),
        support: supported(node),
    }
}

/// The name of a standard in the address of its text: `ecma262` in
/// `https://tc39.es/ecma262/multipage/..`, `proposal-x` in
/// `https://github.com/tc39/proposal-x`, `html` in
/// `https://html.spec.whatwg.org/..`, and `webassembly` in
/// `https://webassembly.github.io/spec/..`, where the last part says
/// nothing.
fn standard(address: &str) -> String {
    let rest = address.split_once("//").map_or(address, |(_, rest)| rest);
    let mut parts = rest.split(['/', '#', '?']).filter(|part| !part.is_empty());
    let host = parts.next().unwrap_or_default();
    let (first, second) = (parts.next(), parts.next());
    let label = host.split('.').next().unwrap_or(host);
    let name = match (host, first, second) {
        ("github.com", _, Some(repository)) => repository,
        ("tc39.es", Some(name), _) => name,
        (host, Some(name), _) if host.ends_with(".github.io") && name != "spec" => name,
        _ => label,
    };
    name.to_lowercase()
}

/// The version from which a browser has had something under its own name
/// and without a setting to turn it on.
fn since(support: Option<&Json>) -> String {
    let statements = match support {
        Some(list @ Json::List(_)) => list.items(),
        Some(one @ Json::Map(_)) => std::slice::from_ref(one),
        _ => return String::new(),
    };
    for statement in statements {
        let other = ["flags", "prefix", "alternative_name", "version_removed"]
            .iter()
            .any(|key| statement.get(key).is_some());
        if other {
            continue;
        }
        return match statement.get("version_added") {
            Some(Json::Text(version)) => version.clone(),
            Some(Json::Bool(false)) => "-".to_owned(),
            _ => String::new(),
        };
    }
    "-".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_is_the_version_without_a_prefix_or_a_flag() {
        let compat = Compat::parse(
            r#"{
              "__meta": {"version": "8.1.13"},
              "javascript": {"builtins": {}},
              "api": {
                "Player": {
                  "__compat": {
                    "support": {
                      "chrome": {"version_added": "19"},
                      "firefox": [
                        {"version_added": "64"},
                        {"alternative_name": "mozPlayer", "version_added": "9"}
                      ],
                      "safari": {"version_added": false}
                    },
                    "status": {"deprecated": false}
                  },
                  "play": {
                    "__compat": {
                      "support": {
                        "chrome": [{"prefix": "webkit", "version_added": "15"}],
                        "firefox": {"version_added": "preview"},
                        "safari": {"version_added": null}
                      },
                      "status": {"deprecated": true}
                    }
                  },
                  "old": {
                    "__compat": {
                      "support": {
                        "chrome": {"version_added": "1", "version_removed": "50"},
                        "firefox": {"flags": [{"name": "x"}], "version_added": "70"},
                        "safari": {"version_added": false}
                      }
                    }
                  }
                }
              }
            }"#,
        )
        .unwrap();
        assert_eq!(compat.version, "8.1.13");
        let support = |chrome: &str, firefox: &str, safari: &str, deprecated| Support {
            chrome: chrome.to_owned(),
            firefox: firefox.to_owned(),
            safari: safari.to_owned(),
            deprecated,
        };
        let player = compat.support(&["api", "Player"]).unwrap();
        assert_eq!(player, support("19", "64", "-", false));
        assert!(!player.everywhere() && !player.nowhere());
        let play = compat.support(&["api", "Player", "play"]).unwrap();
        assert_eq!(play, support("-", "preview", "", true));
        let old = compat.support(&["api", "Player", "old"]).unwrap();
        assert_eq!(old, support("-", "-", "-", false));
        assert!(old.nowhere());
        assert!(support("1", "2", "3", false).everywhere());
        assert_eq!(compat.support(&["api", "Player", "stop"]), None);
        assert_eq!(compat.support(&["api", "Other"]), None);
        assert!(Compat::parse("{}").is_err());
        assert!(Compat::parse(r#"{"__meta": {"version": "1"}, "api": {}}"#).is_err());
    }

    #[test]
    fn the_objects_of_the_language_are_listed_with_their_members_and_not_with_notes() {
        let page = "https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects";
        let text = r#"{
          "__meta": {"version": "8.1.13"},
          "api": {},
          "javascript": {"builtins": {
            "Array": {
              "__compat": {
                "mdn_url": "PAGE/Array",
                "spec_url": "https://tc39.es/ecma262/multipage/indexed-collections.html#sec-array-objects",
                "support": {"chrome": {"version_added": "1"}, "firefox": {"version_added": "1"}, "safari": {"version_added": "1"}}
              },
              "Array": {"__compat": {"description": "<code>Array()</code> constructor", "mdn_url": "PAGE/Array/Array",
                "support": {"chrome": {"version_added": "1"}}}},
              "@@iterator": {"__compat": {"description": "[Symbol.iterator]", "mdn_url": "PAGE/Array/Symbol.iterator"}},
              "at": {"__compat": {"mdn_url": "PAGE/Array/at", "spec_url": ["https://tc39.es/proposal-x/#at", "https://tc39.es/ecma262/"],
                "support": {"chrome": {"version_added": "92"}, "firefox": {"version_added": "90"}, "safari": {"version_added": "15.4"}},
                "status": {"deprecated": true}}},
              "sort": {
                "__compat": {"mdn_url": "PAGE/Array/sort"},
                "stable_sorting": {"__compat": {"description": "Stable sorting"}}
              },
              "serializable_object": {"__compat": {"description": "<code>Array</code> is serializable", "mdn_url": "https://developer.mozilla.org/docs/Glossary/Serializable_object"}},
              "superset": {"__compat": {"description": "A superset", "mdn_url": "PAGE/Array#superset"}}
            },
            "BigInt": {
              "__compat": {"mdn_url": "PAGE/BigInt"},
              "abs": {"__compat": {"spec_url": "https://github.com/tc39/proposal-bigint-math?tab=readme-ov-file"}}
            },
            "Intl": {
              "__compat": {"mdn_url": "PAGE/Intl"},
              "Collator": {
                "__compat": {"mdn_url": "PAGE/Intl/Collator", "spec_url": "https://tc39.es/ecma402/#collator-objects"},
                "Collator": {
                  "__compat": {"description": "<code>Collator()</code> constructor", "mdn_url": "PAGE/Intl/Collator/Collator"},
                  "options_parameter": {"__compat": {"description": "<code>options</code> parameter"}}
                },
                "compare": {"__compat": {"mdn_url": "PAGE/Intl/Collator/compare"}}
              },
              "getCanonicalLocales": {"__compat": {"mdn_url": "PAGE/Intl/getCanonicalLocales"}}
            },
            "Proxy": {
              "__compat": {"mdn_url": "PAGE/Proxy"},
              "handler": {
                "apply": {"__compat": {"description": "<code>handler.apply()</code>", "mdn_url": "PAGE/Proxy/Proxy/apply"}}
              }
            },
            "parseInt": {
              "__compat": {"mdn_url": "PAGE/parseInt", "spec_url": "https://html.spec.whatwg.org/multipage/x.html#y"},
              "leading_zero_strings_as_decimal": {"__compat": {"description": "Parses leading-zero strings as decimal, not octal"}}
            }
          }}
        }"#;
        let compat = Compat::parse(&text.replace("PAGE", page)).unwrap();
        let found: Vec<String> = compat
            .builtins()
            .iter()
            .map(|builtin| {
                let support = builtin
                    .support
                    .as_ref()
                    .map_or_else(String::new, |support| {
                        format!(" {}/{}/{}", support.chrome, support.firefox, support.safari)
                    });
                format!(
                    "{} {:?} {} {}{support}",
                    builtin.owner, builtin.part, builtin.name, builtin.spec
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                "Array Object  ecma262 1/1/1",
                "Array Constructor   1//",
                "Array Member @@iterator ",
                "Array Member at proposal-x 92/90/15.4",
                "Array Member sort ",
                "BigInt Object  ",
                "BigInt Member abs proposal-bigint-math",
                "Intl Object  ",
                "Intl.Collator Object  ecma402",
                "Intl.Collator Constructor  ",
                "Intl.Collator Member compare ",
                "Intl Member getCanonicalLocales ",
                "Proxy Object  ",
                "Proxy.handler Object  ",
                "Proxy.handler Member apply ",
                "parseInt Global  html",
            ]
        );
        assert!(compat.builtins()[3].support.as_ref().unwrap().deprecated);
        assert!(compat.beside(&|_, _| false).is_empty());
    }

    #[test]
    fn what_web_idl_leaves_out_of_webassembly_is_listed_beside_the_language() {
        let page = "https://developer.mozilla.org/docs/WebAssembly/Reference/JavaScript_interface";
        let text = r#"{
          "__meta": {"version": "8.1.13"},
          "api": {},
          "javascript": {"builtins": {}},
          "webassembly": {"api": {
            "CompileError": {
              "__compat": {"mdn_url": "PAGE/CompileError", "spec_url": "https://webassembly.github.io/spec/js-api/#error-objects"},
              "CompileError": {"__compat": {"description": "<code>CompileError()</code> constructor", "mdn_url": "PAGE/CompileError/CompileError"}}
            },
            "Memory": {
              "__compat": {"mdn_url": "PAGE/Memory"},
              "grow": {"__compat": {"mdn_url": "PAGE/Memory/grow"}}
            },
            "promising_static": {"__compat": {"spec_url": "https://webassembly.github.io/js-promise-integration/js-api/#x"}},
            "validate_static": {"__compat": {"mdn_url": "PAGE/validate_static"}}
          }}
        }"#;
        let compat = Compat::parse(&text.replace("PAGE", page)).unwrap();
        // The standards declare `WebAssembly.Memory` and `validate`.
        let declared = |owner: &str, member: Option<&str>| {
            matches!(
                (owner, member),
                ("WebAssembly.Memory", None) | ("WebAssembly", Some("validate"))
            )
        };
        let found: Vec<String> = compat
            .beside(&declared)
            .iter()
            .map(|builtin| {
                format!(
                    "{} {:?} {} {}",
                    builtin.owner, builtin.part, builtin.name, builtin.spec
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                "WebAssembly.CompileError Object  webassembly",
                "WebAssembly.CompileError Constructor  ",
                "WebAssembly Member promising js-promise-integration",
            ]
        );
    }
}
