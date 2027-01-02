//! Two local clients race on the same Grove layout. The server never takes
//! positions or scores from clients. This loopback protocol is not for WAN use.
use super::*;
use std::{
    io,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    time::{Duration, Instant},
};
pub const PORT: u16 = 31972;
const VERSION: u8 = 2;
const TIMEOUT: Duration = Duration::from_secs(3);
struct Peer {
    address: SocketAddr,
    board: Board,
    last: Instant,
    sequence: Option<u32>,
    input: Input,
}
pub struct Server {
    socket: UdpSocket,
    peers: Vec<Peer>,
    tick: u32,
}
impl Server {
    pub fn bind(port: u16) -> io::Result<Self> {
        // The compact wire format reserves one enemy and seven pickup bits.
        let b = Board::new(Mode::Grove, Mode::Grove.level());
        if b.pickups.len() != 7 || b.enemies.len() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the local race requires seven shards and one bot in rules/assets/grove.json",
            ));
        }
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            peers: Vec::with_capacity(2),
            tick: 0,
        })
    }
    fn accept(&mut self, addr: SocketAddr, data: &[u8], now: Instant) {
        if data.len() != 8 || data[0] != VERSION || data[7] > 7 {
            return;
        }
        let sequence = u32::from_le_bytes(data[1..5].try_into().unwrap());
        let peer = if let Some(peer) = self.peers.iter_mut().find(|p| p.address == addr) {
            peer
        } else {
            if self.peers.len() == 2 {
                return;
            }
            self.peers.push(Peer {
                address: addr,
                board: Board::new(Mode::Grove, Mode::Grove.level()),
                last: now,
                sequence: None,
                input: default(),
            });
            self.peers.last_mut().unwrap()
        };
        if peer
            .sequence
            .is_some_and(|last| sequence.wrapping_sub(last) as i32 <= 0)
        {
            return;
        }
        peer.sequence = Some(sequence);
        peer.input.direction =
            (vec2(data[5] as i8 as f32, data[6] as i8 as f32) / 127.).clamp_length_max(1.);
        peer.input.action |= data[7] & 1 != 0;
        peer.input.secondary |= data[7] & 4 != 0;
        peer.input.reset |= data[7] & 2 != 0;
        peer.last = now;
    }
    pub fn step(&mut self) -> io::Result<()> {
        self.step_at(Instant::now())
    }
    fn step_at(&mut self, now: Instant) -> io::Result<()> {
        self.peers.retain(|p| now.duration_since(p.last) < TIMEOUT);
        let mut data = [0; 9];
        for _ in 0..64 {
            match self.socket.recv_from(&mut data) {
                Ok((n, addr)) => self.accept(addr, &data[..n], now),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        self.tick = self.tick.wrapping_add(1);
        for p in &mut self.peers {
            if now.duration_since(p.last) > Duration::from_millis(250) {
                p.input = default()
            }
            p.board.tick(p.input);
            p.input.action = false;
            p.input.secondary = false;
            p.input.reset = false;
        }
        for (i, p) in self.peers.iter().enumerate() {
            let other = self.peers.get(1 - i);
            let mut msg = [0u8; 40];
            msg[0] = VERSION;
            msg[1..5].copy_from_slice(&self.tick.to_le_bytes());
            msg[5] = p.board.score as u8;
            if let Some(o) = other {
                msg[6] = 1;
                msg[7] = o.board.score as u8;
                msg[8..12].copy_from_slice(&o.board.player.x.to_le_bytes());
                msg[12..16].copy_from_slice(&o.board.player.y.to_le_bytes());
            }
            let board = &p.board;
            for (slot, value) in [
                board.player.x,
                board.player.y,
                board.enemies[0].pos.x,
                board.enemies[0].pos.y,
            ]
            .into_iter()
            .enumerate()
            {
                msg[16 + 4 * slot..20 + 4 * slot].copy_from_slice(&value.to_le_bytes());
            }
            msg[32] = board
                .pickups
                .iter()
                .enumerate()
                .fold(0, |v, (i, p)| v | ((p.taken as u8) << i));
            msg[33] = board.hearts;
            msg[34] = board.cooldown as u8;
            msg[35] = board.invincible as u8;
            msg[37] = board.strike as u8;
            msg[38] = board.enemies[0].stunned as u8;
            msg[39] = u8::from(board.facing < 0.);
            msg[36] = match board.phase {
                Phase::Ready => 0,
                Phase::Running => 1,
                Phase::Lost => 2,
                Phase::Won => 3,
            };
            if let Err(e) = self.socket.send_to(&msg, p.address)
                && e.kind() != io::ErrorKind::WouldBlock
            {
                return Err(e);
            }
        }
        Ok(())
    }
}
#[derive(Default, PartialEq, Debug, Clone, Copy)]
pub struct Snapshot {
    pub score: u8,
    pub rival: Option<(Vec2, u8)>,
    server_tick: u32,
    facing: f32,
    player: Vec2,
    enemy: Vec2,
    taken: u8,
    hp: u8,
    cooldown: u8,
    invincible: u8,
    phase: u8,
    strike: u8,
    stunned: u8,
}
impl Snapshot {
    pub fn apply(self, board: &mut Board) {
        if board.mode != Mode::Grove || board.pickups.len() != 7 || board.enemies.len() != 1 {
            return;
        }
        board.player = self.player;
        board.previous = self.player;
        board.tick_count = self.server_tick;
        board.facing = self.facing;
        board.enemies[0].pos = self.enemy;
        board.enemies[0].stunned = self.stunned as u16;
        board.strike = self.strike as u16;
        board.hearts = self.hp;
        board.score = self.score as usize;
        board.invincible = self.invincible as u16;
        board.cooldown = self.cooldown as u16;
        board.phase = match self.phase {
            0 => Phase::Ready,
            1 => Phase::Running,
            2 => Phase::Lost,
            _ => Phase::Won,
        };
        for (i, p) in board.pickups.iter_mut().enumerate() {
            p.taken = self.taken & (1 << i) != 0;
        }
    }
}
pub struct Client {
    socket: UdpSocket,
    sequence: u32,
    tick: Option<u32>,
    last: Option<(Snapshot, Instant)>,
}
impl Client {
    pub fn connect(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        socket.connect((Ipv4Addr::LOCALHOST, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            sequence: 0,
            tick: None,
            last: None,
        })
    }
    pub fn update(&mut self, input: Input) -> io::Result<Option<Snapshot>> {
        self.sequence = self.sequence.wrapping_add(1);
        let mut msg = [0u8; 8];
        msg[0] = VERSION;
        msg[1..5].copy_from_slice(&self.sequence.to_le_bytes());
        msg[5] = (input.direction.x * 127.) as i8 as u8;
        msg[6] = (input.direction.y * 127.) as i8 as u8;
        msg[7] = input.action as u8 | ((input.reset as u8) << 1) | ((input.secondary as u8) << 2);
        self.socket.send(&msg)?;
        if self.last.is_some_and(|(_, at)| at.elapsed() > TIMEOUT) {
            self.tick = None;
            self.last = None;
        }
        let mut buf = [0; 41];
        for _ in 0..64 {
            match self.socket.recv(&mut buf) {
                Ok(40) if buf[0] == VERSION => {
                    let tick = u32::from_le_bytes(buf[1..5].try_into().unwrap());
                    if self.tick.is_some_and(|v| tick.wrapping_sub(v) as i32 <= 0) {
                        continue;
                    }
                    let x = f32::from_le_bytes(buf[8..12].try_into().unwrap());
                    let y = f32::from_le_bytes(buf[12..16].try_into().unwrap());
                    let read = |i: usize| f32::from_le_bytes(buf[i..i + 4].try_into().unwrap());
                    let player = vec2(read(16), read(20));
                    let enemy = vec2(read(24), read(28));
                    if !player.is_finite()
                        || !enemy.is_finite()
                        || !x.is_finite()
                        || !y.is_finite()
                        || buf[36] > 3
                    {
                        continue;
                    }
                    self.tick = Some(tick);
                    self.last = Some((
                        Snapshot {
                            server_tick: tick,
                            facing: if buf[39] == 1 { -1. } else { 1. },
                            player,
                            enemy,
                            taken: buf[32],
                            hp: buf[33],
                            cooldown: buf[34],
                            invincible: buf[35],
                            phase: buf[36],
                            strike: buf[37],
                            stunned: buf[38],
                            score: buf[5],
                            rival: (buf[6] == 1).then_some((vec2(x, y), buf[7])),
                        },
                        Instant::now(),
                    ));
                }
                Ok(_) => continue,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(self.last.map(|(s, _)| s))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lost_duplicate_and_reordered_commands_timeout_and_reconnect() -> io::Result<()> {
        let mut server = Server::bind(0)?;
        let client = Client::connect(server.socket.local_addr()?.port())?;
        let addr = client.socket.local_addr()?;
        let t = Instant::now();
        let packet = |sequence: u32, direction: i8, action: u8| {
            let mut data = [VERSION, 0, 0, 0, 0, direction as u8, 0, action];
            data[1..5].copy_from_slice(&sequence.to_le_bytes());
            data
        };
        // Drop the two inputs before rollover. A stale command must not move
        // the player backward, reset the level or retrigger a dash.
        server.accept(addr, &packet(u32::MAX - 2, -127, 0), t);
        server.accept(addr, &packet(0, 127, 1), t);
        server.step_at(t)?;
        let first = server.peers[0].board.player;
        assert!(first.x > 1.);
        server.accept(addr, &packet(u32::MAX, -127, 2), t);
        server.accept(addr, &packet(0, -127, 2), t);
        server.step_at(t + Duration::from_millis(17))?;
        assert!(server.peers[0].board.player.x > first.x);
        assert_eq!(server.peers[0].board.cooldown, 79);
        server.step_at(t + Duration::from_millis(251))?;
        assert_eq!(server.peers[0].input, Input::default());
        server.step_at(t + TIMEOUT)?;
        assert!(server.peers.is_empty());
        server.accept(addr, &packet(0, 0, 0), t + TIMEOUT);
        assert_eq!(server.peers[0].board.phase, Phase::Ready);
        assert_eq!(server.peers[0].board.score, 0);
        Ok(())
    }
    #[test]
    fn two_clients() -> io::Result<()> {
        let mut host = Server::bind(0)?;
        let port = host.socket.local_addr()?.port();
        let mut a = Client::connect(port)?;
        let mut b = Client::connect(port)?;
        for _ in 0..100 {
            a.update(Input {
                direction: Vec2::X,
                ..default()
            })?;
            let update = b.update(default())?;
            host.step()?;
            if update.and_then(|s| s.rival).is_some_and(|(p, _)| p.x > 1.2) {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let snap = b.update(default())?.expect("server snapshot");
        assert!(
            snap.rival.unwrap().0.x > 1.2,
            "{snap:?} server={:?}",
            host.peers
                .iter()
                .map(|p| p.board.player)
                .collect::<Vec<_>>()
        );
        assert_eq!(host.peers.len(), 2);
        let addr = host.peers[0].address;
        host.accept(addr, &[VERSION, 0, 0, 0, 0, 127, 127, 3], Instant::now());
        assert!(!host.peers[0].input.reset);
        Ok(())
    }
}
