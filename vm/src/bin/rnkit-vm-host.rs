//! Private, local-only child of rnkit dev. One length-prefixed Wasm file per save.
#[cfg(target_os = "macos")]
mod host;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This preview requires macOS.");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
fn main() {
    use dispatch2::DispatchQueue;
    use host::Session;
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use rnkit_macos::{AppKit, Application};
    use rnkit_platform::EventSink;
    use rnkit_renderer::Renderer;
    use rnkit_vm::Module;
    use std::{
        cell::RefCell,
        io::Read,
        rc::{Rc, Weak},
    };

    struct Preview {
        renderer: AppKit,
        session: Session,
        generation: usize,
        metrics: Option<rnkit_layout::WindowMetrics>,
    }
    thread_local! {
        // The application owns the renderer. Avoid dropping its bindings after
        // their thread-local callback registries have already been destroyed.
        static WINDOW: RefCell<Weak<RefCell<Preview>>> = const { RefCell::new(Weak::new()) };
    }
    fn with_window(f: impl FnOnce(&mut Preview)) {
        if let Some(w) = WINDOW.with_borrow(Weak::upgrade) {
            f(&mut w.borrow_mut());
        }
    }
    let app = Application::new();
    let title = std::env::args().nth(1).unwrap_or_else(|| "RNKit VM".into());
    let window: rnkit_layout::WindowOptions = std::env::args()
        .nth(2)
        .map(|arg| serde_json::from_str(&arg).expect("invalid VM window options"))
        .unwrap_or_default();
    window.validate().expect("invalid window dimensions");
    let events = EventSink::new(|event| {
        DispatchQueue::main().exec_async(move || {
            with_window(|w| {
                if let Err(e) = w.session.event(&mut w.renderer, event) {
                    eprintln!("VM event failed: {e}. Save to reload.");
                }
            })
        });
    });
    let preview = Rc::new(RefCell::new(Preview {
        renderer: AppKit::new_with_window(&title, events, window),
        session: Session::default(),
        generation: 0,
        metrics: None,
    }));
    WINDOW.replace(Rc::downgrade(&preview));
    let _watch = preview.borrow().renderer.window_source().map(|source| {
        source.observe(Rc::new(|metrics| {
            DispatchQueue::main().exec_async(move || {
                with_window(|w| {
                    if w.metrics.replace(metrics) != Some(metrics)
                        && let Err(e) = w.session.window(&mut w.renderer, metrics)
                    {
                        eprintln!("VM window update failed: {e}");
                    }
                })
            })
        }))
    });

    std::thread::spawn(|| {
        let mut input = std::io::stdin().lock();
        let mut header = [0; 4];
        while input.read_exact(&mut header).is_ok() {
            let len = u32::from_le_bytes(header) as usize;
            if len == 0 || len > 16 * 1024 * 1024 {
                break;
            }
            let mut bytes = vec![0; len];
            if input.read_exact(&mut bytes).is_err() {
                break;
            }
            let module = match Module::compile(&bytes) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("VM compile failed: {e}");
                    println!("unsupported");
                    continue;
                }
            };
            DispatchQueue::main().exec_async(move || {
                with_window(|w| {
                    let result = w.session.install(&mut w.renderer, module).and_then(|()| {
                        if let Some(metrics) = w.metrics {
                            w.session.window(&mut w.renderer, metrics)?;
                        }
                        Ok(())
                    });
                    match result {
                        Ok(()) => {
                            if w.generation == 0 {
                                w.renderer.show();
                            }
                            w.generation += 1;
                            println!("ready");
                        }
                        Err(e) => {
                            eprintln!("VM update rejected: {e}");
                            println!("unsupported");
                        }
                    }
                })
            });
        }
        DispatchQueue::main().exec_async(|| {
            NSApplication::sharedApplication(MainThreadMarker::new().unwrap()).terminate(None);
        });
    });
    app.run();
}
