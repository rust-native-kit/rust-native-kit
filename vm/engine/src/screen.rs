//! Host side of the Reader command ABI. One instance per logical screen.
//! Only local, trusted modules without host imports are accepted.
use crate::{Instance, Limits, Module, Trap, Unary, Value};
use std::{ops::Range, sync::Arc};

/// Keep this with the controls that were built from one full batch. A view
/// ID alone cannot distinguish controls from two successive attachments.
#[derive(Clone)]
pub struct Attachment(Arc<()>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Guest(Trap),
    InvalidBatch,
    InvalidState,
    StaleAttachment,
    ReservedId,
    Failed,
}

impl From<Trap> for Error {
    fn from(e: Trap) -> Self {
        Self::Guest(e)
    }
}

// Limit the optional local development handoff independently of Wasm memory.
const MAX_STATE: usize = 256 * 1024;

pub struct Screen<'a> {
    vm: Instance<'a>,
    run: Unary<'a, i64, i64>,
    attachment: Attachment,
    batch: Option<Range<usize>>,
    limits: Limits,
}

// The guest limits its own text. Never trust the length of a broken one.
const MAX_OUTPUT: usize = 1024 * 1024;
fn output(vm: &mut Instance<'_>) -> Vec<u8> {
    let Ok(Some(Value::I64(word))) = vm.call("take_output", &[]) else {
        return Vec::new();
    };
    let len = (word as u64 >> 32) as usize;
    vm.memory()
        .get(word as u32 as usize..)
        .and_then(|m| m.get(..len.min(MAX_OUTPUT)))
        .map(<[u8]>::to_vec)
        .unwrap_or_default()
}

impl<'a> Screen<'a> {
    /// Observe this instance from another thread without borrowing guest memory.
    #[cfg(feature = "sampling")]
    pub fn sampler(&self) -> crate::sampling::Sampler<'a> {
        self.vm.sampler.clone()
    }

    #[cfg(feature = "hybrid")]
    pub fn native_blocks(&self) -> u64 {
        self.vm.native_blocks()
    }

    /// Start in isolation. The caller checks the initial command format
    /// before installing any native controls or side effects.
    pub fn open(
        module: &'a Module,
        limits: Limits,
        accept: impl FnOnce(&[u8]) -> bool,
    ) -> Result<Self, Error> {
        Self::resume(module, limits, &[], accept)
    }

    /// Restore a bounded, guest-defined snapshot into a fresh instance before
    /// its first render. The host never copies a heap, handles or callbacks.
    pub fn resume(
        module: &'a Module,
        limits: Limits,
        state: &[u8],
        accept: impl FnOnce(&[u8]) -> bool,
    ) -> Result<Self, Error> {
        Self::resume_with(module, limits, state, accept, |_| {})
    }

    /// Like [`Self::resume`]. Also report what the guest printed, including a
    /// panic message when its first render failed.
    pub fn resume_with(
        module: &'a Module,
        limits: Limits,
        state: &[u8],
        accept: impl FnOnce(&[u8]) -> bool,
        print: impl FnMut(&[u8]),
    ) -> Result<Self, Error> {
        Self::resume_linked(module, limits, state, accept, print, Vec::new())
    }

    /// Like [`Self::resume_with`], for a guest that calls functions of its
    /// host. `hosts` answers [`Module::imports`], one for each and in order.
    pub fn resume_linked(
        module: &'a Module,
        limits: Limits,
        state: &[u8],
        accept: impl FnOnce(&[u8]) -> bool,
        mut print: impl FnMut(&[u8]),
        hosts: Vec<crate::Host>,
    ) -> Result<Self, Error> {
        let run = module.unary("run_event")?;
        let mut vm = module.link(limits, hosts)?;
        #[cfg(any(target_os = "ios", target_os = "android"))]
        if module.0.exports.contains_key("__rnkit_mobile_drawer") {
            vm.call(
                "__rnkit_mobile_drawer",
                &[Value::I32(i32::from(cfg!(target_os = "android")))],
            )?;
        }
        #[cfg(target_os = "ios")]
        if module.0.exports.contains_key("__rnkit_system_tabs") {
            vm.call("__rnkit_system_tabs", &[])?;
        }
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        if module.0.exports.contains_key("__rnkit_browser_history") {
            vm.call("__rnkit_browser_history", &[])?;
        }
        if !state.is_empty() {
            // Register constructors compiled into the new guest. The snapshot
            // contains data only, never function indices from the previous VM.
            let mut registrations = module
                .0
                .exports
                .keys()
                .filter(|s| s.starts_with("__rnkit_route::"));
            for name in registrations.by_ref().take(1024) {
                if vm.call(name, &[])?.is_some() {
                    return Err(Error::InvalidState);
                }
            }
            if registrations.next().is_some() {
                return Err(Error::InvalidState);
            }
            if state.len() > MAX_STATE {
                return Err(Error::InvalidState);
            }
            let alloc = module.unary::<i32, i32>("prepare_state")?;
            let offset = alloc.call(&mut vm, state.len() as i32)? as u32 as usize;
            vm.memory_mut()
                .get_mut(offset..)
                .and_then(|m| m.get_mut(..state.len()))
                .ok_or(Error::InvalidState)?
                .copy_from_slice(state);
        }
        let descriptor = run.call(&mut vm, 0);
        print(&output(&mut vm));
        let descriptor = descriptor?;
        let mut screen = Self {
            vm,
            run,
            limits,
            attachment: Attachment(Arc::new(())),
            batch: None,
        };
        screen.publish(descriptor, true)?;
        if !accept(screen.commands()?) {
            return Err(Error::InvalidBatch);
        }
        Ok(screen)
    }

    /// Optional guest export with its own buffer, separate from the current UI batch.
    pub fn snapshot(&mut self) -> Result<Vec<u8>, Error> {
        self.batch.as_ref().ok_or(Error::Failed)?;
        let word = match self.vm.call("save_state", &[]) {
            Ok(Some(Value::I64(word))) => word as u64,
            Ok(_) => return Err(Error::Guest(Trap::Signature)),
            Err(Trap::UnknownExport) => return Err(Error::Guest(Trap::UnknownExport)),
            Err(e) => {
                self.batch = None;
                return Err(e.into());
            }
        };
        let len = (word >> 32) as usize;
        if len > MAX_STATE {
            return Err(Error::InvalidState);
        }
        self.vm
            .memory()
            .get(word as u32 as usize..)
            .and_then(|m| m.get(..len))
            .map(<[u8]>::to_vec)
            .ok_or(Error::InvalidState)
    }

    /// What the guest printed since the last call. A guest that trapped can
    /// still hand over its panic message.
    pub fn output(&mut self) -> Vec<u8> {
        output(&mut self.vm)
    }

    /// Only commit a candidate after startup, first render and acceptance.
    /// A successful replacement starts fresh. Reattach to retain guest state.
    pub fn replace(
        &mut self,
        module: &'a Module,
        accept: impl FnOnce(&[u8]) -> bool,
    ) -> Result<(), Error> {
        *self = Self::open(module, self.limits, accept)?;
        Ok(())
    }

    pub fn attachment(&self) -> Attachment {
        self.attachment.clone()
    }

    /// Borrows guest memory only until the next mutable call.
    pub fn commands(&self) -> Result<&[u8], Error> {
        let range = self.batch.clone().ok_or(Error::Failed)?;
        Ok(&self.vm.memory()[range])
    }

    pub fn press(&mut self, attachment: &Attachment, id: u64) -> Result<&[u8], Error> {
        if !Arc::ptr_eq(&attachment.0, &self.attachment.0) {
            return Err(Error::StaleAttachment);
        }
        if id == 0 {
            return Err(Error::ReservedId);
        }
        // A trap may leave guest memory partially mutated. Never reuse
        // the previous batch or send more events to such an instance.
        self.batch.take().ok_or(Error::Failed)?;
        let descriptor = self.run.call(&mut self.vm, id as i64)?;
        self.publish(descriptor, false)?;
        self.commands()
    }

    /// A variable-length interaction (text commit, pointer batch or scroll).
    /// Never let a queued action cross a screen replacement.
    pub fn input(&mut self, attachment: &Attachment, bytes: &[u8]) -> Result<&[u8], Error> {
        if !Arc::ptr_eq(&attachment.0, &self.attachment.0) {
            return Err(Error::StaleAttachment);
        }
        if bytes.len() > 4 * 1024 * 1024 {
            return Err(Error::InvalidBatch);
        }
        self.batch.take().ok_or(Error::Failed)?;
        let Some(Value::I32(ptr)) = self
            .vm
            .call("prepare_input", &[Value::I32(bytes.len() as i32)])?
        else {
            return Err(Error::Guest(Trap::Signature));
        };
        self.vm
            .memory_mut()
            .get_mut(ptr as u32 as usize..)
            .and_then(|m| m.get_mut(..bytes.len()))
            .ok_or(Error::InvalidBatch)?
            .copy_from_slice(bytes);
        let Some(Value::I64(word)) = self.vm.call("input", &[])? else {
            return Err(Error::Guest(Trap::Signature));
        };
        self.publish(word, false)?;
        self.commands()
    }

    /// Rebuild native controls from the same guest without resetting state.
    pub fn reconnect(&mut self) -> Result<&[u8], Error> {
        let old = self.batch.take().ok_or(Error::Failed)?;
        let descriptor = match self.vm.call("reconnect", &[]) {
            Ok(Some(Value::I64(word))) => word,
            Err(Trap::UnknownExport) => {
                self.batch = Some(old);
                return Err(Error::Guest(Trap::UnknownExport));
            }
            Err(e) => return Err(e.into()),
            _ => return Err(Error::Guest(Trap::Signature)),
        };
        self.publish(descriptor, true)?;
        self.attachment = Attachment(Arc::new(()));
        self.commands()
    }

    fn publish(&mut self, descriptor: i64, full: bool) -> Result<(), Error> {
        let start = descriptor as u32 as usize;
        let len = (descriptor as u64 >> 32) as usize;
        let end = start.checked_add(len).ok_or(Error::InvalidBatch)?;
        if (full && len == 0) || end > self.vm.memory().len() {
            return Err(Error::InvalidBatch);
        }
        self.batch = Some(start..end);
        Ok(())
    }
}
