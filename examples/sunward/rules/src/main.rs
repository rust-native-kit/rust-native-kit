use std::time::{Duration, Instant};
use sunward_rules::race::{PORT, Server};
fn main() -> std::io::Result<()> {
    let mut server = Server::bind(PORT)?;
    println!("Sunward · local race server on 127.0.0.1:{PORT}");
    let step = Duration::from_secs_f64(1. / rnkit_game::HZ as f64);
    let mut next = Instant::now();
    loop {
        server.step()?;
        next += step;
        let now = Instant::now();
        if now.saturating_duration_since(next) > step * 4 {
            next = now
        }
        std::thread::sleep(next.saturating_duration_since(now));
    }
}
