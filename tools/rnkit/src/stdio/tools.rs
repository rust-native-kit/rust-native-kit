//! What a coding assistant can do. A description is the only thing that it
//! reads before a call, so each one says when to use the tool.
use crate::agent::{self, App};
use rnkit_api::{Catalog, Scope, Search};
use rnkit_build::Target;
use serde_json::{Map, Value, json};
use std::path::PathBuf;

struct Tool {
    name: &'static str,
    about: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
    /// It changes the running app, like a person who uses it.
    acts: bool,
}
const TOOLS: &[Tool] = &[
    Tool {
        name: "rnkit_look",
        about: "See the running app: a picture, and each view with its text, place, size, colors, spacing, state and line of code. Use it before and after you change a screen.",
        required: &[],
        optional: &["target", "picture", "all"],
        acts: false,
    },
    Tool {
        name: "rnkit_press",
        about: "Press a button of the running app and get what changed on the screen. Name it by its text, by its accessible label, or by its number from rnkit_look.",
        required: &["on"],
        optional: &["target", "picture"],
        acts: true,
    },
    Tool {
        name: "rnkit_type",
        about: "Replace the text of a field in the running app and get what changed. Name the field by its number from rnkit_look, its label or its text.",
        required: &["into", "text"],
        optional: &["target", "picture"],
        acts: true,
    },
    Tool {
        name: "rnkit_set",
        about: "Move a switch or checkbox (0 or 1), a slider, a select (the index), a date picker or a time picker (minutes) of the running app and get what changed.",
        required: &["on", "value"],
        optional: &["target", "picture"],
        acts: true,
    },
    Tool {
        name: "rnkit_network",
        about: "Read the last 32 instrumented HTTP, WebSocket and gRPC events. Includes result, time and sizes. No URLs, headers or payloads. Empty means no recent recorded events.",
        required: &[],
        optional: &["target"],
        acts: false,
    },
    Tool {
        name: "rnkit_logs",
        about: "Read what the app printed, its panics, and whether the last save reached the app. Use it when the screen did not change as you expected.",
        required: &[],
        optional: &["target", "lines"],
        acts: false,
    },
    Tool {
        name: "rnkit_notes",
        about: "Read what a person marked on the screen in DevTools: the view, its code and what should change. Do these first when a person says \"see my notes\".",
        required: &[],
        optional: &["target"],
        acts: false,
    },
    Tool {
        name: "rnkit_api",
        about: "Find the real signature, file and examples of a function, method or type of Rust Native Kit. Use it before you write a name that you are not sure about. Set scope to native for UIKit, Android, WinUI or web APIs.",
        required: &["query"],
        optional: &["target", "scope", "limit", "offset", "simulator"],
        acts: false,
    },
    Tool {
        name: "rnkit_context",
        about: "Read the platforms of this app, its kit version and its source files.",
        required: &[],
        optional: &["target"],
        acts: false,
    },
];
fn schema(field: &str) -> Value {
    match field {
        "target" => {
            json!({"type":"string","enum":["ios","android","macos","windows","web"],"description":"Only needed if several apps run"})
        }
        "picture" => {
            json!({"type":"boolean","description":"Include a picture of the screen. rnkit_look does by default, the others do not"})
        }
        "all" => {
            json!({"type":"boolean","description":"Also list rows and columns that only hold one view"})
        }
        "on" | "into" => json!({"type":"string","minLength":1,"maxLength":200}),
        "text" => json!({"type":"string","maxLength":2000}),
        "value" => json!({"type":"integer","minimum":0,"maximum":65535}),
        "lines" => json!({"type":"integer","minimum":1,"maximum":500}),
        "query" => json!({"type":"string","minLength":1,"maxLength":160}),
        "scope" => json!({"type":"string","enum":["common","native"]}),
        "simulator" => json!({"type":"boolean"}),
        "offset" => json!({"type":"integer","minimum":0,"maximum":rnkit_api::MAX_OFFSET}),
        _ => json!({"type":"integer","minimum":1,"maximum":10}),
    }
}
pub(super) fn list() -> Value {
    let tools: Vec<_> = TOOLS
        .iter()
        .map(|tool| {
            let props: Map<_, _> = tool
                .required
                .iter()
                .chain(tool.optional)
                .map(|field| ((*field).to_owned(), schema(field)))
                .collect();
            json!({
                "name":tool.name,"description":tool.about,
                "inputSchema":{"type":"object","properties":props,"required":tool.required,"additionalProperties":false},
                "annotations":{"readOnlyHint":!tool.acts,"destructiveHint":false,"idempotentHint":!tool.acts,"openWorldHint":false}
            })
        })
        .collect();
    json!({"tools":tools})
}

pub(super) struct Local {
    pub manifest: PathBuf,
    /// Chosen when the server started. A call can name another one.
    pub target: Option<Target>,
    pub catalog: std::cell::OnceCell<Catalog>,
}
/// `None` for arguments that do not fit the schema.
fn checked<'a>(tool: &Tool, args: &'a Value) -> Option<&'a Map<String, Value>> {
    let object = args.as_object()?;
    let known = |key: &str| tool.required.contains(&key) || tool.optional.contains(&key);
    if tool.required.iter().any(|key| !object.contains_key(*key)) {
        return None;
    }
    for (key, value) in object {
        let rule = schema(key);
        let fits = match rule["type"].as_str()? {
            "boolean" => value.is_boolean(),
            "integer" => value.as_u64().is_some_and(|n| {
                n >= rule["minimum"].as_u64().unwrap_or(0)
                    && n <= rule["maximum"].as_u64().unwrap_or(u64::MAX)
            }),
            _ => value.as_str().is_some_and(|text| {
                let size = text.chars().count() as u64;
                size >= rule["minLength"].as_u64().unwrap_or(0)
                    && size <= rule["maxLength"].as_u64().unwrap_or(u64::MAX)
                    && rule["enum"]
                        .as_array()
                        .is_none_or(|all| all.iter().any(|v| v == text))
            }),
        };
        if !known(key) || !fits {
            return None;
        }
    }
    Some(object)
}
fn said(text: &str) -> Value {
    json!({"isError":false,"content":[{"type":"text","text":text}]})
}
fn failed(text: &str) -> Value {
    json!({"isError":true,"content":[{"type":"text","text":text}]})
}

impl Local {
    fn search(&self, args: &Map<String, Value>, target: Option<Target>) -> Option<Value> {
        let number = |key: &str, default| {
            args.get(key)
                .and_then(Value::as_u64)
                .map_or(default, |n| n as usize)
        };
        let native = args.get("scope").is_some_and(|scope| scope == "native");
        let search = Search {
            scope: if native { Scope::Native } else { Scope::Common },
            simulator: args.get("simulator").is_some_and(|v| v == true),
            limit: number("limit", 6),
            offset: number("offset", 0),
            ..Search::new(args["query"].as_str()?, target.map(|target| target.name()))
        };
        search.validate().ok()?;
        let found = crate::api::lookup(
            self.catalog.get_or_init(Catalog::installed),
            search,
            &self.manifest,
        );
        Some(match found {
            Ok(data) => structured(data),
            Err(_) => failed("API_UNAVAILABLE"),
        })
    }
    fn reply(&self, tool: &Tool, args: &Value) -> Option<Value> {
        let args = checked(tool, args)?;
        let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default();
        let target = match args.get("target") {
            Some(name) => Some(name.as_str()?.parse::<Target>().ok()?),
            None => self.target,
        };
        match tool.name {
            "rnkit_api" => return self.search(args, target),
            "rnkit_context" => {
                return Some(match rnkit_build::context(&self.manifest, target) {
                    Ok(data) => structured(data),
                    Err(_) => failed("PROJECT_UNAVAILABLE"),
                });
            }
            _ => {}
        }
        let picture = args
            .get("picture")
            .map_or(tool.name == "rnkit_look", |v| v == true);
        let run = || -> anyhow::Result<Value> {
            Ok(match tool.name {
                "rnkit_logs" => {
                    let lines = args.get("lines").and_then(Value::as_u64).unwrap_or(60);
                    said(&agent::logs(&self.manifest, target, lines as usize)?)
                }
                "rnkit_notes" => said(&agent::notes(&self.manifest, target)?),
                name => {
                    let mut app = App::open(&self.manifest, target)?;
                    let mut reply = said(&match name {
                        "rnkit_network" => app.network()?,
                        "rnkit_press" => app.press(text("on"))?,
                        "rnkit_type" => app.enter(text("into"), text("text"))?,
                        "rnkit_set" => {
                            let value = args["value"].as_u64().unwrap_or_default();
                            app.set(text("on"), value as u16)?
                        }
                        _ => app.outline(args.get("all").is_some_and(|v| v == true))?,
                    });
                    if picture {
                        let content = reply["content"].as_array_mut().expect("content");
                        match app.picture() {
                            Ok((format, data)) => content.insert(
                                0,
                                json!({"type":"image","mimeType":format!("image/{format}"),"data":data}),
                            ),
                            Err(error) => {
                                content.push(json!({"type":"text","text":format!("No picture: {error}")}))
                            }
                        }
                    }
                    reply
                }
            })
        };
        Some(run().unwrap_or_else(|error| failed(&error.to_string())))
    }
}
fn structured(data: Value) -> Value {
    let text = data.to_string();
    if text.len() > 28 * 1024 {
        return failed("RESPONSE_TOO_LARGE");
    }
    json!({"isError":false,"content":[{"type":"text","text":text}],"structuredContent":data})
}
pub(super) fn request(params: &Value, local: Option<&Local>) -> Option<Value> {
    let name = params.get("name")?.as_str()?;
    let tool = TOOLS.iter().find(|tool| tool.name == name)?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    local?.reply(tool, &args)
}
