//! The host only listens on the point-to-point CoreDevice tunnel during launch.
//! No LAN discovery, pairing prompts, or listening socket in the application.
use super::output;
use rnkit_live_protocol::tunnel::{ADDRESS, Frames, HELLO, OUTPUT, OUTPUT_LIMIT, SECRET};
use std::{
    io,
    net::{IpAddr, Ipv6Addr, TcpListener, TcpStream, UdpSocket},
    process::Command,
    time::{Duration, Instant},
};

pub(super) struct Pending {
    listener: TcpListener,
    peer: Ipv6Addr,
    key: [u8; 32],
}
impl Pending {
    pub fn open(details: &mut Command) -> Option<Self> {
        let dir = tempfile::tempdir().ok()?;
        let path = dir.path().join("info.json");
        output(details.args(["--timeout", "6", "--json-output"]).arg(&path)).ok()?;
        let info = serde_json::from_slice::<serde_json::Value>(&std::fs::read(path).ok()?).ok()?;
        let props = &info["result"]["connectionProperties"];
        if props["pairingState"] != "paired" || props["tunnelState"] != "connected" {
            return None;
        }
        let peer: Ipv6Addr = props["tunnelIPAddress"].as_str()?.parse().ok()?;
        if !peer.is_unique_local() {
            return None;
        }
        let route =
            output(Command::new("/sbin/route").args(["-n", "get", "-inet6", &peer.to_string()]))
                .ok()?;
        if !route
            .lines()
            .any(|line| line.trim().starts_with("interface: utun"))
        {
            return None;
        }
        // connect on a UDP socket only selects a route. No datagram is sent.
        let probe = UdpSocket::bind((Ipv6Addr::UNSPECIFIED, 0)).ok()?;
        probe.connect((peer, 1)).ok()?;
        let IpAddr::V6(local) = probe.local_addr().ok()?.ip() else {
            return None;
        };
        if local == peer || local.segments()[..4] != peer.segments()[..4] {
            return None;
        }
        let listener = TcpListener::bind((local, 0)).ok()?;
        listener.set_nonblocking(true).ok()?;
        let mut key = [0; 32];
        getrandom::fill(&mut key).ok()?;
        Some(Self {
            listener,
            peer,
            key,
        })
    }
    pub fn attach(&self, cmd: &mut Command) -> io::Result<()> {
        let secret = self
            .key
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        cmd.env(
            format!("DEVICECTL_CHILD_{ADDRESS}"),
            self.listener.local_addr()?.to_string(),
        )
        .env(format!("DEVICECTL_CHILD_{SECRET}"), secret);
        Ok(())
    }
    pub fn accept(self) -> Option<Link> {
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(1700) && !crate::watch::interrupted() {
            match self.listener.accept() {
                Ok((mut socket, addr)) => {
                    if addr.ip() != self.peer {
                        continue;
                    }
                    let mut frames = Frames::new(self.key);
                    // Darwin can inherit O_NONBLOCK from the listening socket.
                    // Wait for the complete hello and the first UI receipt.
                    socket.set_nonblocking(false).ok()?;
                    socket.set_nodelay(true).ok()?;
                    socket
                        .set_read_timeout(Some(Duration::from_millis(450)))
                        .ok()?;
                    if frames.read(&mut socket, HELLO.len()).ok().as_deref() != Some(HELLO) {
                        continue;
                    }
                    socket.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
                    socket
                        .set_write_timeout(Some(Duration::from_secs(4)))
                        .ok()?;
                    return Some(Link {
                        frames,
                        socket,
                        previous: None,
                        asked: false,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(12))
                }
                Err(_) => break,
            }
        }
        None
    }
}

pub(super) struct Link {
    socket: TcpStream,
    frames: Frames,
    pub previous: Option<rnkit_live_protocol::module::ModuleEdit>,
    /// A request for output without a reply yet. Frames alternate, so read
    /// that reply before sending anything else.
    asked: bool,
}
impl Link {
    fn receive_output(&mut self) -> io::Result<()> {
        if std::mem::take(&mut self.asked) {
            let reply = self.frames.read(&mut self.socket, OUTPUT_LIMIT)?;
            let text = reply
                .strip_prefix(OUTPUT)
                .ok_or(io::ErrorKind::InvalidData)?;
            crate::terminal::app(&String::from_utf8_lossy(text));
        }
        Ok(())
    }
    /// Print what arrived and ask for more. A suspended app answers later.
    pub fn poll(&mut self) -> io::Result<()> {
        if self.asked {
            self.socket.set_nonblocking(true)?;
            let ready = self.socket.peek(&mut [0]);
            self.socket.set_nonblocking(false)?;
            match ready {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(_) => self.receive_output()?,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                Err(e) => return Err(e),
            }
        }
        self.frames.send(&mut self.socket, OUTPUT)?;
        self.asked = true;
        Ok(())
    }
    pub fn apply(&mut self, body: &[u8]) -> io::Result<Vec<u8>> {
        self.receive_output()?;
        self.frames.send(&mut self.socket, body)?;
        self.frames.read(&mut self.socket, 512)
    }
}
