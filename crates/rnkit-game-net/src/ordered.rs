use crate::{NetError, NetResult, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// The ID is per authenticated account and logical sequence, not per socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request<T> {
    pub id: u64,
    pub body: T,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt<R> {
    pub id: u64,
    pub result: R,
}

/// Bounded idempotency for ordered RPCs. Keep this object on the authority
/// across reconnects. Persist the transaction result and high-water mark
/// atomically in the application if effects must survive process restarts.
pub struct Receipts<R> {
    limit: usize,
    last: u64,
    entries: VecDeque<Receipt<R>>,
}
impl<R> Receipts<R> {
    pub fn new(limit: usize) -> NetResult<Self> {
        if limit == 0 {
            return Err(NetError::Config);
        }
        Ok(Self {
            limit,
            last: 0,
            entries: VecDeque::new(),
        })
    }
    pub fn last_id(&self) -> u64 {
        self.last
    }
    /// Include business errors in R so retries return exactly that decision.
    pub fn apply<T>(
        &mut self,
        request: Request<T>,
        perform: impl FnOnce(T) -> R,
    ) -> NetResult<&Receipt<R>> {
        let id = request.id;
        if id == 0 {
            return Err(NetError::Sequence);
        }
        if id <= self.last {
            let age = usize::try_from(self.last - id).map_err(|_| NetError::Stale)?;
            return self
                .entries
                .len()
                .checked_sub(1)
                .and_then(|v| v.checked_sub(age))
                .and_then(|i| self.entries.get(i))
                .ok_or(NetError::Stale);
        }
        if self.last.checked_add(1) != Some(id) {
            return Err(NetError::Sequence);
        }
        let result = perform(request.body);
        if self.entries.len() == self.limit {
            self.entries.pop_front();
        }
        self.entries.push_back(Receipt { id, result });
        self.last = id;
        Ok(self.entries.back().expect("just inserted a receipt"))
    }
}

/// Per connection, retain at most one visual snapshot while ordered traffic
/// applies explicit back pressure. Remove an item only after send succeeds.
pub struct Outbox<R, S> {
    stream: crate::StreamId,
    reliable: VecDeque<R>,
    limit: usize,
    snapshot: Option<Snapshot<S>>,
    last_tick: Option<u64>,
    replaced: u64,
}
impl<R, S> Outbox<R, S> {
    pub fn new(stream: crate::StreamId, limit: usize) -> NetResult<Self> {
        if limit == 0 {
            return Err(NetError::Config);
        }
        Ok(Self {
            stream,
            limit,
            reliable: VecDeque::new(),
            snapshot: None,
            last_tick: None,
            replaced: 0,
        })
    }
    /// Return ownership when the sender has to retry, slow or disconnect.
    pub fn enqueue(&mut self, message: R) -> Result<(), R> {
        if self.reliable.len() >= self.limit {
            return Err(message);
        }
        self.reliable.push_back(message);
        Ok(())
    }
    pub fn publish(&mut self, snapshot: Snapshot<S>) -> NetResult<()> {
        if self.stream != snapshot.stream {
            return Err(NetError::Disconnected);
        }
        if self.last_tick.is_some_and(|tick| snapshot.tick <= tick) {
            return Err(NetError::Stale);
        }
        self.last_tick = Some(snapshot.tick);
        if self.snapshot.replace(snapshot).is_some() {
            self.replaced = self.replaced.saturating_add(1);
        }
        Ok(())
    }
    pub fn pending(&self) -> usize {
        self.reliable.len() + usize::from(self.snapshot.is_some())
    }
    pub fn replaced(&self) -> u64 {
        self.replaced
    }
    pub fn front(&self) -> Option<&R> {
        self.reliable.front()
    }
    pub fn pop(&mut self) -> Option<R> {
        self.reliable.pop_front()
    }
    pub fn snapshot(&self) -> Option<&Snapshot<S>> {
        self.snapshot.as_ref()
    }
    pub fn take_snapshot(&mut self) -> Option<Snapshot<S>> {
        self.snapshot.take()
    }
}
