//! Only rnkit dev opens this transport. The CLI, IDE and local tools all send
//! the same length-bounded diagnostic calls. A new dev process has a new
//! per-session key, stored outside the site and never printed in a URL.
use super::{host::Host, live};
use anyhow::{Context, Result, ensure};
use rnkit_build::Target;
use rnkit_inspect_protocol::{
    Answer, Call, Fault, Probe, REPLY_LIMIT, REQUEST_LIMIT, Reply, VERSION,
};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
const DEADLINE: Duration = Duration::from_secs(5);
const MAGIC: &[u8; 8] = b"RNKDBG01";
const KEY: usize = 32;
const HEADER: usize = MAGIC.len() + KEY;
fn location(root: &Path, target: Target) -> PathBuf {
    root.join("target/rnkit")
        .join(target.name())
        .join("inspector.session")
}
fn address(port: u16) -> SocketAddr {
    (Ipv4Addr::LOCALHOST, port).into()
}
fn send(stream: &mut TcpStream, body: &[u8]) -> Result<()> {
    stream.write_all(&u32::try_from(body.len())?.to_be_bytes())?;
    stream.write_all(body)?;
    Ok(())
}
fn receive(stream: &mut TcpStream, limit: usize) -> Result<Vec<u8>> {
    let mut size = [0; 4];
    stream.read_exact(&mut size)?;
    let len = u32::from_be_bytes(size) as usize;
    ensure!(len > 0 && len <= limit, "invalid inspector frame length");
    let mut body = vec![0; len];
    stream.read_exact(&mut body)?;
    Ok(body)
}

pub struct Client {
    destination: SocketAddr,
    prefix: [u8; HEADER],
}
impl Client {
    pub fn connect(manifest: &Path, target: Target) -> Result<Self> {
        let manifest = manifest.canonicalize()?;
        let dir = manifest.parent().context("project root")?;
        let path = location(dir, target);
        let data = read_local(&path).with_context(|| {
            format!(
                "No active inspector. Run rnkit dev --target {} in the app.",
                target.name()
            )
        })?;
        let destination = address(u16::from_be_bytes([data[0], data[1]]));
        let mut prefix = [0; HEADER];
        prefix[..MAGIC.len()].copy_from_slice(MAGIC);
        prefix[MAGIC.len()..].copy_from_slice(&data[2..]);
        Ok(Self {
            destination,
            prefix,
        })
    }
    /// A crashed session can leave its file behind. Ask its listener.
    pub fn reachable(&self) -> bool {
        TcpStream::connect_timeout(&self.destination, Duration::from_millis(400)).is_ok()
    }
    pub(super) fn active(&self, manifest: &Path, target: Target) -> bool {
        Self::connect(manifest, target)
            .is_ok_and(|other| self.destination == other.destination && self.prefix == other.prefix)
    }
    pub fn request(&self, call: &Call) -> Result<Reply> {
        if let Err(e) = call.validate() {
            return Ok(Reply::failed(Some(call.id.clone()), e));
        }
        let raw = serde_json::to_vec(call)?;
        ensure!(raw.len() <= REQUEST_LIMIT, "request too large");
        let mut stream = TcpStream::connect_timeout(&self.destination, Duration::from_secs(1))
            .context("The local inspector stopped. Restart rnkit dev.")?;
        stream.set_read_timeout(Some(DEADLINE + Duration::from_secs(1)))?;
        stream.set_write_timeout(Some(Duration::from_secs(1)))?;
        stream.set_nodelay(true)?;
        stream.write_all(&self.prefix)?;
        send(&mut stream, &raw)?;
        let response: Reply = serde_json::from_slice(&receive(&mut stream, REPLY_LIMIT)?)?;
        ensure!(response.matches(call), "mismatched inspector response");
        Ok(response)
    }
}
fn read_local(path: &Path) -> Result<[u8; KEY + 2]> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() == (KEY + 2) as u64,
        "invalid local inspector session"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            meta.permissions().mode() & 0o077 == 0,
            "inspector session needs owner-only permissions"
        );
    }
    let mut data = [0; KEY + 2];
    fs::File::open(path)?.read_exact(&mut data)?;
    Ok(data)
}
struct Request {
    call: Call,
    expires: Instant,
    reply: mpsc::SyncSender<Reply>,
}
fn forward(
    mut socket: TcpStream,
    key: &[u8],
    queue: &mpsc::SyncSender<Request>,
    notify: &mpsc::SyncSender<()>,
) -> Result<()> {
    socket.set_read_timeout(Some(Duration::from_millis(700)))?;
    socket.set_write_timeout(Some(Duration::from_secs(1)))?;
    socket.set_nodelay(true)?;
    let mut header = [0; HEADER];
    socket.read_exact(&mut header)?;
    ensure!(
        header.starts_with(MAGIC) && &header[MAGIC.len()..] == key,
        "invalid session"
    );
    let data = receive(&mut socket, REQUEST_LIMIT)?;
    let reply = match Call::decode(&data) {
        Ok(call) => {
            let id = call.id.clone();
            let (tx, rx) = mpsc::sync_channel(1);
            let request = Request {
                call,
                expires: Instant::now() + DEADLINE,
                reply: tx,
            };
            queue
                .try_send(request)
                .map_err(|_| anyhow::anyhow!("inspector queue is full"))?;
            let _ = notify.try_send(());
            rx.recv_timeout(DEADLINE)
                .unwrap_or_else(|_| Reply::failed(Some(id), Fault::new(-32010, "HOST_BUSY")))
        }
        Err(error) => Reply::failed(None, error),
    };
    send(&mut socket, reply.encode().as_bytes())
}

pub(super) struct Server {
    endpoint: SocketAddr,
    path: PathBuf,
    data: [u8; KEY + 2],
    stop: Arc<AtomicBool>,
    queue: Option<mpsc::Receiver<Request>>,
    worker: Option<thread::JoinHandle<()>>,
    sequence: u64,
}
impl Server {
    pub fn start(root: &Path, target: Target, notify: mpsc::SyncSender<()>) -> Result<Self> {
        let path = location(root, target);
        let listener = TcpListener::bind(address(0))?;
        let endpoint = listener.local_addr()?;
        let mut data = [0; KEY + 2];
        data[..2].copy_from_slice(&endpoint.port().to_be_bytes());
        getrandom::fill(&mut data[2..])
            .map_err(|_| anyhow::anyhow!("creating inspector session"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let done = stop.clone();
        let (tx, queue) = mpsc::sync_channel(4);
        let dir = path.parent().context("missing output folder")?;
        fs::create_dir_all(dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(&data)?;
        let worker = thread::Builder::new()
            .name("rnkit-inspector".into())
            .spawn(move || {
                for client in listener.incoming() {
                    if done.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(socket) = client else { break };
                    let _ = forward(socket, &data[2..], &tx, &notify);
                }
            })?;
        let server = Self {
            endpoint,
            path,
            data,
            stop,
            queue: Some(queue),
            worker: Some(worker),
            sequence: 0,
        };
        temp.persist(&server.path)?;
        Ok(server)
    }
    pub fn process(&mut self, host: &Host, active: Option<&str>) {
        let Some(request) = self.queue.as_ref().and_then(|q| q.try_recv().ok()) else {
            return;
        };
        if Instant::now() >= request.expires {
            return;
        }
        self.sequence += 1;
        let probe = Probe {
            version: VERSION,
            build: active.unwrap_or("").to_owned(),
            sequence: self.sequence,
            call: request.call,
        };
        let response = if active.is_none() {
            probe
                .call
                .answer(Err(Fault::new(-32011, "NO_ACTIVE_BUILD")))
        } else {
            match host.inspect(&probe) {
                Ok(answer) if answer.matches(&probe) => answer.reply,
                Ok(_) => probe
                    .call
                    .answer(Err(Fault::new(-32012, "MISMATCHED_RESPONSE"))),
                Err(err) => {
                    eprintln!("Inspector {}: {err:#}", probe.call.method);
                    probe
                        .call
                        .answer(Err(Fault::new(-32013, "HOST_UNAVAILABLE")))
                }
            }
        };
        let _ = request.reply.send(response);
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if read_local(&self.path).ok() == Some(self.data) {
            let _ = fs::remove_file(&self.path);
        }
        self.stop.store(true, Ordering::Release);
        // A worker may already be waiting on its pending request's reply.
        // Disconnect the channel before joining, including any queued work.
        self.queue.take();
        let _ = TcpStream::connect_timeout(&self.endpoint, Duration::from_millis(250));
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub(super) fn file(path: &Path, probe: &Probe) -> Result<Answer> {
    live::publish(path, &serde_json::to_string(probe)?)?;
    let response = path.with_file_name(Probe::FILE);
    // The first keyboard can occupy the UI thread during a press or the
    // following window read. Wait within the inspector RPC budget without
    // replaying the input. Patch and restart timeouts are independent.
    let answer = live::read_reply_until(
        &response,
        REPLY_LIMIT,
        |body| {
            serde_json::from_slice::<Answer>(body)
                .ok()
                .filter(|reply| reply.matches(probe))
        },
        DEADLINE - Duration::from_secs(1),
    )?;
    let _ = fs::remove_file(response);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_inspect_protocol::Params;

    fn setup() -> (tempfile::TempDir, Server, mpsc::Receiver<()>, Client) {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Cargo.toml");
        fs::write(&app, "").unwrap();
        let (tx, rx) = mpsc::sync_channel(1);
        let server = Server::start(dir.path(), Target::Web, tx).unwrap();
        let client = Client::connect(&app, Target::Web).unwrap();
        (dir, server, rx, client)
    }
    fn call() -> Call {
        Call::new(7, "session.open", Params::default())
    }
    #[test]
    fn slow_first_keyboard_accepts_one_matching_input_reply() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("probe.json");
        let probe = Probe {
            version: VERSION,
            build: "example".into(),
            sequence: 2,
            call: Call::new(
                7,
                "input.press",
                Params {
                    run: Some("active".into()),
                    window: Some(1),
                    view: Some(3),
                    ..Params::default()
                },
            ),
        };
        probe.call.validate().unwrap();
        let response = path.with_file_name(Probe::FILE);
        let answer = probe.respond(Ok(rnkit_inspect_protocol::Report::Pressed {}));
        let mut stale = probe.respond(Err(Fault::invalid()));
        stale.sequence -= 1;
        live::publish(&response, &stale.encode()).unwrap();
        let request = path.clone();
        let host = thread::spawn(move || {
            let start = Instant::now();
            while !request.exists() {
                assert!(start.elapsed() < DEADLINE);
                thread::sleep(Duration::from_millis(4));
            }
            fs::remove_file(&request).unwrap();
            thread::sleep(Duration::from_millis(1250));
            live::publish(&response, &answer.encode()).unwrap();
        });
        let received = file(&path, &probe).unwrap();
        host.join().unwrap();
        assert!(received.matches(&probe));
        assert!(received.reply.error.is_none());
        assert!(!path.exists());
    }

    #[test]
    fn authenticates_before_enqueuing_and_round_trips_errors() {
        let (_dir, mut server, rx, client) = setup();
        let mut stale = Client {
            destination: client.destination,
            prefix: client.prefix,
        };
        stale.prefix[HEADER - 1] ^= 1;
        assert!(stale.request(&call()).is_err());
        assert!(rx.try_recv().is_err());
        let thread = thread::spawn(move || client.request(&call()));
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        server.process(&Host::Web(None), None);
        let reply = thread.join().unwrap().unwrap();
        assert!(reply.matches(&call()));
        assert_eq!(reply.error.unwrap().message, "NO_ACTIVE_BUILD");
        let path = server.path.clone();
        drop(server);
        assert!(!path.exists());
    }
    #[test]
    fn dropping_dev_cancels_an_inflight_probe_without_costing_a_deadline() {
        let (_dir, server, rx, client) = setup();
        let thread = thread::spawn(move || client.request(&call()));
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let now = Instant::now();
        drop(server);
        assert!(now.elapsed() < DEADLINE / 2);
        let _ = thread.join().unwrap();
    }
    #[test]
    fn older_session_does_not_remove_its_replacement() {
        let (dir, first, _rx, _) = setup();
        let (tx, _) = mpsc::sync_channel(1);
        let second = Server::start(dir.path(), Target::Web, tx).unwrap();
        drop(first);
        assert_eq!(read_local(&second.path).unwrap(), second.data);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&second.path, fs::Permissions::from_mode(0o644)).unwrap();
            assert!(read_local(&second.path).is_err());
        }
    }
}
