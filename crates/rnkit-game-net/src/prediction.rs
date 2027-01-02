use crate::{
    ClientInput, InputBatch, InputFrame, NetError, NetResult, Snapshot, StreamId, TickRate,
};
use std::collections::VecDeque;

/// Predict the controlled object only. The reducer must be deterministic and
/// free of effects such as sounds, awards and spawning external objects.
pub struct Prediction<I, S, F = fn(&mut S, &I, f32)> {
    stream: StreamId,
    rate: TickRate,
    advance: F,
    state: S,
    server_tick: u64,
    confirmed: u64,
    sent: u64,
    limit: usize,
    pending: VecDeque<InputFrame<I>>,
}

impl<I: ClientInput, S, F: Fn(&mut S, &I, f32)> Prediction<I, S, F> {
    /// Start a fresh prediction window from a full state, also on reconnect.
    pub fn new(initial: Snapshot<S>, rate: TickRate, limit: usize, advance: F) -> NetResult<Self> {
        if limit == 0 {
            return Err(NetError::Config);
        }
        Ok(Self {
            stream: initial.stream,
            rate,
            advance,
            state: initial.state,
            server_tick: initial.tick,
            confirmed: initial.acknowledged,
            sent: initial.acknowledged,
            limit,
            pending: VecDeque::new(),
        })
    }
    pub fn state(&self) -> &S {
        &self.state
    }
    pub fn server_tick(&self) -> u64 {
        self.server_tick
    }
    pub fn acknowledged(&self) -> u64 {
        self.confirmed
    }
    pub fn pending(&self) -> &VecDeque<InputFrame<I>> {
        &self.pending
    }

    /// The newest unconfirmed inputs as one packet. Send it once per tick over
    /// an unreliable channel, also while `predict` reports `Full`.
    /// [`LocalClient`](crate::LocalClient) already does this by itself.
    pub fn batch(&self) -> Option<InputBatch<I>> {
        InputBatch::new(self.pending.iter())
    }

    /// Never predict an input that cannot be retained for correction.
    pub fn predict(&mut self, input: I) -> NetResult<InputFrame<I>> {
        if self.pending.len() >= self.limit {
            return Err(NetError::Full);
        }
        if !input.valid() {
            return Err(NetError::Input);
        }
        let sequence = self.sent.checked_add(1).ok_or(NetError::Sequence)?;
        let frame = InputFrame {
            stream: self.stream,
            sequence,
            input,
        };
        (self.advance)(&mut self.state, &frame.input, self.rate.delta());
        self.pending.push_back(frame.clone());
        self.sent = sequence;
        Ok(frame)
    }

    /// Apply an authoritative correction and return the number of inputs
    /// replayed. Rejected snapshots leave the local prediction unchanged.
    pub fn reconcile(&mut self, mut next: Snapshot<S>) -> NetResult<usize> {
        if next.stream != self.stream {
            return Err(NetError::Disconnected);
        }
        if next.tick <= self.server_tick || next.acknowledged < self.confirmed {
            return Err(NetError::Stale);
        }
        if next.acknowledged > self.sent {
            return Err(NetError::Sequence);
        }
        while self
            .pending
            .front()
            .is_some_and(|f| f.sequence <= next.acknowledged)
        {
            self.pending.pop_front();
        }
        for frame in &self.pending {
            (self.advance)(&mut next.state, &frame.input, self.rate.delta());
        }
        self.state = next.state;
        self.confirmed = next.acknowledged;
        self.server_tick = next.tick;
        Ok(self.pending.len())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bracket<'a, T> {
    pub from: &'a T,
    pub to: &'a T,
    pub alpha: f32,
}
impl<'a, T> Bracket<'a, T> {
    pub fn interpolate<R>(self, blend: impl FnOnce(&'a T, &'a T, f32) -> R) -> R {
        blend(self.from, self.to, self.alpha)
    }
}

/// A compact time-ordered buffer for remote visual state. Sample in server
/// tick space, offset by the chosen interpolation delay. Clear on teleport.
pub struct History<T> {
    limit: usize,
    samples: VecDeque<(u64, T)>,
}
impl<T> History<T> {
    pub fn new(limit: usize) -> NetResult<Self> {
        if limit < 2 {
            return Err(NetError::Config);
        }
        Ok(Self {
            limit,
            samples: VecDeque::new(),
        })
    }
    pub fn oldest_tick(&self) -> Option<u64> {
        self.samples.front().map(|v| v.0)
    }
    pub fn latest_tick(&self) -> Option<u64> {
        self.samples.back().map(|v| v.0)
    }
    pub fn clear(&mut self) {
        self.samples.clear();
    }
    pub fn push(&mut self, tick: u64, state: T) -> NetResult<()> {
        if self.latest_tick().is_some_and(|t| t >= tick) {
            return Err(NetError::Stale);
        }
        if self.samples.len() == self.limit {
            self.samples.pop_front();
        }
        self.samples.push_back((tick, state));
        Ok(())
    }

    /// Fractional tick in [0, 1). Integer subtraction occurs before the
    /// floating point conversion, preserving sub-tick precision on long runs.
    pub fn sample(&self, tick: u64, fraction: f32) -> Option<Bracket<'_, T>> {
        if !(0.0..1.0).contains(&fraction) {
            return None;
        }
        let i = self.samples.partition_point(|(t, _)| *t <= tick);
        let (a, from) = self.samples.get(i.saturating_sub(1))?;
        let Some((b, to)) = self.samples.get(i) else {
            return Some(Bracket {
                from,
                to: from,
                alpha: 0.,
            });
        };
        if i == 0 {
            return Some(Bracket {
                from,
                to: from,
                alpha: 0.,
            });
        }
        let alpha = (((tick - a) as f64 + fraction as f64) / (b - a) as f64) as f32;
        Some(Bracket { from, to, alpha })
    }
}
