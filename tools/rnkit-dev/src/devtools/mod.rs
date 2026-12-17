//! The browser has a separate, temporary capability. It never sees the
//! developer session file, filesystem paths, or the transport key.
use crate::{Inspector, desktop};
use anyhow::{Context, Result, ensure};
use rnkit_build::Target;
use rnkit_inspect_protocol::{Call, REQUEST_LIMIT, Reply};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const INDEX: &str = include_str!("index.html");
const CSS: &str = include_str!("panel.css");
const SCRIPT: &str = include_str!("panel.js");
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'";

fn answer(req: Request, status: u16, content_type: &str, body: &str) {
    let mut response = Response::from_string(body).with_status_code(StatusCode(status));
    for (name, value) in [
        ("Content-Type", content_type),
        ("Content-Security-Policy", POLICY),
        ("Referrer-Policy", "no-referrer"),
        ("X-Content-Type-Options", "nosniff"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        ("Cross-Origin-Opener-Policy", "same-origin"),
        ("Cache-Control", "no-store"),
    ] {
        response.add_header(Header::from_bytes(name, value).expect("static headers"));
    }
    let _ = req.respond(response);
}
fn reject(req: Request, code: u16) {
    answer(req, code, "text/plain;charset=utf-8", "");
}
fn single<'a>(req: &'a Request, key: &'static str) -> Option<&'a str> {
    let mut found = req.headers().iter().filter(|h| h.field.equiv(key));
    let val = found.next()?;
    found.next().is_none().then(|| val.value.as_str())
}
struct Panel {
    host: String,
    origin: String,
    key: String,
    client: Inspector,
    root: PathBuf,
    notes: PathBuf,
}
/// The most that all notes of one session can hold.
const NOTES: usize = 64 * 1024;

/// A Rust file of the app itself. A link or `..` cannot lead out of `src`.
fn source(root: &Path, file: &str) -> Option<String> {
    if !file.starts_with("src/") || !file.ends_with(".rs") {
        return None;
    }
    let inside = root.join("src").canonicalize().ok()?;
    let path = root.join(file).canonicalize().ok()?;
    let small = path.metadata().ok()?.len() <= 2 << 20;
    (path.starts_with(inside) && small)
        .then(|| std::fs::read_to_string(path).ok())
        .flatten()
}
impl Panel {
    /// What the page asks of this process and not of the app.
    fn local(&self, path: &str, body: &[u8]) -> Option<serde_json::Value> {
        let value: serde_json::Value = serde_json::from_slice(body).ok()?;
        match path {
            "/about" => {
                let manifest = std::fs::read_to_string(self.root.join("Cargo.toml")).ok()?;
                let name = manifest
                    .lines()
                    .find_map(|line| line.trim().strip_prefix("name"))?
                    .trim_start_matches([' ', '='])
                    .trim_matches([' ', '"', '\'']);
                Some(serde_json::json!({"name": name}))
            }
            "/source" => {
                let text = source(&self.root, value["file"].as_str()?)?;
                Some(serde_json::json!({"text": text}))
            }
            // An AI assistant reads the notes from here, through `rnkit mcp`.
            "/notes" => {
                let notes = value["notes"].as_array()?;
                let done = if notes.is_empty() {
                    let _ = std::fs::remove_file(&self.notes);
                    Ok(())
                } else {
                    std::fs::write(&self.notes, serde_json::to_vec(notes).ok()?)
                };
                done.ok().map(|()| serde_json::json!({}))
            }
            _ => None,
        }
    }
    fn serve(&self, mut req: Request) {
        if single(&req, "Host") != Some(self.host.as_str()) {
            return reject(req, 403);
        }
        if req.method() == &Method::Get {
            let (kind, body) = match req.url() {
                "/" => ("text/html;charset=utf-8", INDEX),
                "/panel.js" => ("text/javascript;charset=utf-8", SCRIPT),
                "/app.js" => ("text/javascript;charset=utf-8", include_str!("app.js")),
                "/panel.css" => ("text/css;charset=utf-8", CSS),
                "/favicon.ico" => return reject(req, 204),
                _ => return reject(req, 404),
            };
            return answer(req, 200, kind, body);
        }
        let path = req.url().to_owned();
        let local = matches!(path.as_str(), "/about" | "/source" | "/notes");
        if req.method() != &Method::Post || !(local || path == "/rpc") {
            return reject(req, 405);
        }
        let limit = if path == "/notes" {
            NOTES
        } else {
            REQUEST_LIMIT
        };
        if single(&req, "Origin") != Some(self.origin.as_str())
            || single(&req, "X-Rnkit-Panel") != Some(self.key.as_str())
            || single(&req, "Content-Type") != Some("application/json")
        {
            return reject(req, 403);
        }
        let Some(size) = req.body_length().filter(|n| *n > 0 && *n <= limit) else {
            return reject(req, 413);
        };
        let mut body = vec![0; size];
        if req.as_reader().read_exact(&mut body).is_err() {
            return reject(req, 400);
        }
        if local {
            return match self.local(&path, &body) {
                Some(value) => answer(req, 200, "application/json", &value.to_string()),
                None => reject(req, 404),
            };
        }
        let reply = match Call::decode(&body) {
            Ok(call) => match self.client.request(&call) {
                Ok(value) => value,
                Err(_) => return reject(req, 503),
            },
            Err(error) => Reply::failed(None, error),
        };
        answer(req, 200, "application/json", &reply.encode());
    }
}

/// The offline UI of one local developer session. No static asset contains
/// a credential. The page removes the fragment before it sends the first RPC.
pub(super) struct Served {
    pub url: String,
    server: Arc<Server>,
    panel: Arc<Panel>,
}
impl Served {
    pub fn start(manifest: &Path, target: Target, port: u16) -> Result<Self> {
        let client = Inspector::connect(manifest, target)?;
        let server = Server::http(("127.0.0.1", port))
            .map_err(|e| anyhow::anyhow!("cannot start DevTools: {e}"))?;
        let addr = server
            .server_addr()
            .to_ip()
            .context("No loopback listener")?;
        ensure!(addr.ip().is_loopback(), "invalid listener");
        let origin = format!("http://{addr}");
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).map_err(|_| anyhow::anyhow!("generating panel key"))?;
        let key: String = secret.iter().map(|b| format!("{b:02x}")).collect();
        let url = format!("{origin}/#{key}");
        let panel = Arc::new(Panel {
            host: addr.to_string(),
            origin,
            key,
            client,
            notes: crate::session_file(manifest, target, "notes.json")?,
            root: manifest
                .canonicalize()?
                .parent()
                .context("project root")?
                .to_owned(),
        });
        // Reserve a second reader for assets and disconnects during a slow probe.
        let server = Arc::new(server);
        for i in 0..2 {
            let server = server.clone();
            let panel = panel.clone();
            std::thread::Builder::new()
                .name(format!("rnkit-panel-{i}"))
                .spawn(move || {
                    while let Ok(req) = server.recv() {
                        panel.serve(req);
                    }
                })?;
        }
        Ok(Self { url, server, panel })
    }
    /// Print the address when no browser can open it.
    pub fn show(&self, target: Target, no_open: bool) {
        if no_open || desktop::open_url(&self.url).is_err() {
            println!("DevTools {}", self.url);
        } else {
            println!("Opened DevTools for {}", target.name());
        }
    }
}
impl Drop for Served {
    fn drop(&mut self) {
        self.server.unblock();
        self.server.unblock();
    }
}

/// Serve the UI from another terminal until that session ends.
pub fn devtools(manifest: &Path, target: Target, port: u16, no_open: bool) -> Result<()> {
    let served = Served::start(manifest, target, port)?;
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = tx.try_send(());
    })
    .context("terminal handler")?;
    served.show(target, no_open);
    loop {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                if served.panel.client.active(manifest, target) => {}
            _ => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::source;
    #[test]
    fn only_rust_files_below_src_can_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src/screens")).unwrap();
        std::fs::write(root.join("src/screens/home.rs"), "fn home() {}").unwrap();
        std::fs::write(root.join("secret.rs"), "key").unwrap();
        std::fs::write(root.join("src/key.txt"), "key").unwrap();
        assert_eq!(
            source(root, "src/screens/home.rs").as_deref(),
            Some("fn home() {}")
        );
        for other in [
            "secret.rs",
            "src/../secret.rs",
            "src/key.txt",
            "/etc/hosts",
            "src/none.rs",
        ] {
            assert_eq!(source(root, other), None, "{other}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("secret.rs"), root.join("src/link.rs")).unwrap();
            assert_eq!(source(root, "src/link.rs"), None);
        }
    }
}
