//! One owner per world. The I/O budget and logical texture budget are
//! independent. Old and new images are charged together until replacement.
//! Installing into Assets<Image> schedules, but does not fence, a GPU upload.
use crate::{AssetId, AssetStream, Bundle, Payload, Request, StreamBudget, Transfer};
use bevy::{
    asset::{Assets, Handle},
    image::Image,
    prelude::Resource,
};
use std::{
    collections::BTreeMap,
    io::{self, Read, Seek},
};

struct InFlight {
    ticket: Request,
    size: usize,
}
#[derive(Clone)]
struct Version {
    key: String,
    size: usize,
    extent: [u32; 2],
}
pub struct PackedImage {
    handle: Handle<Image>,
    live: Option<Version>,
    desired: [u32; 2],
    inflight: Option<InFlight>,
}
impl PackedImage {
    pub fn handle(&self) -> &Handle<Image> {
        &self.handle
    }
    pub fn extent(&self) -> [u32; 2] {
        self.live.as_ref().map_or(self.desired, |v| v.extent)
    }
    pub fn installed(&self) -> bool {
        self.live.is_some()
    }
    pub fn loading(&self) -> bool {
        self.inflight.is_some()
    }
    pub fn fingerprint(&self) -> Option<&str> {
        self.live.as_ref().map(|v| v.key.as_str())
    }
    fn reserved(&self) -> usize {
        self.live.as_ref().map_or(0, |v| v.size) + self.inflight.as_ref().map_or(0, |v| v.size)
    }
}

#[derive(Resource)]
pub struct ImageBank {
    stream: AssetStream,
    slots: BTreeMap<AssetId, PackedImage>,
    limit: usize,
    reserved: usize,
    budget: StreamBudget,
}
fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}
impl ImageBank {
    pub fn start<R: Read + Seek + Send + 'static>(
        bundle: Bundle<R>,
        budget: StreamBudget,
        texture_bytes: usize,
    ) -> io::Result<Self> {
        Ok(Self {
            stream: AssetStream::start(bundle, budget)?,
            slots: BTreeMap::new(),
            limit: texture_bytes,
            reserved: 0,
            budget,
        })
    }
    pub fn index(&self) -> &crate::bundle::Index {
        self.stream.index()
    }
    pub fn get(&self, id: &str) -> Option<&PackedImage> {
        self.slots.get(id)
    }
    pub fn pending(&self) -> usize {
        self.stream.pending()
    }
    pub fn staging_bytes(&self) -> usize {
        self.stream.reserved_bytes()
    }
    /// Logical, decoded bytes pinned or about to be installed by this bank.
    /// External handle copies, driver padding and deferred frees are separate.
    pub fn reserved_bytes(&self) -> usize {
        self.reserved
    }
    /// Switch the source of future requests. Previously installed handles
    /// remain valid until explicitly released or replaced, one ID at a time.
    pub fn set_source<R: Read + Seek + Send + 'static>(
        &mut self,
        bundle: Bundle<R>,
    ) -> io::Result<()> {
        if self.pending() != 0 {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "pending image loads",
            ));
        }
        self.stream = AssetStream::start(bundle, self.budget)?;
        Ok(())
    }
    /// Repeating this request shares a handle. If the source changed, the
    /// existing image remains installed while its replacement is decoded.
    pub fn request(&mut self, images: &Assets<Image>, id: &str) -> io::Result<Handle<Image>> {
        let r = self
            .index()
            .get(id)
            .ok_or_else(|| invalid(format!("missing image {id}")))?;
        let Payload::Rgba8 { width, height, .. } = r.payload else {
            return Err(invalid(format!("expected RGBA image {id}")));
        };
        if let Some(slot) = self.get(id)
            && (slot.loading() || slot.fingerprint() == Some(&r.fingerprint))
        {
            return Ok(slot.handle.clone());
        }
        let size = r.size as usize;
        if size > self.limit - self.reserved {
            return Err(io::Error::new(
                io::ErrorKind::OutOfMemory,
                format!(
                    "{id} needs {size} bytes, {} available",
                    self.limit - self.reserved
                ),
            ));
        }
        let ticket = self.stream.request(id).map_err(|e| {
            let kind = match e {
                crate::RequestError::Cancelled | crate::RequestError::Busy => {
                    io::ErrorKind::WouldBlock
                }
                crate::RequestError::Closed => io::ErrorKind::BrokenPipe,
                _ => io::ErrorKind::InvalidData,
            };
            io::Error::new(kind, format!("image {id} ({e})"))
        })?;
        let slot = self
            .slots
            .entry(ticket.id.clone())
            .or_insert_with(|| PackedImage {
                handle: images.reserve_handle(),
                live: None,
                desired: [width, height],
                inflight: None,
            });
        slot.desired = [width, height];
        slot.inflight = Some(InFlight { ticket, size });
        self.reserved += size;
        Ok(slot.handle.clone())
    }
    /// Install complete images on the ECS thread before render extraction.
    /// Callers can report individual failures and retry the same ID.
    pub fn pump(
        &mut self,
        images: &mut Assets<Image>,
        frame: StreamBudget,
        mut failed: impl FnMut(&AssetId, io::Error),
    ) -> io::Result<Transfer> {
        let Self {
            slots,
            stream,
            reserved,
            ..
        } = self;
        let index = stream.shared_index();
        stream.drain(frame, |ready| {
            let id = &ready.request.id;
            let Some(slot) = slots.get_mut(id) else {
                return;
            };
            let Some(inflight) = slot.inflight.take() else {
                return;
            };
            debug_assert_eq!(inflight.ticket, ready.request);
            let result = ready
                .result
                .and_then(|data| data.into_image())
                .and_then(|image| {
                    images
                        .insert(slot.handle.id(), image)
                        .map_err(|e| invalid(e.to_string()))
                });
            match result {
                Ok(()) => {
                    let r = index.get(id.as_str()).expect("validated request");
                    if let Some(old) = slot.live.replace(Version {
                        key: r.fingerprint.clone(),
                        size: inflight.size,
                        extent: slot.desired,
                    }) {
                        *reserved -= old.size;
                    }
                }
                Err(e) => {
                    *reserved -= inflight.size;
                    if slot.live.is_none() {
                        slots.remove(id);
                    }
                    failed(id, e);
                }
            }
        })
    }
    pub fn release(&mut self, id: &str) -> bool {
        if let Some(slot) = self.slots.remove(id) {
            self.reserved -= slot.reserved();
            if let Some(work) = slot.inflight {
                self.stream.cancel(&work.ticket);
            }
            true
        } else {
            false
        }
    }
    pub fn clear(&mut self) {
        for slot in self.slots.values() {
            if let Some(work) = &slot.inflight {
                self.stream.cancel(&work.ticket);
            }
        }
        self.slots.clear();
        self.reserved = 0;
    }
}
