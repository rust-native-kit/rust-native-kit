//! Stateless, metadata-bearing MCP requests and the initialization-based
//! stdio transport both share the same read-only tool registry.
use super::{error, tools};
use rnkit_inspect_protocol::{Call, Reply};
use serde_json::{Value, json};

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];
const VERSIONS: [&str; 4] = [MODERN, LEGACY[0], LEGACY[1], LEGACY[2]];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPS_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const USAGE: &str = "Use rnkit_context and rnkit_api locally. For a running RNKit development host call rnkit_session first. Data contains structural metadata only. Request recording in the developer UI.";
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
    sequence: u64,
    local: Option<tools::Local>,
}
impl Server {
    pub(super) fn for_project(manifest: std::path::PathBuf, target: rnkit_build::Target) -> Self {
        Self {
            local: Some(tools::Local {
                manifest,
                target,
                catalog: Default::default(),
            }),
            ..Self::default()
        }
    }
    pub fn handle(&mut self, line: &[u8], invoke: impl FnOnce(&Call) -> Reply) -> Option<String> {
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
                self.sequence += 1;
                let Some(mut result) =
                    tools::request(&params, self.sequence, self.local.as_ref(), invoke)
                else {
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
    use rnkit_inspect_protocol::{METHODS, Report, VERSION};
    fn request(server: &mut Server, method: &str, params: Value) -> Value {
        let frame = json!({"jsonrpc":"2.0","id":"hello","method":method,"params":params});
        let result = server
            .handle(frame.to_string().as_bytes(), |_| {
                panic!("must not call app")
            })
            .unwrap();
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
    fn legacy_handshake_and_read_only_registry() {
        let mut server = Server::default();
        let reply = request(
            &mut server,
            "initialize",
            json!({"protocolVersion":LEGACY[1]}),
        );
        assert_eq!(reply["result"]["protocolVersion"], LEGACY[1]);
        assert!(
            server
                .handle(
                    br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
                    |_| unreachable!()
                )
                .is_none()
        );
        let tools = request(&mut server, "tools/list", json!({}));
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 8);
        assert!(!tools.to_string().contains("profile.start"));
        for args in [
            json!({"name":"profile.start","arguments":{"run":"a"}}),
            json!({"name":"rnkit_trace","arguments":{"run":"a","duration_ms":1}}),
            json!({"name":"rnkit_session","arguments":{"path":"other"}}),
            json!({"name":"rnkit_view","arguments":{"window":1,"view":2}}),
            json!({"name":"rnkit_tree","arguments":{"run":"a","window":1,"after":2}}),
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
        let mut server = Server::for_project(manifest, rnkit_build::Target::Web);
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
            ("rnkit_api", json!({"query":"button","target":"ios"})),
            ("rnkit_api", json!({"query":"button","limit":11})),
            ("rnkit_api", json!({"query":"button","simulator":true})),
            ("rnkit_api", json!({"query":"button","kitPath":"elsewhere"})),
            ("rnkit_api", json!({"query":"button","scope":"run"})),
        ] {
            assert_eq!(call(name, args)["error"]["code"], -32602);
        }
    }
    #[test]
    fn session_metadata_includes_only_exposed_methods() {
        let mut params = modern();
        params["name"] = json!("rnkit_session");
        let input = json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":params});
        let out = Server::default()
            .handle(input.to_string().as_bytes(), |call| {
                assert_eq!(call.method, "session.open");
                call.answer(Ok(Report::Session {
                    version: VERSION,
                    run: "a".into(),
                    build: "b".into(),
                    platform: "web".into(),
                    methods: METHODS.iter().map(|s| s.to_string()).collect(),
                }))
            })
            .unwrap();
        assert!(!out.contains("profile."));
        let data: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            data["result"]["structuredContent"]["methods"]
                .as_array()
                .unwrap()
                .len(),
            6
        );
    }
}
