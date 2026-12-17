//! Optional outbound connection for physical iOS development. Failure leaves
//! the file transport running, including inspector and restart handoff.
use super::{Delivery, Incoming, LIMIT};
use rnkit_live_protocol::tunnel::{ADDRESS, Frames, HELLO, OUTPUT, OUTPUT_LIMIT, SECRET};
use rnkit_live_protocol::{Receipt, delta, module::ModuleEdit};
use std::{
    collections::VecDeque,
    env,
    io::{self, Read},
    net::{SocketAddrV6, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    task::Waker,
    thread,
    time::Duration,
};

/// A phone app has no terminal. Keep the latest text until the CLI asks.
static PRINTED: Mutex<VecDeque<u8>> = Mutex::new(VecDeque::new());

fn capture_output() -> io::Result<()> {
    let (mut reader, writer) = io::pipe()?;
    rustix::stdio::dup2_stdout(&writer)?;
    rustix::stdio::dup2_stderr(&writer)?;
    thread::Builder::new()
        .name("rnkit-output".into())
        .spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(n @ 1..) = reader.read(&mut bytes) {
                let mut text = PRINTED.lock().unwrap_or_else(|e| e.into_inner());
                text.extend(&bytes[..n]);
                let extra = text.len().saturating_sub(OUTPUT_LIMIT - OUTPUT.len());
                text.drain(..extra);
            }
        })?;
    Ok(())
}

pub(super) fn start(tx: mpsc::SyncSender<Delivery>, ready: Waker, stop: Arc<AtomicBool>) {
    let Ok(addr) = env::var(ADDRESS)
        .unwrap_or_default()
        .parse::<SocketAddrV6>()
    else {
        return;
    };
    if !addr.ip().is_unique_local() || addr.port() == 0 {
        return;
    }
    let Ok(secret) = env::var(SECRET) else { return };
    if secret.len() != 64 || !secret.is_ascii() {
        return;
    }
    let mut key = [0; 32];
    for (i, b) in key.iter_mut().enumerate() {
        let Ok(value) = u8::from_str_radix(&secret[2 * i..2 * i + 2], 16) else {
            return;
        };
        *b = value;
    }
    let _ = thread::Builder::new()
        .name("rnkit-live-paired".into())
        .spawn(move || -> io::Result<()> {
            let mut stream = TcpStream::connect_timeout(&addr.into(), Duration::from_secs(1))?;
            stream.set_nodelay(true)?;
            stream.set_read_timeout(Some(Duration::from_secs(2)))?;
            stream.set_write_timeout(Some(Duration::from_secs(2)))?;
            let mut frames = Frames::new(key);
            frames.send(&mut stream, HELLO)?;
            let _ = capture_output();
            let (reply, rx) = mpsc::channel();
            let mut previous = None;
            while !stop.load(Ordering::Acquire) {
                match stream.peek(&mut [0]) {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                        ) =>
                    {
                        continue;
                    }
                    Err(e) => return Err(e),
                }
                let bytes = frames.read(&mut stream, LIMIT)?;
                if bytes == OUTPUT {
                    let mut body = OUTPUT.to_vec();
                    body.extend(std::mem::take(
                        &mut *PRINTED.lock().unwrap_or_else(|e| e.into_inner()),
                    ));
                    frames.send(&mut stream, &body)?;
                    continue;
                }
                let decoded = previous
                    .as_ref()
                    .and_then(|base| delta::decode(base, &bytes))
                    .map(Incoming::Module)
                    .or_else(|| Incoming::decode(&bytes));
                let Some(message @ (Incoming::Module(_) | Incoming::Patch(_))) = decoded else {
                    break;
                };
                let candidate = match &message {
                    Incoming::Module(m) => Some(ModuleEdit {
                        build: m.build.clone(),
                        sequence: m.sequence,
                        image: m.image.clone(),
                    }),
                    _ => None,
                };
                if tx.send((message, reply.clone())).is_err() {
                    break;
                }
                ready.wake_by_ref();
                let Ok(response) = rx.recv_timeout(Duration::from_secs(4)) else {
                    break;
                };
                let (_, body) = response.encode();
                if let Some(module) = candidate
                    && Receipt::decode(body.as_bytes()).is_some_and(|r| r.accepted)
                {
                    previous = Some(module);
                }
                frames.send(&mut stream, body.as_bytes())?;
            }
            Ok(())
        });
}
