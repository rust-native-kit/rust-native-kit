//! Fixed tick playback for remote objects. The cursor has quarter-tick
//! precision even after many days of simulated time.
use crate::{Bracket, History, NetError, NetResult, TickRate};

/// Smooth remote motion without extrapolating or delaying local prediction.
///
/// Push the newest state when received, then call [`Self::advance`] once per
/// local simulation tick, including ticks without a new snapshot. Clear on
/// a teleport, stream replacement or change of owner. Never use this visual
/// clock to decide authoritative collisions, hits or gameplay timing.
///
/// ```
/// use rnkit_game_net::{Interpolation, TickRate};
/// let mut remote = Interpolation::new(TickRate::HZ_60, 20)?;
/// remote.push(90, 2.0_f32)?;
/// assert_eq!(*remote.advance().unwrap().from, 2.0);
/// remote.push(93, 5.0)?;
/// let point = remote.advance().unwrap().interpolate(|a,b,t| a+(b-a)*t);
/// assert!((2.0..=5.0).contains(&point));
/// # Ok::<(),rnkit_game_net::NetError>(())
/// ```
pub struct Interpolation<T> {
    history: History<T>,
    period: u64,
    reset_after: u64,
    next: Cursor,
    last: Option<Cursor>,
    since_packet: u64,
    regular: u8,
    held: u64,
    resets: u64,
}

#[derive(Default, Copy, Clone, PartialEq, Eq)]
struct Cursor {
    tick: u64,
    quarter: u8,
}
impl Cursor {
    fn at(tick: u64) -> Self {
        Self { tick, quarter: 0 }
    }

    fn approach(&mut self, latest: u64, quarters: u8) {
        let n = self.quarter + quarters;
        self.tick = self.tick.saturating_add(u64::from(n / 4));
        self.quarter = n % 4;
        if self.tick >= latest {
            *self = Self::at(latest);
        }
    }
}

impl<T> Interpolation<T> {
    /// Retains at most eight snapshots. A steady connection normally plays
    /// one snapshot interval behind receipt. Variable delay can add another
    /// interval while absorbing jitter. No `T: Clone` bound is needed.
    pub fn new(rate: TickRate, snapshot_hz: u32) -> NetResult<Self> {
        if snapshot_hz == 0 || snapshot_hz > rate.hz() {
            return Err(NetError::Config);
        }
        let period = u64::from(rate.hz().div_ceil(snapshot_hz));
        Ok(Self {
            history: History::new(8)?,
            period,
            reset_after: (4 * period).max(u64::from(rate.hz()).div_ceil(2)),
            next: Cursor::default(),
            last: None,
            since_packet: 0,
            regular: 0,
            held: 0,
            resets: 0,
        })
    }

    /// Discard samples and statistics for a new stream or a teleport.
    pub fn clear(&mut self) {
        self.history.clear();
        self.next = Cursor::default();
        self.last = None;
        self.since_packet = 0;
        self.regular = 0;
        self.held = 0;
        self.resets = 0;
    }

    /// Stale packets leave both the playback clock and the history unchanged.
    pub fn push(&mut self, tick: u64, state: T) -> NetResult<()> {
        if let Some(previous) = self.history.latest_tick() {
            if tick <= previous {
                return Err(NetError::Stale);
            }
            let gap = tick - previous;
            if tick - self.next.tick > self.reset_after {
                // Resume at a fresh authoritative position after a long
                // interruption. Don't draw a path through an absent span.
                self.history.clear();
                self.resets = self.resets.saturating_add(1);
                self.regular = 0;
            } else if gap == self.since_packet && gap <= self.period {
                self.regular = self.regular.saturating_add(1);
            } else {
                self.regular = 0;
            }
        }
        self.since_packet = 0;
        self.history.push(tick, state)?;
        // A burst can evict the original bracket before the next advance.
        let first = self.history.oldest_tick().expect("just pushed a sample");
        if self.next.tick < first {
            self.next = Cursor::at(first);
        }
        Ok(())
    }

    /// Return the current visual sample, then advance toward known server
    /// time. Long gaps may rebase. Otherwise the step is bounded to 2 ticks.
    pub fn advance(&mut self) -> Option<Bracket<'_, T>> {
        let latest = self.history.latest_tick()?;
        // When an interruption has completely drained the buffer, use
        // the newly arrived interval immediately. Replaying its first
        // endpoint here would unnecessarily freeze the display one more tick.
        if self.last == Some(self.next) && latest - self.next.tick > self.period {
            self.next.approach(latest, 4);
        }
        let cursor = self.next;
        if self.last == Some(cursor) {
            self.held = self.held.saturating_add(1);
        }
        self.last = Some(cursor);
        self.since_packet = self.since_packet.saturating_add(1);
        // Reduce any extra buffering gradually after twelve regular
        // publications. Use tick differences, never an absolute float clock.
        let gap = latest - cursor.tick;
        let soft = if self.regular >= 12 {
            self.period
        } else {
            self.period * 2
        };
        let quarters = if gap > self.period * 4 {
            8
        } else if gap > soft {
            5
        } else {
            4
        };
        self.next.approach(latest, quarters);
        self.history
            .sample(cursor.tick, f32::from(cursor.quarter) * 0.25)
    }

    /// Last sampled server tick and fraction, before integer-to-float conversion.
    pub fn playhead(&self) -> Option<(u64, f32)> {
        self.last.map(|p| (p.tick, f32::from(p.quarter) * 0.25))
    }

    /// Repeated samples, including initial buffering. Cleared by `clear`.
    pub fn held_ticks(&self) -> u64 {
        self.held
    }

    /// Automatic rebases after very large gaps since the last `clear`.
    pub fn resets(&self) -> u64 {
        self.resets
    }
}
