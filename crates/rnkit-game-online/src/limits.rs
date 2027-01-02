//! What one sender may take from everybody else.
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Everybody behind one router. A home gets a whole /64 of IPv6, so a single
/// address there says nothing.
pub(crate) fn neighborhood(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => {
            let mut part = v6.octets();
            part[8..].fill(0);
            IpAddr::V6(part.into())
        }
        v4 => v4,
    }
}

/// How many are signing in from each neighborhood.
#[derive(Clone, Default)]
pub(crate) struct Crowd(Arc<Mutex<HashMap<IpAddr, usize>>>);
pub(crate) struct Place {
    crowd: Crowd,
    from: IpAddr,
}
impl Crowd {
    pub(crate) fn enter(&self, from: IpAddr, most: usize) -> Option<Place> {
        let from = neighborhood(from);
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let count = all.entry(from).or_default();
        if *count >= most {
            return None;
        }
        *count += 1;
        Some(Place {
            crowd: self.clone(),
            from,
        })
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let mut all = self.crowd.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(count) = all.get_mut(&self.from) {
            *count -= 1;
            // Addresses of strangers must not pile up.
            if *count == 0 {
                all.remove(&self.from);
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    Take,
    Drop,
    /// No game sends this much. End it.
    Flood,
}
/// Counts the packets of one connection by the second.
pub(crate) struct Meter {
    since: Instant,
    count: u32,
    most: u32,
}
impl Meter {
    /// Twice the ticks leaves room for what a bad network delivers at once.
    pub(crate) fn new(hz: u32, now: Instant) -> Self {
        Self {
            since: now,
            count: 0,
            most: hz * 2 + 60,
        }
    }
    pub(crate) fn packet(&mut self, now: Instant) -> Flow {
        if now.duration_since(self.since) >= Duration::from_secs(1) {
            (self.since, self.count) = (now, 0);
        }
        self.count += 1;
        match self.count {
            n if n <= self.most => Flow::Take,
            n if n <= self.most * 10 => Flow::Drop,
            _ => Flow::Flood,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_neighborhood_is_one_sender() {
        let of = |text: &str| neighborhood(text.parse().unwrap());
        assert_eq!(of("2001:db8:1:2:3::9"), of("2001:db8:1:2:ffff::1"));
        assert_ne!(of("2001:db8:1:2::9"), of("2001:db8:1:3::9"));
        assert_eq!(of("::ffff:192.0.2.7"), of("192.0.2.7"));
        assert_ne!(of("192.0.2.7"), of("192.0.2.8"));
        let crowd = Crowd::default();
        let (one, other) = (of("192.0.2.7"), of("192.0.2.8"));
        let first = crowd.enter(one, 2).unwrap();
        let _second = crowd.enter(one, 2).unwrap();
        assert!(crowd.enter(one, 2).is_none() && crowd.enter(other, 2).is_some());
        drop(first);
        assert!(crowd.enter(one, 2).is_some());
        drop(_second);
        assert!(crowd.0.lock().unwrap().is_empty());
    }
    #[test]
    fn a_game_passes_and_a_flood_ends() {
        let start = Instant::now();
        let mut meter = Meter::new(60, start);
        for i in 0..600 {
            let now = start + Duration::from_secs_f64(f64::from(i) / 60.);
            assert_eq!(meter.packet(now), Flow::Take);
        }
        let now = start + Duration::from_secs(20);
        let all: Vec<_> = (0..1801).map(|_| meter.packet(now)).collect();
        assert_eq!(all.iter().filter(|f| **f == Flow::Take).count(), 180);
        assert_eq!(all.last(), Some(&Flow::Flood));
        assert_eq!(meter.packet(now + Duration::from_secs(1)), Flow::Take);
    }
}
