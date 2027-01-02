use crate::{Error, Loaded, Revision, SaveData, SaveWriter, Slot, Ticket};
use std::{io, sync::Mutex};

/// One in-flight write and one pending snapshot. Rapid changes collapse to
/// the newest state. Use SaveWriter directly if *every* version must commit.
/// All disk work after opening runs off the game thread until teardown.
pub struct Checkpoints<T: SaveData + Send + 'static> {
    writer: SaveWriter<T>,
    ticket: Option<Mutex<Ticket>>,
    latest: Option<T>,
    revision: Option<Revision>,
    stopped: bool,
}
impl<T: SaveData + Send + 'static> Checkpoints<T> {
    /// Open once, before entering the game. This reads at most two bounded files.
    pub fn open(slot: Slot<T>) -> Result<(Self, Option<Loaded<T>>), Error> {
        let current = slot.load()?;
        let revision = current.as_ref().map(|v| v.revision);
        Ok((
            Self {
                writer: SaveWriter::new(slot, 1)?,
                ticket: None,
                latest: None,
                revision,
                stopped: false,
            },
            current,
        ))
    }
    pub fn revision(&self) -> Option<Revision> {
        self.revision
    }
    pub fn pending(&self) -> bool {
        self.ticket.is_some() || self.latest.is_some()
    }
    pub fn stopped(&self) -> bool {
        self.stopped
    }
    pub fn submit(&mut self, value: T) -> Result<(), Error> {
        self.latest = Some(value);
        self.poll().map(|_| ())
    }
    /// Call once per frame. Errors stop the writer to protect conflicting
    /// state on disk. Reopen explicitly to resolve an error.
    pub fn poll(&mut self) -> Result<Option<Revision>, Error> {
        if self.stopped {
            return Err(Error::Io(io::Error::other("checkpoint stream stopped")));
        }
        let mut committed = None;
        if let Some(ticket) = self.ticket.as_mut() {
            let Some(result) = ticket.get_mut().unwrap_or_else(|p| p.into_inner()).poll() else {
                return Ok(None);
            };
            self.ticket = None;
            committed = Some(self.accept(result)?);
        }
        self.send()?;
        Ok(committed)
    }
    fn accept(&mut self, result: Result<Revision, Error>) -> Result<Revision, Error> {
        match result {
            Ok(rev) => {
                self.revision = Some(rev);
                Ok(rev)
            }
            Err(e) => {
                self.stopped = true;
                Err(e)
            }
        }
    }
    fn send(&mut self) -> Result<(), Error> {
        if let Some(snapshot) = self.latest.take() {
            match self.writer.submit_if(self.revision, snapshot) {
                Ok(t) => self.ticket = Some(Mutex::new(t)),
                Err(_) => {
                    self.stopped = true;
                    return Err(Error::Io(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "checkpoint worker unavailable",
                    )));
                }
            }
        }
        Ok(())
    }
    /// Final synchronous barrier for shutdown or OS suspension.
    pub fn flush(&mut self) -> Result<(), Error> {
        if self.stopped {
            return Err(Error::Io(io::Error::other("checkpoint stream stopped")));
        }
        while self.pending() {
            if let Some(t) = self.ticket.take() {
                self.accept(t.into_inner().unwrap_or_else(|p| p.into_inner()).wait())?;
            }
            self.send()?;
        }
        Ok(())
    }
}
impl<T: SaveData + Send + 'static> Drop for Checkpoints<T> {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
