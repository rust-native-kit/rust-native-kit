//! Optional outbound connection for physical iOS development. Failure leaves
//! the file transport running, including inspector and restart handoff.
use super::{Delivery, Incoming, LIMIT};
use rnkit_live_protocol::tunnel::{ADDRESS, Frames, HELLO, SECRET};
use rnkit_live_protocol::{Receipt, delta, module::ModuleEdit};
use std::{
    env, io,
    net::{SocketAddrV6, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    task::Waker,
    thread,
    time::Duration,
};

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
