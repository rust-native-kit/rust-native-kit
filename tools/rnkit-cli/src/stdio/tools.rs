use rnkit_api::{Catalog, Scope, Search};
use rnkit_build::Target;
use rnkit_inspect_protocol::{Call, PAGE, Params, Reply, Report};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Deliberate allowlist. Adding an inspector method does not grant it to AI.
struct Tool {
    name: &'static str,
    method: &'static str,
    about: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
}
const TOOLS: &[Tool] = &[
    Tool {
        name: "rnkit_session",
        method: "session.open",
        about: "Read the active RNKit run ID, build ID and platform. Start here after a build changes.",
        required: &[],
        optional: &[],
    },
    Tool {
        name: "rnkit_windows",
        method: "window.list",
        about: "List RNKit windows, control totals, revisions and subscription counts.",
        required: &["run"],
        optional: &["after", "limit"],
    },
    Tool {
        name: "rnkit_tree",
        method: "tree.snapshot",
        about: "Read a page of mounted components and native controls. Use next as after and keep the revision to continue.",
        required: &["run", "window"],
        optional: &["revision", "after", "limit"],
    },
    Tool {
        name: "rnkit_view",
        method: "view.inspect",
        about: "Read one instance and its owner, native class and source locations. Does not read displayed values.",
        required: &["run", "window", "view"],
        optional: &[],
    },
    Tool {
        name: "rnkit_dependencies",
        method: "state.dependencies",
        about: "Read subscribed properties, state IDs and declaration locations for one view.",
        required: &["run", "window", "view"],
        optional: &[],
    },
    Tool {
        name: "rnkit_trace",
        method: "trace.since",
        about: "Read existing trace events since a cursor. Check gap and dropped before drawing conclusions. The developer controls recording.",
        required: &["run"],
        optional: &["after", "limit"],
    },
    Tool {
        name: "rnkit_context",
        method: "project.context",
        about: "Read app targets, locked SDK versions and relative project paths for the configured host. Does not run Cargo.",
        required: &[],
        optional: &[],
    },
    Tool {
        name: "rnkit_api",
        method: "project.api",
        about: "Find declarations and examples for the configured target. Defaults to the common Rust API. Check lock.status for version differences. A binding match does not imply runtime verification.",
        required: &["query"],
        optional: &["scope", "limit", "offset", "simulator"],
    },
];
fn schema(field: &str, local: bool) -> Value {
    match field {
        "query" => json!({"type":"string","minLength":1,"maxLength":160}),
        "scope" => json!({"type":"string","enum":["common","native"]}),
        "simulator" => json!({"type":"boolean"}),
        "offset" => json!({"type":"integer","minimum":0,"maximum":rnkit_api::MAX_OFFSET}),
        "limit" if local => json!({"type":"integer","minimum":1,"maximum":10}),
        "run" => {
            json!({"type":"string","minLength":1,"maxLength":80,"description":"ID from rnkit_session"})
        }
        "limit" => json!({"type":"integer","minimum":1,"maximum":PAGE}),
        "after" | "revision" => json!({"type":"integer","minimum":0}),
        _ => json!({"type":"integer","minimum":1}),
    }
}
pub(super) fn list() -> Value {
    let mut tools = vec![];
    for tool in TOOLS {
        let mut props = json!({});
        for k in tool.required.iter().chain(tool.optional) {
            props[*k] = schema(k, tool.method.starts_with("project."));
        }
        tools.push(json!({
            "name":tool.name,"description":tool.about,
            "inputSchema":{"type":"object","properties":props,"required":tool.required,"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}
        }));
    }
    json!({"tools":tools})
}

pub(super) struct Local {
    pub manifest: PathBuf,
    pub target: Target,
    pub catalog: std::cell::OnceCell<Catalog>,
}
impl Local {
    fn reply(&self, method: &str, args: &Value) -> Option<Value> {
        let data = match method {
            "project.context" => rnkit_build::context(&self.manifest, Some(self.target)),
            "project.api" => {
                let query = args["query"].as_str()?;
                let number = |key: &str, default| match args.get(key) {
                    Some(v) => usize::try_from(v.as_u64()?).ok(),
                    None => Some(default),
                };
                let search = Search {
                    scope: match args.get("scope") {
                        None => Scope::Common,
                        Some(v) if v == "common" => Scope::Common,
                        Some(v) if v == "native" => Scope::Native,
                        _ => return None,
                    },
                    simulator: match args.get("simulator") {
                        Some(v) => v.as_bool()?,
                        None => false,
                    },
                    limit: number("limit", 6)?,
                    offset: number("offset", 0)?,
                    ..Search::new(query, Some(self.target.name()))
                };
                if search.limit > 10 || search.validate().is_err() {
                    return None;
                }
                crate::api::lookup(
                    self.catalog.get_or_init(Catalog::installed),
                    search,
                    &self.manifest,
                )
            }
            _ => return None,
        };
        let fail = |code: &str| json!({"isError":true,"content":[{"type":"text","text":code}]});
        let Ok(data) = data else {
            return Some(fail(if method == "project.api" {
                "API_UNAVAILABLE"
            } else {
                "PROJECT_UNAVAILABLE"
            }));
        };
        let text = data.to_string();
        if text.len() > 28 * 1024 {
            return Some(fail("RESPONSE_TOO_LARGE"));
        }
        Some(
            json!({"isError":false,"content":[{"type":"text","text":text}],"structuredContent":data}),
        )
    }
}
pub(super) fn request(
    params: &Value,
    sequence: u64,
    local: Option<&Local>,
    invoke: impl FnOnce(&Call) -> Reply,
) -> Option<Value> {
    let name = params.get("name")?.as_str()?;
    let tool = TOOLS.iter().find(|t| t.name == name)?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let object = args.as_object()?;
    if tool.required.iter().any(|k| !object.contains_key(*k))
        || object.iter().any(|(k, v)| {
            v.is_null()
                || !(tool.required.contains(&k.as_str()) || tool.optional.contains(&k.as_str()))
        })
    {
        return None;
    }
    if tool.method.starts_with("project.") {
        return local?.reply(tool.method, &args);
    }
    let params = serde_json::from_value::<Params>(args).ok()?;
    if params.window == Some(0) || params.view == Some(0) {
        return None;
    }
    let call = Call::new(sequence, tool.method, params);
    call.validate().ok()?;
    Some(result(invoke(&call)))
}
pub(super) fn result(reply: Reply) -> Value {
    if let Some(mut report) = reply.result {
        if let Report::Session { methods, .. } = &mut report {
            methods.retain(|m| TOOLS.iter().any(|t| t.method == m));
        }
        return json!({
            "content":[{"type":"text","text":serde_json::to_string(&report).expect("serializable inspector report")}],
            "structuredContent":report,
            "isError":false
        });
    }
    // Surface a stable error identifier, never a path or transport error.
    let message = reply.error.map_or("HOST_UNAVAILABLE", |f| match f.code {
        -32001 => "STALE_RUN",
        -32002 => "STALE_WINDOW",
        -32003 => "STALE_VIEW",
        -32004 => "STALE_SNAPSHOT",
        -32006 => "RESPONSE_TOO_LARGE",
        -32008 => "INVALID_CURSOR",
        -32010 => "HOST_BUSY",
        -32011 => "NO_ACTIVE_BUILD",
        _ => "HOST_UNAVAILABLE",
    });
    json!({"isError":true,"content":[{"type":"text","text":message}]})
}
