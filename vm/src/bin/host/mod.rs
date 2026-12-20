//! One window, with an isolated VM for each candidate. No shared guest memory.
//! A worker owns its module for exactly as long as the screen borrows it.
// Replay the same clock imports as the embedded app. The lab has no app APIs.
#[path = "../../../embedded/src/clock.rs"]
mod clock;

use rnkit_platform::Event;
use rnkit_renderer::Renderer;
use rnkit_vm::{
    Limits, Module,
    screen::{Error, Screen},
};
use rnkit_vm_bridge::controls::Controls;
use std::sync::mpsc::{self, Receiver, Sender};

enum Request {
    Snapshot,
    Input(Vec<u8>),
}

struct Guest {
    requests: Sender<Request>,
    responses: Receiver<Result<Vec<u8>, Error>>,
}

impl Guest {
    fn stage(module: Module, state: Vec<u8>) -> Result<(Self, Vec<u8>), String> {
        let (requests, rx) = mpsc::channel();
        let (tx, responses) = mpsc::channel();
        std::thread::Builder::new()
            .name("rnkit-vm-screen".into())
            .spawn(move || {
                // The linker rejects any other imports and verifies the clock signatures.
                let hosts = module
                    .imports()
                    .filter_map(|(from, name)| clock::resolve(from, name))
                    .collect();
                let mut screen = match Screen::resume_linked(
                    &module,
                    Limits::default(),
                    &state,
                    |_| true,
                    |_| {},
                    hosts,
                ) {
                    Ok(screen) => screen,
                    Err(error) => {
                        let _ = tx.send(Err(error));
                        return;
                    }
                };
                #[cfg(feature = "hybrid")]
                if module.native_coverage().0 > 0 {
                    eprintln!("Native blocks on first render: {}", screen.native_blocks());
                }
                let attachment = screen.attachment();
                if tx.send(screen.commands().map(<[u8]>::to_vec)).is_err() {
                    return;
                }
                while let Ok(request) = rx.recv() {
                    let result = match request {
                        Request::Snapshot => screen.snapshot(),
                        Request::Input(bytes) => {
                            screen.input(&attachment, &bytes).map(<[u8]>::to_vec)
                        }
                    };
                    if tx.send(result).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let guest = Self {
            requests,
            responses,
        };
        let first = guest.receive()?;
        Ok((guest, first))
    }

    fn receive(&self) -> Result<Vec<u8>, String> {
        self.responses
            .recv()
            .map_err(|_| "VM worker stopped")?
            .map_err(|e| match e {
                Error::InvalidBatch => "invalid guest memory range".into(),
                Error::InvalidState => "invalid state handoff or snapshot over 256 KiB".to_owned(),
                _ => format!("VM error: {e:?}"),
            })
    }

    fn request(&mut self, request: Request) -> Result<Vec<u8>, String> {
        self.requests
            .send(request)
            .map_err(|_| "VM worker stopped")?;
        self.receive()
    }
}

#[derive(Default)]
pub struct Session {
    controls: Controls,
    guest: Option<Guest>,
}

impl Session {
    pub fn install(&mut self, renderer: &mut impl Renderer, module: Module) -> Result<(), String> {
        let state = match &mut self.guest {
            None => Vec::new(),
            Some(guest) => guest.request(Request::Snapshot).unwrap_or_else(|error| {
                eprintln!("Unable to resume state ({error}). Mounting fresh.");
                Vec::new()
            }),
        };
        let (candidate, batch) = Guest::stage(module, state)?;
        self.controls.apply(renderer, &batch, true)?;
        self.guest = Some(candidate);
        Ok(())
    }

    pub fn window(
        &mut self,
        renderer: &mut impl Renderer,
        metrics: rnkit_layout::WindowMetrics,
    ) -> Result<(), String> {
        let Some(guest) = &mut self.guest else {
            return Ok(());
        };
        let bytes = rnkit_vm_bridge::Input::Window(metrics).bytes();
        let batch = guest.request(Request::Input(bytes))?;
        self.controls.apply(renderer, &batch, false)
    }

    pub fn event(&mut self, renderer: &mut impl Renderer, event: Event) -> Result<(), String> {
        let (Some(input), Some(guest)) = (self.controls.input(event), &mut self.guest) else {
            return Ok(());
        };
        let batch = guest.request(Request::Input(input.bytes()))?;
        self.controls.apply(renderer, &batch, false)
    }
}
