use super::{Event, Link, Packet, Wire};
use quinn::{
    ClientConfig, Connection, Endpoint, TransportConfig, VarInt,
    crypto::rustls::QuicClientConfig,
    rustls::{self, RootCertStore, pki_types::CertificateDer},
};
use std::{io, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{net::lookup_host, task::JoinSet, time::sleep};

/// Where to connect with QUIC, for [`Link::quic`].
///
/// ```
/// use rnkit_game::net::Quic;
/// let server = Quic::new("play.example.com:7000").protocol("my-game");
/// // A server on your own computer has no certificate that others know.
/// # let certificate = Vec::new();
/// let at_home = Quic::new("localhost:7000").trust(certificate);
/// ```
#[derive(Clone)]
pub struct Quic {
    address: String,
    protocol: Vec<u8>,
    trusted: Option<Vec<u8>>,
}
impl Quic {
    /// A name and port. The server needs a certificate for this name, as a
    /// website does.
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            protocol: b"rnkit-game".to_vec(),
            trusted: None,
        }
    }
    /// The name of your protocol, which QUIC calls ALPN. The server has to name
    /// the same one. It is `rnkit-game` until you choose another.
    pub fn protocol(mut self, name: impl Into<String>) -> Self {
        self.protocol = name.into().into_bytes();
        self
    }
    /// Accept only this certificate, in the DER format, and no other one. For
    /// development, or for a server that only your game talks to.
    pub fn trust(mut self, certificate: Vec<u8>) -> Self {
        self.trusted = Some(certificate);
        self
    }

    fn config(&self) -> Result<ClientConfig, String> {
        let roots = match &self.trusted {
            Some(der) => {
                let mut roots = RootCertStore::empty();
                let der = CertificateDer::from(der.clone());
                let added = roots.add(der);
                added.map_err(|error| format!("the trusted certificate: {error}"))?;
                roots
            }
            None => RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()),
        };
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|error| error.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        tls.alpn_protocols = vec![self.protocol.clone()];
        let tls = QuicClientConfig::try_from(tls).map_err(|error| error.to_string())?;
        let mut config = ClientConfig::new(Arc::new(tls));
        let mut transport = TransportConfig::default();
        // A phone that changed its network finds out soon.
        transport.keep_alive_interval(Some(Duration::from_secs(3)));
        transport.max_idle_timeout(Some(VarInt::from_u32(10_000).into()));
        config.transport_config(Arc::new(transport));
        Ok(config)
    }
    /// The name in the certificate, without the port.
    fn host(&self) -> &str {
        let host = self.address.rsplit_once(':').map_or("", |(host, _)| host);
        host.trim_start_matches('[').trim_end_matches(']')
    }
    async fn connect(&self, config: &ClientConfig) -> io::Result<(Endpoint, Connection)> {
        // A name often has an address of each kind, and one of them may never
        // answer. The first that does wins, and the others end with the set.
        let mut all = JoinSet::<io::Result<(Endpoint, Connection)>>::new();
        for target in lookup_host(&self.address).await? {
            let (config, host) = (config.clone(), self.host().to_owned());
            all.spawn(async move {
                let any: SocketAddr = if target.is_ipv4() {
                    ([0, 0, 0, 0], 0).into()
                } else {
                    ([0_u16; 8], 0).into()
                };
                let endpoint = Endpoint::client(any)?;
                let opening = endpoint
                    .connect_with(config, target, &host)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
                let connection = opening.await.map_err(refused)?;
                Ok((endpoint, connection))
            });
        }
        let mut last = io::Error::new(io::ErrorKind::NotFound, "no such address");
        while let Some(done) = all.join_next().await {
            match done.map_err(io::Error::other)? {
                Ok(open) => return Ok(open),
                // It answered, and another address will not change its mind.
                Err(error) if error.kind() == io::ErrorKind::InvalidData => return Err(error),
                Err(error) => last = error,
            }
        }
        Err(last)
    }
}
/// A server that is not who it says, or speaks something else, stays so.
fn refused(error: quinn::ConnectionError) -> io::Error {
    use quinn::ConnectionError::{ConnectionClosed, TransportError, VersionMismatch};
    // QUIC puts the alarms of TLS at 0x100.
    let tls = |code: quinn::TransportErrorCode| (0x100..0x200).contains(&u64::from(code));
    let lasting = match &error {
        VersionMismatch => true,
        TransportError(error) => tls(error.code),
        ConnectionClosed(close) => tls(close.error_code),
        _ => false,
    };
    let kind = if lasting {
        io::ErrorKind::InvalidData
    } else {
        io::ErrorKind::NotConnected
    };
    io::Error::new(kind, error)
}

impl Link<Packet, Event> {
    /// As fast as [`Link::udp`] and encrypted, and the server proves who it is.
    /// Messages can get lost or come in another order, and never come twice.
    /// Each one is a QUIC datagram (RFC 9221), which a server in any language
    /// can read. A broken connection is made again. Stay below 1,100 bytes:
    /// what is too long is dropped.
    ///
    /// It needs the feature `quic`.
    pub fn quic(server: Quic) -> Self {
        Self::open(move |wire| hold(server, wire))
    }
}

async fn hold(server: Quic, mut wire: Wire<Packet, Event>) {
    let config = match server.config() {
        Ok(config) => config,
        Err(reason) => {
            wire.give(Event::Ended(reason)).await;
            return;
        }
    };
    const SHORT: Duration = Duration::from_millis(250);
    let mut wait = SHORT;
    loop {
        let opening = server.connect(&config);
        let mut opening = std::pin::pin!(opening);
        // The game may let go while the connection is being made.
        let opened = loop {
            tokio::select! {
                opened = &mut opening => break opened,
                message = wire.next() => if message.is_none() { return },
            }
        };
        match opened {
            Ok((endpoint, connection)) => {
                while wire.skip() {}
                if !wire.give(Event::Open).await || !carry(&connection, &mut wire).await {
                    connection.close(VarInt::from_u32(0), b"");
                    // Tell the server before the socket goes away.
                    let _ = tokio::time::timeout(SHORT, endpoint.wait_idle()).await;
                    return;
                }
                wait = SHORT;
                if !wire.give(Event::Lost).await {
                    return;
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::InvalidInput | io::ErrorKind::InvalidData
                ) =>
            {
                wire.give(Event::Ended(error.to_string())).await;
                return;
            }
            Err(_) => {}
        }
        sleep(wait).await;
        wait = (wait * 2).min(Duration::from_secs(8));
    }
}

/// False when the game let go, and true when the connection broke.
async fn carry(connection: &Connection, wire: &mut Wire<Packet, Event>) -> bool {
    loop {
        tokio::select! {
            message = wire.next() => {
                let Some(message) = message else { return false };
                // It tells of a message that is too long, and of the end, which
                // the other branch sees as well.
                let _ = connection.send_datagram(message.bytes().to_vec().into());
            }
            packet = connection.read_datagram() => match packet {
                Ok(bytes) => {
                    if !wire.give(Event::Packet(Packet::Bytes(bytes.to_vec()))).await {
                        return false;
                    }
                }
                Err(_) => return true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::link::runtime, *};
    use quinn::{ServerConfig, crypto::rustls::QuicServerConfig};
    use std::time::Instant;

    const CERTIFICATE: &[u8] = include_bytes!("quic/test-certificate.der");
    const KEY: &[u8] = include_bytes!("quic/test-key.der");

    /// Sends back what it hears. The first visitor is thrown out after `first`.
    fn server(protocol: &str, first: usize) -> u16 {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![CERTIFICATE.into()], KEY.try_into().unwrap())
            .unwrap();
        tls.alpn_protocols = vec![protocol.as_bytes().to_vec()];
        let tls = QuicServerConfig::try_from(tls).unwrap();
        let config = ServerConfig::with_crypto(Arc::new(tls));
        let _inside = runtime().enter();
        let endpoint = Endpoint::server(config, ([127, 0, 0, 1], 0).into()).unwrap();
        let port = endpoint.local_addr().unwrap().port();
        runtime().spawn(async move {
            let mut most = first;
            while let Some(visitor) = endpoint.accept().await {
                let Ok(connection) = visitor.await else {
                    continue;
                };
                for _ in 0..std::mem::replace(&mut most, usize::MAX) {
                    let Ok(bytes) = connection.read_datagram().await else {
                        break;
                    };
                    connection.send_datagram(bytes).unwrap();
                }
                sleep(Duration::from_millis(50)).await;
                connection.close(VarInt::from_u32(1), b"out");
            }
        });
        port
    }
    fn wait(link: &mut Link<Packet, Event>) -> Event {
        let start = Instant::now();
        loop {
            if let Some(event) = link.receive() {
                return event;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "nothing arrived");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn bytes(text: &str) -> Packet {
        Packet::Bytes(text.as_bytes().to_vec())
    }

    #[test]
    fn messages_go_both_ways_and_a_broken_connection_comes_back() {
        let port = server("rnkit-game", 1);
        let place = Quic::new(format!("localhost:{port}")).trust(CERTIFICATE.to_vec());
        let mut link = Link::quic(place);
        assert_eq!(wait(&mut link), Event::Open);
        link.send(Packet::Bytes(vec![0; 9000])).unwrap();
        link.send(Packet::Text("one".into())).unwrap();
        assert_eq!(wait(&mut link), Event::Packet(bytes("one")));
        assert_eq!(wait(&mut link), Event::Lost);
        assert_eq!(wait(&mut link), Event::Open);
        link.send(bytes("two")).unwrap();
        assert_eq!(wait(&mut link), Event::Packet(bytes("two")));
    }
    #[test]
    fn a_server_that_cannot_prove_who_it_is_gets_nothing() {
        let port = server("rnkit-game", usize::MAX);
        // Its certificate is not one that the world trusts.
        let mut link = Link::quic(Quic::new(format!("localhost:{port}")));
        assert!(matches!(wait(&mut link), Event::Ended(_)));
        // It is trusted, and has another name.
        let place = Quic::new(format!("127.0.0.1:{port}")).trust(CERTIFICATE.to_vec());
        assert!(matches!(wait(&mut Link::quic(place)), Event::Ended(_)));
        // And it speaks another protocol.
        let place = Quic::new(format!("localhost:{port}"))
            .trust(CERTIFICATE.to_vec())
            .protocol("chess");
        assert!(matches!(wait(&mut Link::quic(place)), Event::Ended(_)));
    }
    #[test]
    fn a_wrong_certificate_or_address_ends_with_a_reason() {
        let place = Quic::new("localhost:1").trust(vec![1, 2, 3]);
        let Event::Ended(reason) = wait(&mut Link::quic(place)) else {
            panic!("must end");
        };
        assert!(reason.contains("certificate"), "{reason}");
        let mut link = Link::quic(Quic::new("no port"));
        assert!(matches!(wait(&mut link), Event::Ended(_)));
    }
}
