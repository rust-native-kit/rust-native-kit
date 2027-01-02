use crate::{Error, Revision, SaveData, Slot};
use std::{
    io,
    sync::mpsc::{self, Receiver, SyncSender},
    thread::{self, JoinHandle},
};
type Reply = Result<Revision, Error>;
#[derive(Debug)]
struct Job<T> {
    data: T,
    expectation: Option<Option<Revision>>,
    reply: SyncSender<Reply>,
}
/// A caller owns the snapshot again on failure to enqueue. It may retry or
/// replace it with a newer state without blocking a frame on disk access.
#[derive(Debug)]
pub enum SubmitError<T> {
    Busy(T),
    Closed(T),
}
#[derive(Debug)]
pub struct Ticket(Receiver<Reply>);
fn lost() -> Error {
    Error::Io(io::Error::new(
        io::ErrorKind::BrokenPipe,
        "save worker stopped without replying",
    ))
}
impl Ticket {
    /// Consume a completion exactly once, then drop the ticket.
    pub fn poll(&self) -> Option<Reply> {
        match self.0.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(lost())),
        }
    }
    pub fn wait(self) -> Reply {
        self.0.recv().unwrap_or_else(|_| Err(lost()))
    }
}

/// One worker per active slot. The bounded queue preserves order. Dropping
/// the writer drains accepted work and joins the thread, so close it after
/// leaving the active frame loop. Outstanding tickets do not own the writer.
pub struct SaveWriter<T> {
    sender: Option<SyncSender<Job<T>>>,
    worker: Option<JoinHandle<()>>,
}
impl<T: SaveData + Send + 'static> SaveWriter<T> {
    pub fn new(slot: Slot<T>, capacity: usize) -> io::Result<Self> {
        if !(1..=64).contains(&capacity) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected 1 to 64 pending saves",
            ));
        }
        let (sender, receiver) = mpsc::sync_channel::<Job<T>>(capacity);
        let worker = thread::Builder::new()
            .name("rnkit-save".into())
            .spawn(move || {
                for job in receiver {
                    let result = match job.expectation {
                        Some(rev) => slot.write_if(rev, &job.data),
                        None => slot.write(&job.data),
                    };
                    let _ = job.reply.send(result);
                }
            })?;
        Ok(Self {
            sender: Some(sender),
            worker: Some(worker),
        })
    }
    pub fn submit(&self, data: T) -> Result<Ticket, SubmitError<T>> {
        self.queue(data, None)
    }
    pub fn submit_if(&self, rev: Option<Revision>, data: T) -> Result<Ticket, SubmitError<T>> {
        self.queue(data, Some(rev))
    }
    fn queue(
        &self,
        data: T,
        expectation: Option<Option<Revision>>,
    ) -> Result<Ticket, SubmitError<T>> {
        let Some(tx) = self.sender.as_ref() else {
            return Err(SubmitError::Closed(data));
        };
        let (reply, status) = mpsc::sync_channel(1);
        match tx.try_send(Job {
            data,
            expectation,
            reply,
        }) {
            Ok(()) => Ok(Ticket(status)),
            Err(mpsc::TrySendError::Full(job)) => Err(SubmitError::Busy(job.data)),
            Err(mpsc::TrySendError::Disconnected(job)) => Err(SubmitError::Closed(job.data)),
        }
    }
    pub fn close(mut self) -> io::Result<()> {
        self.finish()
    }
}
impl<T> SaveWriter<T> {
    fn finish(&mut self) -> io::Result<()> {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("save worker panicked"))?;
        }
        Ok(())
    }
}
impl<T> Drop for SaveWriter<T> {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}
