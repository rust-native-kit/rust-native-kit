//! Preview a local RNKit app in its real platform host. One owned module and
//! one borrowed screen per generation, including single-threaded browsers.
use rnkit_platform::Event;
use rnkit_renderer::Renderer;
use rnkit_runtime::preview::{self, Session};
use rnkit_vm_bridge::{Input, controls::Controls};
use rnkit_vm_engine::{Limits, Module, screen::Screen};
use std::{cell::Cell, rc::Rc};

self_cell::self_cell! {
    struct Guest {
        owner: Module,
        #[not_covariant]
        dependent: Screen,
    }
}
struct Preview {
    views: Controls,
    active: Option<Guest>,
    staged: Option<Guest>,
    edits: Option<Vec<u8>>,
    health: Option<Rc<Cell<Option<bool>>>>,
}
impl Preview {
    fn input(&mut self, r: &mut dyn Renderer, input: Input) -> Result<bool, String> {
        let guest = self.active.as_mut().ok_or("no VM screen")?;
        let result = guest.with_dependent_mut(|_, screen| {
            let token = screen.attachment();
            let batch = screen
                .input(&token, &input.bytes())
                .map_err(|e| format!("{e:?}"))?;
            let changed = !rnkit_vm_bridge::decode(batch)?.is_empty();
            if changed {
                self.views.apply(r, batch, false)?;
            }
            Ok(changed)
        });
        if result.is_err()
            && let Some(health) = &self.health
        {
            health.set(Some(false));
            self.active = None;
        }
        result
    }
}
impl Session for Preview {
    fn failed(&self) -> bool {
        self.health.as_ref().is_some_and(|h| h.get() == Some(false))
    }
    fn stage(&mut self, image: &[u8]) -> Result<(), String> {
        let module = Module::load(image)?;
        let state = self
            .active
            .as_mut()
            .map(|guest| {
                guest.with_dependent_mut(|_, screen| screen.snapshot().unwrap_or_default())
            })
            .unwrap_or_default();
        let candidate = Guest::try_new(module, |m| {
            Screen::resume(m, Limits::default(), &state, |bytes| {
                self.views.accepts(bytes)
            })
        })
        .map_err(|e| format!("guest startup failed: {e:?}"))?;
        self.edits = None;
        self.staged = Some(candidate);
        Ok(())
    }
    fn properties(&mut self, body: &[u8]) -> Result<(), String> {
        let guest = self.active.as_mut().ok_or("no VM screen")?;
        let bytes = Input::Properties(body.to_vec()).bytes();
        self.edits = Some(guest.with_dependent_mut(|_, screen| {
            let batch = screen
                .input(&screen.attachment(), &bytes)
                .map_err(|e| format!("{e:?}"))?;
            rnkit_vm_bridge::decode(batch)?;
            Ok::<_, String>(batch.to_vec())
        })?);
        Ok(())
    }
    fn install(&mut self, r: &mut dyn Renderer) -> Result<(), String> {
        if let Some(edits) = self.edits.take() {
            return self.views.apply(r, &edits, false);
        }
        let candidate = self.staged.take().ok_or("no staged guest")?;
        let installed = candidate.with_dependent(|_, screen| {
            self.views
                .apply(r, screen.commands().map_err(|e| format!("{e:?}"))?, true)
        });
        if let Some(health) = &self.health {
            health.set(Some(installed.is_ok()));
        }
        installed?;
        self.active = Some(candidate);
        Ok(())
    }
    fn event(&mut self, r: &mut dyn Renderer, event: Event) -> Result<(), String> {
        if let Some(input) = self.views.input(event) {
            self.input(r, input)?;
        }
        Ok(())
    }
    fn resize(
        &mut self,
        r: &mut dyn Renderer,
        metrics: rnkit_layout::WindowMetrics,
    ) -> Result<(), String> {
        self.input(r, Input::Window(metrics)).map(|_| ())
    }
    fn back(&mut self, r: &mut dyn Renderer) -> bool {
        self.input(r, Input::Back).unwrap_or(false)
    }
    fn close(&mut self, r: &mut dyn Renderer) {
        self.views.clear(r);
    }
}

#[cfg(all(feature = "dev", debug_assertions))]
pub fn register() {
    preview::register(|ids| {
        Box::new(Preview {
            views: Controls::with_ids(ids),
            active: None,
            staged: None,
            edits: None,
            health: None,
        })
    });
}

/// The caller authenticates the artifact before invoking this function.
/// Preflight in isolation, before taking ownership of a native window.
#[doc(hidden)]
pub fn launch(image: &[u8], health: Rc<Cell<Option<bool>>>) -> Result<(), String> {
    let mut app = Preview {
        views: Controls::default(),
        active: None,
        staged: None,
        edits: None,
        health: Some(health),
    };
    app.stage(image)?;
    preview::queue(Box::new(move |ids| {
        app.views = Controls::with_ids(ids);
        Box::new(app)
    }))
}
