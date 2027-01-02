use rnkit_game_net::*;

#[test]
fn invalid_packets_reset_and_fractional_ticks_at_long_uptimes() {
    assert!(Interpolation::<u64>::new(TickRate::HZ_60, 61).is_err());
    assert!(Interpolation::<u64>::new(TickRate::HZ_60, 0).is_err());
    let mut h = Interpolation::new(TickRate::HZ_120, 20).unwrap();
    assert!(h.advance().is_none());
    let t = u64::MAX - 20;
    h.push(t, 1).unwrap();
    h.advance();
    h.push(t + 15, 2).unwrap();
    h.advance();
    let time = h.playhead();
    assert_eq!(h.push(t + 11, 3), Err(NetError::Stale));
    assert_eq!(h.playhead(), time);
    h.advance();
    assert_eq!(h.playhead(), Some((t + 2, 0.25)));
    h.push(u64::MAX, 4).unwrap();
    for _ in 0..40 {
        h.advance();
    }
    assert_eq!(h.playhead(), Some((u64::MAX, 0.)));
    assert!(h.held_ticks() > 0);
    h.clear();
    assert_eq!(h.held_ticks(), 0);
    assert!(h.advance().is_none());
    assert!(h.playhead().is_none());
    h.push(5, 7).unwrap();
    h.push(80, 8).unwrap();
    assert_eq!(h.resets(), 1);
    assert_eq!(*h.advance().unwrap().from, 8);
    assert_eq!(h.playhead(), Some((80, 0.)));
}

#[test]
fn recent_packets_evict_old_brackets_and_the_delay_decays_after_jitter() {
    let mut h = Interpolation::new(TickRate::HZ_60, 20).unwrap();
    for t in 0..20 {
        h.push(t, t).unwrap();
    }
    assert_eq!(*h.advance().unwrap().from, 12);
    for t in 20..=160 {
        if t % 3 == 0 {
            h.push(t, t).unwrap();
        }
        let sample = h.advance().unwrap();
        assert!(*sample.from <= *sample.to && *sample.to <= t);
    }
    let (tick, fraction) = h.playhead().unwrap();
    assert!((2..=4).contains(&(160 - tick)), "{tick} + {fraction}");
}

#[test]
fn non_divisible_snapshot_rates_never_reverse_or_extrapolate() {
    for (hz, net) in [
        (30, 19),
        (60, 20),
        (90, 19),
        (120, 20),
        (144, 25),
        (240, 64),
    ] {
        let mut h = Interpolation::new(TickRate::new(hz), net).unwrap();
        let mut last = 0.;
        let mut tick = 0;
        for t in 1..=hz * 4 {
            if t * net / hz > (t - 1) * net / hz {
                tick = t;
                h.push(t as u64, t as f32).unwrap();
            }
            if let Some(s) = h.advance() {
                let current = s.interpolate(|a, b, x| a + (b - a) * x);
                assert!(current >= last && current <= tick as f32);
                last = current;
            }
        }
        assert!(last > (hz * 3) as f32);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod loopback {
    use super::*;
    use rnkit_game_core::{Game, Input};
    use std::time::{Duration, Instant};
    struct Clock(TickRate);
    impl Game for Clock {
        fn tick_rate(&self) -> TickRate {
            self.0
        }
        fn tick(&mut self, _: Input) {}
    }
    fn view(g: &GameServer<Clock>, _: Peer) -> f32 {
        g.ticks() as f32
    }
    fn wait(mut ready: impl FnMut() -> bool) {
        let now = Instant::now();
        while !ready() {
            assert!(
                now.elapsed() < Duration::from_secs(2),
                "loopback did not deliver a sent view"
            );
            std::thread::yield_now();
        }
    }
    #[derive(Default)]
    struct Measurements {
        last: f32,
        holds: u32,
        max_step: f32,
        lag: Vec<f32>,
    }
    impl Measurements {
        fn add(&mut self, t: u64, position: f32, warmup: u64) {
            let distance = position - self.last;
            assert!(distance >= 0. && position <= t as f32);
            self.last = position;
            if t > warmup {
                self.lag.push(t as f32 - position);
                self.max_step = self.max_step.max(distance);
                self.holds += u32::from(distance == 0.);
            }
        }
        fn stats(&mut self) -> (f32, f32) {
            self.lag.sort_by(f32::total_cmp);
            let n = self.lag.len();
            (self.lag[n / 2], self.lag[n * 95 / 100])
        }
    }

    fn compare(rate: TickRate, profile: Option<NetworkProfile>, seconds: u64) {
        let mut room = LocalServer::bind(GameServer::new(Clock(rate)).unwrap(), 0).unwrap();
        if let Some(p) = profile {
            room = room.with_network(p).unwrap();
        }
        let mut client = LocalClient::<f32>::connect(room.port(), room.protocol()).unwrap();
        wait(|| {
            room.advance(Duration::ZERO, view).unwrap();
            client.poll().unwrap();
            client.server_tick() == Some(0)
        });
        let hz = u64::from(rate.hz());
        let mut previous = History::new(8).unwrap();
        let mut modern = Interpolation::new(rate, 20).unwrap();
        previous.push(0, 0.).unwrap();
        modern.push(0, 0.).unwrap();
        let mut cursor = 0;
        let mut old = Measurements::default();
        let mut new = Measurements::default();
        for t in 1..=hz * (seconds + 1) {
            let sent = room.traffic().snapshots;
            let frame = room.step(view).unwrap();
            assert_eq!(frame.tick, t);
            let count = room.traffic().snapshots - sent;
            let target = client.traffic().received + count;
            if count > 0 {
                let mut latest = None;
                wait(|| {
                    if let Some(s) = client.poll().unwrap() {
                        latest = Some(s)
                    }
                    client.traffic().received >= target
                });
                if let Some(s) = latest {
                    previous.push(s.tick, s.state).unwrap();
                    modern.push(s.tick, s.state).unwrap();
                    cursor = s.tick.saturating_sub(hz / 20);
                }
            }
            let interpolate = |a: &f32, b: &f32, x: f32| a + (b - a) * x;
            let a = previous
                .sample(cursor, 0.)
                .unwrap()
                .interpolate(interpolate);
            cursor += 1;
            let b = modern.advance().unwrap().interpolate(interpolate);
            old.add(t, a, hz);
            new.add(t, b, hz);
        }
        assert_eq!(room.traffic().dropped, 0);
        let (m0, p0) = old.stats();
        let (m1, p1) = new.stats();
        println!(
            "PLAYBACK hz={hz} profile={} ticks={} held_old={} held_new={} jump_old={} jump_new={} lag50_old={m0} lag50_new={m1} lag95_old={p0} lag95_new={p1}",
            profile.map_or("clean", NetworkProfile::as_str),
            hz * seconds,
            old.holds,
            new.holds,
            old.max_step,
            new.max_step
        );
        assert!(new.max_step <= 2., "interpolation step exceeded limit");
        assert!(p1 <= p0 + hz as f32 / 10.);
        match profile {
            None | Some(NetworkProfile::Delay) => {
                assert_eq!((old.holds, new.holds), (0, 0));
                assert_eq!((old.max_step, new.max_step), (1., 1.));
                assert_eq!((m0, p0), (m1, p1));
            }
            Some(NetworkProfile::Unstable) => {
                assert!(new.holds < old.holds / 2);
                assert!(new.max_step < old.max_step);
            }
            Some(NetworkProfile::Outage) => {
                assert!(new.holds <= old.holds);
                assert!(new.max_step < old.max_step);
            }
        }
    }

    fn suite(seconds: u64) {
        for rate in [TickRate::HZ_60, TickRate::HZ_120] {
            for profile in [
                None,
                Some(NetworkProfile::Delay),
                Some(NetworkProfile::Unstable),
                Some(NetworkProfile::Outage),
            ] {
                compare(rate, profile, seconds);
            }
        }
    }
    #[test]
    fn compare_visual_motion_on_the_same_datagrams() {
        suite(4)
    }
    #[test]
    #[ignore = "30 seconds of simulation per link. No GPU and no wall clock timings"]
    fn measure_remote_playback() {
        suite(30)
    }
}
