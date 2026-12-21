//! Stateless, metadata-bearing MCP requests and the initialization-based
//! stdio transport both share the same tools.
use super::{error, tools};
use serde_json::{Value, json};

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];
const VERSIONS: [&str; 4] = [MODERN, LEGACY[0], LEGACY[1], LEGACY[2]];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPS_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const USAGE: &str = "Rust Native Kit builds native apps in Rust. Read AGENTS.md in the project first. Look up names with rnkit_api and never guess them. While rnkit dev runs, see the app with rnkit_look, use it with rnkit_press, rnkit_type and rnkit_set, and read rnkit_logs when something is off. Check rnkit_network for request and stream outcomes. Look again after each change to a screen.";
fn info() -> Value {
    json!({"name":"rust-native-kit","version":env!("CARGO_PKG_VERSION")})
}
fn success(id: Value, mut data: Value, modern: bool) -> String {
    if modern {
        data["resultType"] = json!("complete");
        data["_meta"] = json!({"io.modelcontextprotocol/serverInfo":info()});
    }
    json!({"jsonrpc":"2.0","id":id,"result":data}).to_string()
}

#[derive(Default)]
pub(super) struct Server {
    legacy: Option<&'static str>,
    initialized: bool,
    local: Option<tools::Local>,
}
impl Server {
    pub(super) fn for_project(
        manifest: std::path::PathBuf,
        target: Option<rnkit_build::Target>,
    ) -> Self {
        Self {
            local: Some(tools::Local {
                manifest,
                target,
                catalog: Default::default(),
            }),
            ..Self::default()
        }
    }
    pub fn handle(&mut self, line: &[u8]) -> Option<String> {
        let Ok(frame) = serde_json::from_slice::<Value>(line) else {
            return Some(error(Value::Null, -32700, "Parse error").to_string());
        };
        let id = frame["id"].clone();
        let Some(method) = frame["method"]
            .as_str()
            .filter(|_| frame["jsonrpc"] == "2.0")
        else {
            return Some(error(Value::Null, -32600, "Invalid request").to_string());
        };
        if frame.get("id").is_none() {
            if method == "notifications/initialized" && self.legacy.is_some() {
                self.initialized = true;
            }
            return None;
        }
        if !id.is_string() && !id.is_i64() && !id.is_u64() {
            return Some(error(Value::Null, -32600, "Invalid request").to_string());
        }
        let params = frame["params"].clone();
        let invalid = || Some(error(id.clone(), -32602, "Invalid params").to_string());
        if frame.get("params").is_some() && !params.is_object() {
            return invalid();
        }
        let metadata = &params["_meta"];
        let modern = metadata.get(VERSION_KEY).is_some();
        if modern {
            let Some(version) = metadata[VERSION_KEY].as_str() else {
                return invalid();
            };
            if version != MODERN {
                let mut response = error(id, -32022, "Unsupported protocol version");
                response["error"]["data"] = json!({"supported":VERSIONS,"requested":version});
                return Some(response.to_string());
            }
            if !metadata[CAPS_KEY].is_object() {
                return invalid();
            }
        } else if method == "initialize" {
            if self.legacy.is_some() {
                return Some(error(id, -32600, "Already initialized").to_string());
            }
            let Some(version) = params["protocolVersion"].as_str() else {
                return invalid();
            };
            let selected = LEGACY
                .iter()
                .copied()
                .find(|v| *v == version)
                .unwrap_or(LEGACY[0]);
            self.legacy = Some(selected);
            return Some(success(
                id,
                json!({
                    "protocolVersion":selected,"capabilities":{"tools":{}},"serverInfo":info(),"instructions":USAGE
                }),
                false,
            ));
        } else if method != "ping" && !self.initialized {
            return Some(error(id, -32002, "Initialize the stdio connection first").to_string());
        }
        let mut result = match method {
            "server/discover" if modern => json!({
                "supportedVersions":VERSIONS,"capabilities":{"tools":{}},"instructions":USAGE
            }),
            "ping" => json!({}),
            "tools/list" if params.get("cursor").is_none() => tools::list(),
            "tools/list" => return invalid(),
            "tools/call" => {
                let Some(mut result) = tools::request(&params, self.local.as_ref()) else {
                    return invalid();
                };
                if !modern && self.legacy == Some("2025-03-26") {
                    result
                        .as_object_mut()
                        .expect("tool response")
                        .remove("structuredContent");
                }
                result
            }
            _ => return Some(error(id, -32601, "Method not found").to_string()),
        };
        if modern && matches!(method, "server/discover" | "tools/list") {
            result["ttlMs"] = json!(60_000);
            result["cacheScope"] = json!("private");
        }
        Some(success(id, result, modern))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(server: &mut Server, method: &str, params: Value) -> Value {
        let frame = json!({"jsonrpc":"2.0","id":"hello","method":method,"params":params});
        let result = server.handle(frame.to_string().as_bytes()).unwrap();
        serde_json::from_str(&result).unwrap()
    }
    fn modern() -> Value {
        json!({"_meta":{(VERSION_KEY):MODERN,(CAPS_KEY):{}}})
    }
    #[test]
    fn discover_needs_no_previous_handshake_and_rejects_an_unknown_version() {
        let mut server = Server::default();
        let reply = request(&mut server, "server/discover", modern());
        assert_eq!(reply["result"]["resultType"], "complete");
        assert!(reply["result"]["capabilities"]["tools"].is_object());
        assert_eq!(reply["result"]["supportedVersions"][0], MODERN);
        let mut args = modern();
        args["_meta"][VERSION_KEY] = json!("2099-01-01");
        assert_eq!(
            request(&mut server, "tools/list", args)["error"]["code"],
            -32022
        );
        assert_eq!(
            request(&mut server, "tools/list", json!({}))["error"]["code"],
            -32002
        );
    }
    #[test]
    fn legacy_handshake_lists_the_tools_and_rejects_wrong_arguments() {
        let mut server = Server::for_project("Cargo.toml".into(), None);
        let reply = request(
            &mut server,
            "initialize",
            json!({"protocolVersion":LEGACY[1]}),
        );
        assert_eq!(reply["result"]["protocolVersion"], LEGACY[1]);
        assert!(
            server
                .handle(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .is_none()
        );
        let tools = request(&mut server, "tools/list", json!({}));
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 9);
        for tool in tools["result"]["tools"].as_array().unwrap() {
            let acts = ["rnkit_press", "rnkit_type", "rnkit_set"]
                .contains(&tool["name"].as_str().unwrap());
            assert_eq!(tool["annotations"]["readOnlyHint"], !acts);
        }
        for args in [
            json!({"name":"profile.start","arguments":{}}),
            json!({"name":"rnkit_press","arguments":{}}),
            json!({"name":"rnkit_press","arguments":{"on":""}}),
            json!({"name":"rnkit_press","arguments":{"on":3}}),
            json!({"name":"rnkit_set","arguments":{"on":"Volume","value":-1}}),
            json!({"name":"rnkit_look","arguments":{"target":"tv"}}),
            json!({"name":"rnkit_look","arguments":{"path":"other"}}),
        ] {
            assert_eq!(
                request(&mut server, "tools/call", args)["error"]["code"],
                -32602
            );
        }
    }
    #[test]
    fn context_and_api_are_target_bound_and_work_without_a_host() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            "[package]\nname='reader'\n[package.metadata.rnkit]\ntargets=['web','ios']\n",
        )
        .unwrap();
        let mut server = Server::for_project(manifest, Some(rnkit_build::Target::Web));
        let mut call = |name: &str, args: Value| {
            let mut params = modern();
            params["name"] = json!(name);
            params["arguments"] = args;
            request(&mut server, "tools/call", params)
        };
        let view = call("rnkit_context", json!({}));
        assert_eq!(
            view["result"]["structuredContent"]["hosts"][0]["target"],
            "web"
        );
        assert!(!view.to_string().contains(dir.path().to_str().unwrap()));
        let api = call("rnkit_api", json!({"query":"button","limit":1}));
        assert_eq!(
            api["result"]["structuredContent"]["results"][0]["name"],
            "button"
        );
        assert_eq!(
            api["result"]["structuredContent"]["lock"]["status"],
            "unknown"
        );
        std::fs::write(
            dir.path().join("Cargo.lock"),
            "[[package]]\nname='rust-native-kit'\nversion='99.0.0'\n",
        )
        .unwrap();
        let changed = call("rnkit_api", json!({"query":"button","limit":1}));
        assert_eq!(
            changed["result"]["structuredContent"]["lock"]["status"],
            "mismatch"
        );
        let miss = call("rnkit_api", json!({"query":"Button.on_perss"}));
        let spelling = &miss["result"]["structuredContent"];
        assert_eq!(spelling["total"], 0);
        assert_eq!(spelling["suggestions"][0]["name"], "Button::on_press");
        for (name, args) in [
            ("rnkit_context", json!({"path":"other"})),
            ("rnkit_api", json!({"query":"button","target":"tv"})),
            ("rnkit_api", json!({"query":"button","limit":11})),
            ("rnkit_api", json!({"query":"button","simulator":true})),
            ("rnkit_api", json!({"query":"button","kitPath":"elsewhere"})),
            ("rnkit_api", json!({"query":"button","scope":"run"})),
        ] {
            assert_eq!(call(name, args)["error"]["code"], -32602);
        }
    }
    #[test]
    fn without_a_running_app_a_tool_says_how_to_start_one() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            "[package]\nname='reader'\n[package.metadata.rnkit]\ntargets=['web']\n[package.metadata.rnkit.app]\ndisplay_name='Reader'\n",
        )
        .unwrap();
        let mut server = Server::for_project(manifest, None);
        for name in ["rnkit_look", "rnkit_logs", "rnkit_network", "rnkit_notes"] {
            let mut params = modern();
            params["name"] = json!(name);
            let reply = request(&mut server, "tools/call", params);
            let text = reply["result"]["content"][0]["text"].as_str().unwrap();
            assert!(text.contains("rnkit dev"), "{name}: {text}");
            assert!(!text.contains(dir.path().to_str().unwrap()));
        }
    }
}
