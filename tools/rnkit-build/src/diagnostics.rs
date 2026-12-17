//! Machine-readable locations from Cargo's compiler-message stream. Omit
//! source snippets, absolute paths, rendered compiler output and app data.
use serde_json::{Value, json};
use std::path::{Component, Path};

/// A normal target dependency would bring developer tools into a release.
#[derive(Debug)]
pub struct DevelopmentDependency(pub String);
impl std::fmt::Display for DevelopmentDependency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} is a development dependency. Remove it or the live feature from the release dependency graph",
            self.0
        )
    }
}
impl std::error::Error for DevelopmentDependency {}

#[derive(Debug)]
pub struct CheckErrors(pub Vec<Value>);

impl std::fmt::Display for CheckErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rust compilation reported {} errors", self.0.len())
    }
}
impl std::error::Error for CheckErrors {}

fn location(file: &str, root: &Path) -> Option<String> {
    let path = Path::new(file);
    let path = if path.is_absolute() {
        path.strip_prefix(root).ok()?
    } else {
        path
    };
    if !path
        .components()
        .all(|v| matches!(v, Component::Normal(_) | Component::CurDir))
    {
        return None;
    }
    Some(path.to_str()?.replace('\\', "/"))
}
impl CheckErrors {
    pub(crate) fn parse(input: &[u8], root: &Path) -> Option<Self> {
        let mut errors = vec![];
        for line in input.split(|b| *b == b'\n') {
            let Ok(item) = serde_json::from_slice::<Value>(line) else {
                continue;
            };
            if item["reason"] != "compiler-message" {
                continue;
            }
            let message = &item["message"];
            if message["level"] != "error" {
                continue;
            }
            let code = message["code"]["code"].as_str().filter(|s| {
                s.len() == 5 && s.starts_with('E') && s[1..].bytes().all(|c| c.is_ascii_digit())
            });
            let primary = message["spans"]
                .as_array()
                .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true));
            if code.is_none() && primary.is_none() {
                continue;
            }
            errors.push(json!({
                "code":code.unwrap_or("RUSTC"),
                "file":primary.and_then(|s|location(s["file_name"].as_str()?,root)),
                "line":primary.and_then(|s|s["line_start"].as_u64()),
                "column":primary.and_then(|s|s["column_start"].as_u64()),
                "suggestion":code.map_or_else(||"Run rnkit check for the compiler message".to_owned(),|key|format!("rustc --explain {key}")),
                "documentation":code.map(|key|format!("https://doc.rust-lang.org/error_codes/{key}.html")),
            }));
            if errors.len() == 32 {
                break;
            }
        }
        (!errors.is_empty()).then_some(Self(errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_primary_locations_and_codes_are_exposed() {
        let message = |path: &str| {
            json!({
                "reason":"compiler-message",
                "message":{"level":"error","code":{"code":"E0308"},
                "message":"secret", "spans":[{"file_name":path,"is_primary":true,"line_start":8,"column_start":12,"text":["secret"]}]}
            })
        };
        let data = format!(
            "{}\n{}",
            message("src/model.rs"),
            message("../private/key.rs")
        );
        let report = CheckErrors::parse(data.as_bytes(), Path::new("project"))
            .unwrap()
            .0;
        assert_eq!(report[0]["file"], "src/model.rs");
        assert_eq!(report[0]["line"], 8);
        assert_eq!(report[0]["column"], 12);
        assert_eq!(report[0]["code"], "E0308");
        assert!(report[1]["file"].is_null());
        assert!(!json!(report).to_string().contains("secret"));
    }
}
