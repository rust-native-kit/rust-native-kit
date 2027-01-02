use bevy::tasks::futures::now_or_never;
use rnkit_websocket::{Socket, SocketError, SocketMessage, SocketState};
use std::{
    io,
    pin::{Pin, pin},
    sync::OnceLock,
    task::{Context, Poll},
    time::Duration,
};
use tokio::{
    net::{UdpSocket, lookup_host},
    runtime::{Builder, Runtime},
    sync::mpsc,
    task::JoinHandle,
    time::sleep,
};
use tokio_stream::StreamExt;

/// Messages that wait on each side. A game that reads in every step never
/// comes near it.
const ROOM: usize = 1024;

/// One thread for the whole game, which sleeps while nothing arrives.
pub(super) fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("rnkit-net")
            .enable_all()
            .build()
            .expect("start the thread for connections")
    })
}

/// One piece of work on that thread. Dropping it stops the work.
pub(crate) struct Aside<T>(JoinHandle<T>);
impl<T: Send + 'static> Aside<T> {
    pub(crate) fn new(work: impl Future<Output = T> + Send + 'static) -> Self {
        Self(runtime().spawn(work))
    }
}
impl<T> Future for Aside<T> {
    type Output = T;
    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        Pin::new(&mut self.0).poll(context).map(|done| match done {
            Ok(answer) => answer,
            // It ends only by itself as long as this is here.
            Err(error) => std::panic::resume_unwind(error.into_panic()),
        })
    }
}
impl<T> Drop for Aside<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A connection that the game looks at in each step and never waits for.
///
/// `Out` goes to the server and `In` comes from it. [`Link::websocket`] and
/// [`Link::udp`] are ready to use. [`Link::open`] takes any other way, such as
/// a stream of gRPC or a library of your own. Dropping it ends the connection.
///
/// ```no_run
/// use rnkit_game::net::{Event, Link, Packet};
/// let mut server = Link::websocket("wss://example.com/play");
/// // In every update:
/// while let Some(event) = server.receive() {
///     match event {
///         // Also after the connection was lost, so say again who you are.
///         Event::Open => drop(server.send(Packet::Text("hello".into()))),
///         Event::Packet(packet) => println!("{packet:?}"),
///         other => println!("{other:?}"),
///     }
/// }
/// ```
pub struct Link<Out, In> {
    out: mpsc::Sender<Out>,
    into: mpsc::Receiver<In>,
    task: JoinHandle<()>,
}

/// The side of a [`Link`] that talks to the outside.
pub struct Wire<Out, In> {
    out: mpsc::Receiver<Out>,
    into: mpsc::Sender<In>,
}
impl<Out, In> Wire<Out, In> {
    /// The next message from the game. None when the game let go of the link.
    pub async fn next(&mut self) -> Option<Out> {
        self.out.recv().await
    }
    /// Drop a message that is old by now. False when there is none.
    #[cfg(feature = "quic")]
    pub(super) fn skip(&mut self) -> bool {
        self.out.try_recv().is_ok()
    }
    /// Hand something to the game. Waits while the game has too much to read,
    /// and returns false when the game let go of the link.
    pub async fn give(&self, message: In) -> bool {
        self.into.send(message).await.is_ok()
    }
}

impl<Out: Send + 'static, In: Send + 'static> Link<Out, In> {
    /// Run `work` beside the game. It may use everything that needs Tokio.
    pub fn open<F>(work: impl FnOnce(Wire<Out, In>) -> F) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let (out, from_game) = mpsc::channel(ROOM);
        let (to_game, into) = mpsc::channel(ROOM);
        let work = work(Wire {
            out: from_game,
            into: to_game,
        });
        let task = runtime().spawn(work);
        Self { out, into, task }
    }
    /// Never waits. Gives the message back when the link has ended or cannot
    /// keep up.
    pub fn send(&self, message: Out) -> Result<(), Out> {
        self.out.try_send(message).map_err(|error| match error {
            mpsc::error::TrySendError::Full(message)
            | mpsc::error::TrySendError::Closed(message) => message,
        })
    }
    /// What arrived since the last call, one at a time. Never waits.
    pub fn receive(&mut self) -> Option<In> {
        self.into.try_recv().ok()
    }
    /// False after the work has ended and everything was read.
    pub fn is_open(&self) -> bool {
        !(self.task.is_finished() && self.into.is_empty())
    }
}
impl<Out, In> Drop for Link<Out, In> {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Packet {
    Text(String),
    Bytes(Vec<u8>),
}
impl Packet {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Text(text) => text.as_bytes(),
            Self::Bytes(bytes) => bytes,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// Ready to send. It comes again after each new connection. What was sent
    /// before it is gone.
    Open,
    Packet(Packet),
    /// The connection broke. A new one is on its way.
    Lost,
    /// This many messages are gone, because the game did not read for long.
    Missed(u64),
    /// There will be no new connection, with the reason.
    Ended(String),
}

impl Link<Packet, Event> {
    /// `wss://` is encrypted, `ws://` is for a server on your own computer.
    /// Everything arrives in order. A broken connection is made again.
    pub fn websocket(url: impl Into<String>) -> Self {
        let socket = Socket::from_url(url)
            .reconnect(true)
            .backoff(250, 8000)
            .capacity(256);
        Self::open(move |wire| talk(socket, wire))
    }
    /// A host and port, such as `play.example.com:7000`. The fastest way, for
    /// what is old a moment later. Messages can get lost, come twice or in
    /// another order, and nothing is encrypted: `Link::quic` does that. Stay below 1,200 bytes.
    ///
    /// UDP has no connection. [`Event::Open`] only means that you can send, and
    /// [`Event::Lost`] that this device has no network at the moment.
    pub fn udp(address: impl Into<String>) -> Self {
        let address = address.into();
        Self::open(move |wire| throw(address, wire))
    }
}

async fn talk(socket: Socket, wire: Wire<Packet, Event>) {
    let connection = match socket.start() {
        Ok(connection) => connection,
        Err(error) => {
            wire.give(Event::Ended(error.to_string())).await;
            return;
        }
    };
    let Wire { mut out, into } = wire;
    let sending = async {
        while let Some(packet) = out.recv().await {
            // Without a connection it is gone, as Event::Open says.
            let _ = match packet {
                Packet::Text(text) => connection.send_text(text).await,
                Packet::Bytes(bytes) => connection.send_bytes(bytes).await,
            };
        }
    };
    let receiving = async {
        let mut frames = pin!(connection.frames());
        let mut states = pin!(connection.states());
        let mut open = false;
        let mut reason = "closed".to_owned();
        let mut read = |frame| match frame {
            Ok(SocketMessage::Text(text)) => Some(Event::Packet(Packet::Text(text))),
            Ok(SocketMessage::Binary(bytes)) => Some(Event::Packet(Packet::Bytes(bytes))),
            Err(SocketError::Lagged(count)) => Some(Event::Missed(count)),
            Err(error) => {
                reason = error.to_string();
                None
            }
        };
        let ended = async {
            loop {
                let state = tokio::select! {
                    // Nothing arrives before the connection is open.
                    biased;
                    state = states.next() => state.unwrap_or(SocketState::Closed),
                    Some(frame) = frames.next() => {
                        if let Some(event) = read(frame) {
                            into.send(event).await?;
                        }
                        continue;
                    }
                };
                if state == SocketState::Open {
                    open = true;
                    into.send(Event::Open).await?;
                    continue;
                }
                // What arrived before the end comes before the news of it.
                while let Some(Some(frame)) = now_or_never(frames.next()) {
                    if let Some(event) = read(frame) {
                        into.send(event).await?;
                    }
                }
                if std::mem::take(&mut open) {
                    into.send(Event::Lost).await?;
                }
                if state == SocketState::Closed {
                    return Ok::<(), mpsc::error::SendError<Event>>(());
                }
            }
        };
        if ended.await.is_ok() {
            let _ = into.send(Event::Ended(reason)).await;
        }
    };
    tokio::select! {
        () = sending => {}
        () = receiving => {}
    }
    connection.close();
}

/// A socket of the same kind as the address. A name can have several.
async fn aim(address: &str) -> io::Result<UdpSocket> {
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no such address");
    for target in lookup_host(address).await? {
        let any = if target.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(any).await?;
        match socket.connect(target).await {
            Ok(()) => return Ok(socket),
            Err(error) => last = error,
        }
    }
    Err(last)
}

async fn throw(address: String, mut wire: Wire<Packet, Event>) {
    let mut wait = Duration::from_millis(250);
    let mut buffer = vec![0; 1 << 16];
    loop {
        let socket = match aim(&address).await {
            Ok(socket) => socket,
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                wire.give(Event::Ended(error.to_string())).await;
                return;
            }
            Err(_) => {
                // No network, or nobody knows the name yet.
                let until = sleep(wait);
                let mut until = pin!(until);
                loop {
                    tokio::select! {
                        () = &mut until => break,
                        message = wire.next() => if message.is_none() { return },
                    }
                }
                wait = (wait * 2).min(Duration::from_secs(8));
                continue;
            }
        };
        // Packets for a connection that was lost are old by now.
        while wire.out.try_recv().is_ok() {}
        if !wire.give(Event::Open).await {
            return;
        }
        loop {
            tokio::select! {
                message = wire.next() => {
                    let Some(message) = message else { return };
                    match socket.send(message.bytes()).await {
                        Ok(_) => wait = Duration::from_millis(250),
                        Err(error) if passing(&error) => {}
                        Err(_) => break,
                    }
                }
                packet = socket.recv(&mut buffer) => match packet {
                    Ok(size) => {
                        let packet = Packet::Bytes(buffer[..size].to_vec());
                        if !wire.give(Event::Packet(packet)).await {
                            return;
                        }
                    }
                    // Nobody listens there yet. The system says so once for
                    // each packet, so there is nothing to wait for.
                    Err(error) if passing(&error) => {}
                    Err(_) => break,
                },
            }
        }
        if !wire.give(Event::Lost).await {
            return;
        }
        sleep(wait).await;
    }
}

/// Errors that say something about one packet and nothing about the network.
fn passing(error: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionRefused, ConnectionReset, Interrupted, WouldBlock};
    let kind = error.kind();
    // Too long for a datagram: EMSGSIZE and its name on Windows.
    let long = matches!(error.raw_os_error(), Some(40 | 90 | 10040));
    long || matches!(
        kind,
        ConnectionRefused | ConnectionReset | Interrupted | WouldBlock
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net, time::Instant};

    fn wait<T>(link: &mut Link<Packet, Event>, mut want: impl FnMut(Event) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(found) = link.receive().and_then(&mut want) {
                return found;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "nothing arrived");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn opened(event: Event) -> Option<()> {
        (event == Event::Open).then_some(())
    }
    fn text(event: Event) -> Option<String> {
        match event {
            Event::Packet(packet) => Some(String::from_utf8(packet.bytes().to_vec()).unwrap()),
            _ => None,
        }
    }

    #[test]
    fn a_websocket_answers_in_order_and_comes_back() {
        use futures_util::SinkExt;
        let (tell, port) = std::sync::mpsc::channel();
        let server = runtime().spawn(async move {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            tell.send(listener.local_addr().unwrap().port()).unwrap();
            // The first connection breaks after three answers.
            for most in [3, usize::MAX] {
                let (stream, _) = listener.accept().await.unwrap();
                let mut peer = tokio_tungstenite::accept_async(stream).await.unwrap();
                for _ in 0..most {
                    let Some(Ok(message)) = peer.next().await else {
                        break;
                    };
                    peer.send(message).await.unwrap();
                }
            }
        });
        let mut link = Link::websocket(format!("ws://127.0.0.1:{}", port.recv().unwrap()));
        wait(&mut link, opened);
        for word in ["one", "two", "three"] {
            link.send(Packet::Text(word.into())).unwrap();
        }
        // The last words come before the news that the connection broke.
        for word in ["one", "two", "three"] {
            let heard = wait(&mut link, |event| match event {
                Event::Lost => Some("lost".to_owned()),
                event => text(event),
            });
            assert_eq!(heard, word);
        }
        wait(&mut link, |event| (event == Event::Lost).then_some(()));
        wait(&mut link, opened);
        link.send(Packet::Bytes(b"again".to_vec())).unwrap();
        assert_eq!(wait(&mut link, text), "again");
        assert!(link.is_open());
        server.abort();
    }
    #[test]
    fn udp_survives_a_server_that_starts_later_and_packets_that_are_too_long() {
        let place = net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = place.local_addr().unwrap();
        drop(place);
        let mut link = Link::udp(address.to_string());
        wait(&mut link, opened);
        for _ in 0..5 {
            link.send(Packet::Bytes(vec![1])).unwrap();
            std::thread::sleep(Duration::from_millis(10));
        }
        link.send(Packet::Bytes(vec![0; 70_000])).unwrap();
        let server = net::UdpSocket::bind(address).unwrap();
        server
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        link.send(Packet::Text("here".into())).unwrap();
        let mut buffer = [0; 64];
        let (size, from) = server.recv_from(&mut buffer).unwrap();
        assert_eq!(&buffer[..size], b"here");
        server.send_to(b"welcome", from).unwrap();
        assert_eq!(wait(&mut link, text), "welcome");
    }
    #[test]
    fn a_wrong_address_ends_with_a_reason() {
        let mut link = Link::websocket("not an address");
        let reason = wait(&mut link, |event| match event {
            Event::Ended(reason) => Some(reason),
            _ => None,
        });
        assert!(!reason.is_empty());
        while link.is_open() {
            std::thread::yield_now();
        }
        assert!(link.send(Packet::Text(String::new())).is_err());
    }
    #[test]
    fn any_other_way_works_beside_the_game() {
        let mut link = Link::open(|mut wire: Wire<u32, u32>| async move {
            while let Some(number) = wire.next().await {
                sleep(Duration::from_millis(1)).await;
                if !wire.give(number * 2).await {
                    return;
                }
            }
        });
        (1..=3).for_each(|n| link.send(n).unwrap());
        let mut got = Vec::new();
        while got.len() < 3 {
            got.extend(link.receive());
        }
        assert_eq!(got, [2, 4, 6]);
    }
    #[test]
    fn later_may_use_timers_and_sockets_too() {
        let mut later = crate::Later::new(async {
            sleep(Duration::from_millis(1)).await;
            lookup_host("127.0.0.1:80").await.is_ok()
        });
        let start = Instant::now();
        let answer = loop {
            if let Some(answer) = later.take() {
                break answer;
            }
            assert!(start.elapsed() < Duration::from_secs(5));
        };
        assert!(answer);
    }
}
