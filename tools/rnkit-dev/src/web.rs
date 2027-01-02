//! Serve only a completed web build on loopback. Source files and Cargo
//! metadata are never reachable through this listener.
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::HashMap,
    fs,
    io::{Cursor, Read},
    path::Path,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use rnkit_inspect_protocol::{Answer, Probe, REPLY_LIMIT};

type File = (&'static str, Arc<[u8]>);
type Files = HashMap<String, File>;
struct Site {
    pending: Option<Box<Pending>>,
    files: Files,
    fallback: File,
    generation: u64,
    revision: u64,
    build: Option<String>,
    module: Option<(u64, String)>,
    patch: Option<String>,
    failed: bool,
    dev: bool,
}
const CHANGES: &str = "/__rnkit/changes?since=";
const JS: &str = "/__rnkit/follow.js";
const JS_TYPE: &str = "text/javascript;charset=utf-8";
const MAX_WAITERS: usize = 32;
const HEARTBEAT: Duration = Duration::from_secs(20);

fn mime(path: &Path) -> Option<&'static str> {
    Some(match path.extension()?.to_str()? {
        "html" => "text/html;charset=utf-8",
        "js" | "mjs" => JS_TYPE,
        "wasm" => "application/wasm",
        "css" => "text/css;charset=utf-8",
        "webmanifest" => "application/manifest+json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "gif" => "image/gif",
        "avif" => "image/avif",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        _ => return None,
    })
}
fn assets(files: &mut Files, dir: &Path, prefix: &str) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let name = entry.file_name();
        let name = name.to_str().context("web asset name is not UTF-8")?;
        if name.starts_with('.') || kind.is_symlink() {
            continue;
        }
        let url = format!("{prefix}/{name}");
        if kind.is_dir() {
            assets(files, &entry.path(), &url)?;
        } else if kind.is_file()
            && let Some(content_type) = mime(&entry.path())
        {
            files.insert(url, (content_type, fs::read(entry.path())?.into()));
        }
    }
    Ok(())
}
// Only fall back for document navigations. A missing asset or tooling
// request must not receive HTML with status 200.
fn page_request(request: &Request, path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("/__rnkit/")
        && !path.starts_with("/pkg/")
        && !path.starts_with("/assets/")
        && !path.contains(['.', '\\'])
        && !path.contains("//")
        && request.headers().iter().any(|h| {
            h.field.equiv("Accept")
                && h.value.as_str().split(',').any(|kind| {
                    kind.split(';')
                        .next()
                        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/html"))
                })
        })
}

fn page_fallback(index: &File) -> Result<File> {
    let (kind, bytes) = index;
    let html = std::str::from_utf8(bytes)?;
    if html.contains("<base ") {
        return Ok((*kind, bytes.clone()));
    }
    // The preview always serves the app from /. Keep relative scripts,
    // styles and assets working on direct loads of e.g. /diary/42.
    let html = html.replacen("<head>", r#"<head><base href="/">"#, 1);
    Ok((*kind, html.into_bytes().into()))
}

impl Site {
    fn load(root: &Path, generation: u64, dev: bool) -> Result<Self> {
        let mut files = HashMap::new();
        assets(&mut files, root, "")?;
        for key in ["/index.html", "/pkg/app.js", "/pkg/app_bg.wasm"] {
            ensure!(files.contains_key(key), "missing web host asset {key}");
        }
        if dev {
            let (_, index) = files.get_mut("/index.html").unwrap();
            let html = std::str::from_utf8(index)?;
            let script =
                format!(r#"<script defer src="{JS}" data-generation="{generation}"></script>"#);
            let augmented = if html.contains("</head>") {
                html.replacen("</head>", &format!("{script}</head>"), 1)
            } else {
                format!("{html}\n{script}")
            };
            *index = augmented.into_bytes().into();
            files.insert(
                JS.into(),
                (
                    JS_TYPE,
                    Arc::from(
                        concat!(include_str!("picture.js"), include_str!("follow.js")).as_bytes(),
                    ),
                ),
            );
        }
        Ok(Self {
            pending: None,
            fallback: page_fallback(&files["/index.html"])?,
            files,
            generation,
            revision: 1,
            build: None,
            module: None,
            patch: None,
            failed: false,
            dev,
        })
    }
    fn status(&self, request: Request) {
        // A new tab needs the current module even if its last edit was a
        // tiny property patch. Existing tabs only receive the changed bytes.
        let since = request
            .url()
            .strip_prefix(CHANGES)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let module = self
            .module
            .as_ref()
            .filter(|(rev, _)| *rev > since)
            .map(|(_, body)| body);
        let body =
            serde_json::json!({"module":module,"build":self.build,"generation":self.generation,"revision":self.revision,"patch":self.patch,"failed":self.failed,"probe":self.pending.as_ref().map(|p| &p.body)}).to_string();
        send(request, 200, "application/json", body.into_bytes().into())
    }
    fn serve(
        &mut self,
        request: Request,
        host: &str,
        transfers: &Transfers,
        waiting: &mut Vec<(Instant, Request)>,
    ) {
        // Both names of this computer. Another one is a page elsewhere that
        // points its own name here.
        let named = host.replace("127.0.0.1", "localhost");
        let mut hosts = request.headers().iter().filter(|h| h.field.equiv("Host"));
        let host = match (hosts.next().map(|h| h.value.as_str()), hosts.next()) {
            (Some(given), None) if given == host => host,
            (Some(given), None) if given == named => &named,
            _ => return empty(request, 403),
        };
        if self.dev && request.url() == "/__rnkit/inspection" {
            return self.inspection(request, host);
        }
        if self.dev && request.url() == "/__rnkit/output" {
            return output(request, host);
        }
        if !matches!(request.method(), Method::Get | Method::Head) {
            return empty(request, 405);
        }
        if self.dev
            && let Some(since) = request.url().strip_prefix(CHANGES)
        {
            if since.parse::<u64>().ok() == Some(self.revision) && request.method() == &Method::Get
            {
                if waiting.len() == MAX_WAITERS {
                    let (_, oldest) = waiting.remove(0);
                    empty(oldest, 204);
                }
                waiting.push((Instant::now(), request));
            } else {
                self.status(request);
            }
            return;
        }
        let name = request.url().split('?').next().unwrap_or_default();
        let key = if name == "/" { "/index.html" } else { name };
        // Never join an HTTP path onto the filesystem.
        if let Some(file) = self.files.get(key) {
            transfers.asset(request, file);
        } else if page_request(&request, key) {
            transfers.asset(request, &self.fallback);
        } else {
            empty(request, 404);
        }
    }
}

// The browser starts fetch(wasm) and import(app.js) together. It may stop
// reading the binary until the loader arrives. A blocking write on the
// preview thread would prevent the loader and all future edits from arriving.
#[derive(Default)]
struct Transfers(Arc<()>);

impl Transfers {
    fn asset(&self, request: Request, (kind, bytes): &File) {
        if bytes.len() <= 128 * 1024 || request.method() == &Method::Head {
            send(request, 200, kind, bytes.clone());
            return;
        }
        // Only the preview thread issues transfers. Each writer holds a
        // permit and an immutable reference to this generation's bytes.
        const MAX_TRANSFERS: usize = 16;
        if Arc::strong_count(&self.0) > MAX_TRANSFERS {
            empty(request, 503);
            return;
        }
        let permit = self.0.clone();
        let bytes = bytes.clone();
        let kind = *kind;
        if let Err(error) = thread::Builder::new()
            .name("rnkit-asset".into())
            .spawn(move || {
                let _permit = permit;
                send(request, 200, kind, bytes);
            })
        {
            eprintln!("Local web transfer: {error}");
        }
    }
}

fn empty(request: Request, status: u16) {
    let _ = request.respond(Response::empty(StatusCode(status)));
}
fn send(request: Request, status: u16, kind: &'static str, bytes: Arc<[u8]>) {
    let len = bytes.len();
    let headers = [
        ("Content-Type", kind),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
    ]
    .into_iter()
    .map(|(name, value)| Header::from_bytes(name, value).expect("static headers"))
    .collect();
    let _ = request.respond(Response::new(
        StatusCode(status),
        headers,
        Cursor::new(bytes),
        Some(len),
        None,
    ));
}

struct Pending {
    start: Instant,
    probe: Probe,
    body: String,
    reply: mpsc::SyncSender<Answer>,
    stale: Option<Answer>,
}
/// Only the previewed page may report to the developer session.
fn same_page(request: &Request, host: &str) -> bool {
    let origin = format!("http://{host}");
    let header = |name: &'static str, value: &str| {
        request
            .headers()
            .iter()
            .any(|h| h.field.equiv(name) && h.value.as_str() == value)
    };
    request.method() == &Method::Post
        && header("Origin", &origin)
        && header("Content-Type", "application/json")
}

/// Console text from the page, as a list of entries.
fn output(mut request: Request, host: &str) {
    const LIMIT: usize = 256 * 1024;
    if !same_page(&request, host) {
        return empty(request, 403);
    }
    if request.body_length().is_none_or(|size| size > LIMIT) {
        return empty(request, 413);
    }
    let mut body = Vec::new();
    let read = request
        .as_reader()
        .take(LIMIT as u64)
        .read_to_end(&mut body);
    match (read, serde_json::from_slice::<Vec<String>>(&body)) {
        (Ok(_), Ok(entries)) => {
            entries.iter().for_each(|text| crate::terminal::app(text));
            empty(request, 204);
        }
        _ => empty(request, 400),
    }
}

impl Site {
    fn expire(&mut self) {
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.start.elapsed() > Duration::from_millis(1500))
            && let Some(p) = self.pending.take()
            && let Some(stale) = p.stale
        {
            let _ = p.reply.try_send(stale);
        }
    }
    fn inspection(&mut self, mut request: Request, host: &str) {
        if !same_page(&request, host) {
            return empty(request, 403);
        }
        if request.body_length().is_none_or(|v| v > REPLY_LIMIT) {
            return empty(request, 413);
        }
        let Some(pending) = &mut self.pending else {
            return empty(request, 204);
        };
        let mut body = Vec::new();
        if request
            .as_reader()
            .take(REPLY_LIMIT as u64 + 1)
            .read_to_end(&mut body)
            .is_err()
            || body.len() > REPLY_LIMIT
        {
            return empty(request, 400);
        }
        let Ok(answer) = serde_json::from_slice::<Answer>(&body) else {
            return empty(request, 400);
        };
        if !answer.matches(&pending.probe) {
            return empty(request, 409);
        }
        // Several tabs may follow a preview. Wait for the requested run
        // before returning a stale response from a different tab.
        if answer
            .reply
            .error
            .as_ref()
            .is_some_and(|error| error.code == -32001)
        {
            pending.stale = Some(answer);
        } else if let Some(p) = self.pending.take() {
            let _ = p.reply.try_send(answer);
        }
        empty(request, 204);
    }
}

enum Message {
    Probe(Box<Pending>),
    Replace(Site),
    Patch(String),
    Failed,
    Stop,
}
pub(super) struct Preview {
    pub url: String,
    next: u64,
    listener: Arc<Server>,
    tx: mpsc::Sender<Message>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Preview {
    pub fn start(root: &Path, port: u16, dev: bool) -> Result<Self> {
        let mut site = Site::load(root, 1, dev)?;
        let listener = Server::http(("127.0.0.1", port))
            .map_err(|e| anyhow::anyhow!("cannot start local web server: {e}"))?;
        let listener = Arc::new(listener);
        let wake = listener.clone();
        let host = listener
            .server_addr()
            .to_ip()
            .context("missing TCP listener")?
            .to_string();
        let url = format!("http://{host}/");
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("rnkit-preview".into())
            .spawn(move || {
                let transfers = Transfers::default();
                let mut waiting = Vec::new();
                loop {
                    while let Ok(msg) = rx.try_recv() {
                        let revision = site.revision + 1;
                        match msg {
                            Message::Replace(next) => site = next,
                            Message::Patch(body) => {
                                site.failed = false;
                                if body.starts_with("RNKVM1:") {
                                    site.module = Some((revision, body));
                                    site.patch = None;
                                } else {
                                    site.patch = Some(body);
                                }
                            }
                            Message::Probe(pending) => site.pending = Some(pending),
                            Message::Failed => site.failed = true,
                            Message::Stop => return,
                        }
                        site.revision = revision;
                        for (_, request) in waiting.drain(..) {
                            site.status(request);
                        }
                    }
                    site.expire();
                    while waiting
                        .first()
                        .is_some_and(|(at, _): &(Instant, Request)| at.elapsed() >= HEARTBEAT)
                    {
                        empty(waiting.remove(0).1, 204);
                    }
                    match listener.recv_timeout(Duration::from_millis(120)) {
                        Ok(Some(req)) => site.serve(req, &host, &transfers, &mut waiting),
                        Ok(None) => {}
                        Err(e) => {
                            eprintln!("Local web server: {e}");
                            return;
                        }
                    }
                }
            })?;
        Ok(Self {
            url,
            listener: wake,
            next: 2,
            tx,
            worker: Some(worker),
        })
    }
    pub fn replace(&mut self, root: &Path, build: Option<&str>) -> Result<()> {
        let mut site = Site::load(root, self.next, true)?;
        site.build = build.map(str::to_owned);
        if self.tx.send(Message::Replace(site)).is_err() {
            bail!("local web server stopped");
        }
        self.listener.unblock();
        self.next += 1;
        Ok(())
    }
    pub fn inspect(&self, probe: &Probe) -> Result<Answer> {
        let (reply, rx) = mpsc::sync_channel(1);
        let message = Pending {
            start: Instant::now(),
            probe: probe.clone(),
            body: serde_json::to_string(probe)?,
            reply,
            stale: None,
        };
        ensure!(
            self.tx.send(Message::Probe(Box::new(message))).is_ok(),
            "preview stopped"
        );
        self.listener.unblock();
        rx.recv_timeout(Duration::from_secs(2))
            .context("Open the web preview in a browser before inspecting it")
    }
    pub fn publish(&self, body: String) -> Result<()> {
        ensure!(
            self.tx.send(Message::Patch(body)).is_ok(),
            "local web server stopped"
        );
        self.listener.unblock();
        Ok(())
    }
    pub fn failed(&self) {
        let _ = self.tx.send(Message::Failed);
        self.listener.unblock();
    }
    pub fn healthy(&self) -> bool {
        self.worker.as_ref().is_some_and(|h| !h.is_finished())
    }
}
impl Drop for Preview {
    fn drop(&mut self) {
        let _ = self.tx.send(Message::Stop);
        self.listener.unblock();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, net::TcpStream};

    fn get(site: &Preview, path: &str, accept: &str) -> String {
        let host = site.url.trim_start_matches("http://").trim_end_matches('/');
        let mut stream = TcpStream::connect(host).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept: {accept}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    }

    #[test]
    fn an_unconsumed_module_does_not_block_its_loader_or_dev_updates() {
        // The site starts fetch(wasm) in parallel with import(app.js). A client
        // can wait until the JS arrives before reading the response body.
        let root = tempfile::tempdir().unwrap();
        let p = root.path();
        fs::write(p.join("index.html"), "<head></head>").unwrap();
        fs::create_dir(p.join("pkg")).unwrap();
        fs::write(p.join("pkg/app.js"), "init()").unwrap();
        fs::File::create(p.join("pkg/app_bg.wasm"))
            .unwrap()
            .set_len(12 * 1024 * 1024)
            .unwrap();
        let site = Preview::start(p, 0, true).unwrap();
        let host = site.url.trim_start_matches("http://").trim_end_matches('/');
        let mut held = TcpStream::connect(host).unwrap();
        held.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(
            held,
            "GET /pkg/app_bg.wasm HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut prefix = [0; 32];
        held.read_exact(&mut prefix).unwrap();
        assert!(prefix.starts_with(b"HTTP/1.1 200"));
        // Keep the large response unread until both other requests complete.
        assert!(get(&site, "/pkg/app.js", "*/*").ends_with("init()"));
        assert!(get(&site, "/__rnkit/changes?since=0", "*/*").contains("\"revision\":1"));
        drop(held);
    }

    #[test]
    fn both_names_of_this_computer_open_the_app_and_others_do_not() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("index.html"), "<head></head>Reader").unwrap();
        fs::create_dir(root.path().join("pkg")).unwrap();
        for file in ["pkg/app.js", "pkg/app_bg.wasm"] {
            fs::write(root.path().join(file), "").unwrap();
        }
        let site = Preview::start(root.path(), 0, false).unwrap();
        for (name, code) in [("127.0.0.1", 200), ("localhost", 200), ("example.com", 403)] {
            let host = site.url.trim_start_matches("http://").trim_end_matches('/');
            let port = host.rsplit(':').next().unwrap();
            let mut stream = TcpStream::connect(host).unwrap();
            write!(
                stream,
                "GET / HTTP/1.1\r\nHost: {name}:{port}\r\nAccept: text/html\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut answer = String::new();
            stream.read_to_string(&mut answer).unwrap();
            assert!(
                answer.starts_with(&format!("HTTP/1.1 {code}")),
                "{name}: {answer}"
            );
        }
    }
    #[test]
    fn only_browser_navigations_fall_back_to_the_app_document() {
        let root = tempfile::tempdir().unwrap();
        let p = root.path();
        fs::write(p.join("index.html"), "<head></head><body>Reader</body>").unwrap();
        fs::create_dir(p.join("pkg")).unwrap();
        fs::write(p.join("pkg/app.js"), "init()").unwrap();
        fs::write(p.join("pkg/app_bg.wasm"), "").unwrap();
        for dev in [true, false] {
            let site = Preview::start(p, 0, dev).unwrap();
            let accept = "text/html,application/xhtml+xml,*/*;q=0.8";
            let direct = get(&site, "/diary/42?keep=yes", accept);
            assert!(direct.starts_with("HTTP/1.1 200"));
            assert!(direct.contains("<base href=\"/\">"));
            assert_eq!(direct.contains("data-generation="), dev);
            assert!(!get(&site, "/", accept).contains("<base "));
            assert!(get(&site, "/pkg/app.js", accept).ends_with("init()"));
            assert!(get(&site, "/diary/42", "*/*").contains("404"));
            for missing in [
                "/__rnkit/api",
                "/../private",
                "/pkg/private",
                "//elsewhere",
                "/assets/item",
                "/unknown.js",
                "/Cargo.toml",
            ] {
                assert!(
                    get(&site, missing, accept).starts_with("HTTP/1.1 404"),
                    "{missing}"
                );
            }
        }
    }
}
