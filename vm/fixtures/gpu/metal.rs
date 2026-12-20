//! A resizable Metal drawing pad for the hot reload integration check.
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::NSView as View;
use objc2_quartz_core::CAMetalLayer;
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIView as View;
#[cfg(target_os = "ios")]
use rust_native::ios::{native_with_cleanup, watch_pointer, watch_size};
#[cfg(target_os = "macos")]
use rust_native::macos::{native_with_cleanup, watch_pointer, watch_size};
use rust_native::{PointerBatch, ReloadGuard, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

const W: u32 = 320;
const H: u32 = 192;

struct Stroke {
    brush: u32,
    points: Vec<[u32; 2]>,
}

struct Contact {
    id: u64,
    stroke: Stroke,
    _hold: ReloadGuard,
}

#[derive(Default)]
struct Page {
    lines: Vec<Stroke>,
    redo: Vec<Stroke>,
    zoomed: bool,
    previous: Option<([u32; 2], Vec<u8>)>,
}

// A document can outlive a surface. In particular, keep the device and
// pipeline here so replacing a toolbar never recompiles the shader.
struct Editor {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    page: RefCell<Page>,
    mounts: Cell<u32>,
}

impl Editor {
    fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let info = adapter.get_info();
        assert_eq!(info.backend, wgpu::Backend::Metal);
        eprintln!("Metal device: {}", info.name);
        // The iOS simulator exposes 15 inter-stage variables. The pad
        // uses only the vertex position and fits the downlevel limits.
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_defaults(),
            ..Default::default()
        }))
        .unwrap();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                r#"
                @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                    let corners = array(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3));
                    return vec4f(corners[i], 0, 1);
                }
                @fragment fn fs() -> @location(0) vec4f {
                    return vec4f(0.05, 0.27, 0.9, 1);
                }
            "#
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::TextureFormat::Bgra8Unorm.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            instance,
            adapter,
            device,
            queue,
            pipeline,
            page: RefCell::default(),
            mounts: Cell::new(0),
        }
    }
}

struct Mount {
    // Drop the surface before releasing the layer it was created from.
    surface: wgpu::Surface<'static>,
    layer: Retained<CAMetalLayer>,
    view: Retained<View>,
    editor: Rc<Editor>,
    brush: Cell<u32>,
    input: NativeProp<u32>,
    contact: RefCell<Option<Contact>>,
    size: Cell<[u32; 2]>,
    frame: RefCell<Vec<u8>>,
}

thread_local! {
    // The test driver borrows the current mount, never owns it.
    static ACTIVE: RefCell<Weak<Mount>> = RefCell::default();
    // Start measuring when the VM is ready. The initial native app can
    // already have yielded its view to the first interpreted screen.
    static CLEANUPS: Cell<Option<u32>> = const { Cell::new(None) };
}

pub fn sheet(brush: NativeProp<u32>, document: String) -> Native {
    let input = brush.clone();
    native_with_cleanup(move |mtm| {
        assert!(ACTIVE.with_borrow(Weak::upgrade).is_none());
        let editor = input.session(&document, Editor::new);
        let view = View::new(mtm);
        let layer = CAMetalLayer::new();
        #[cfg(target_os = "macos")]
        {
            view.setLayer(Some(&layer));
            view.setWantsLayer(true);
        }
        #[cfg(target_os = "ios")]
        {
            let mut frame = view.bounds();
            frame.size.width = W.into();
            frame.size.height = H.into();
            layer.setFrame(frame);
            view.layer().addSublayer(&layer);
        }
        let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(
            Retained::as_ptr(&layer).cast_mut().cast(),
        );
        // SAFETY: This is a live CAMetalLayer. Mount retains it on the main
        // thread until after its surface has been dropped.
        let surface = unsafe { editor.instance.create_surface_unsafe(target) }.unwrap();
        let mut config = surface.get_default_config(&editor.adapter, W, H).unwrap();
        config.format = wgpu::TextureFormat::Bgra8Unorm;
        config.usage |= wgpu::TextureUsages::COPY_SRC;
        surface.configure(&editor.device, &config);
        editor.mounts.set(editor.mounts.get() + 1);
        let mount = Rc::new(Mount {
            view: view.clone(),
            surface,
            layer,
            editor,
            brush: Cell::new(0),
            input: input.clone(),
            contact: RefCell::default(),
            size: Cell::new([W, H]),
            frame: RefCell::default(),
        });
        ACTIVE.with_borrow_mut(|slot| *slot = Rc::downgrade(&mount));
        let weak = Rc::downgrade(&mount);
        let pointer = watch_pointer(&view, true, move |batch| {
            if let Some(mount) = weak.upgrade() {
                mount.pointer(batch);
            }
        });
        let weak = Rc::downgrade(&mount);
        let layout = watch_size(&view, move |size, _scale| {
            if let Some(mount) = weak.upgrade() {
                // Use one texel per point for deterministic readback across displays.
                mount.resize(size.width.round() as u32, size.height.round() as u32);
            }
        });
        (view, move || {
            drop(pointer);
            drop(layout);
            drop(mount);
            CLEANUPS.set(CLEANUPS.get().map(|n| n + 1));
        })
    })
    .bind_native(
        move || brush.get(),
        |_: &View, value| {
            let mount = ACTIVE.with_borrow(Weak::upgrade).unwrap();
            mount.brush.set(*value);
            // The initial binding must paint the restored page without user input.
            mount.frame.replace(mount.draw(&mount.editor.page.borrow()));
        },
    )
}

pub fn inspect(command: u8) -> String {
    let cleanups = CLEANUPS.get().unwrap_or_default();
    CLEANUPS.set(Some(cleanups));
    let mount = ACTIVE.with_borrow(Weak::upgrade).unwrap();
    let editor = &mount.editor;
    assert!(mount.view.window().is_some());
    #[cfg(target_os = "macos")]
    assert!(std::ptr::eq(&*mount.view.layer().unwrap(), &**mount.layer));
    #[cfg(target_os = "ios")]
    assert!(std::ptr::eq(
        &*mount.view.layer(),
        &*mount.layer.superlayer().unwrap()
    ));
    // Split the sequence over input turns so edits can land between them.
    #[cfg(target_os = "ios")]
    let point = |phase, x| {
        PointerEvent::new(7, PointerKind::Pen, phase, x, 16., x as f64).with_pressure(0.75)
    };
    match command {
        #[cfg(target_os = "macos")]
        5..=7 => mount.mouse(command),
        #[cfg(target_os = "ios")]
        5 => mount.pointer(point(PointerPhase::Down, 16.).into()),
        #[cfg(target_os = "ios")]
        6 => mount.pointer(
            vec![
                point(PointerPhase::Move, 47.),
                point(PointerPhase::Move, 79.),
            ]
            .into(),
        ),
        #[cfg(target_os = "ios")]
        7 => mount.pointer(point(PointerPhase::Up, 111.).into()),
        8 => {
            let id = mount.contact.borrow().as_ref().unwrap().id;
            mount.pointer(
                PointerEvent::new(
                    id,
                    PointerKind::Pen,
                    PointerPhase::Cancel,
                    f32::NAN,
                    f32::NAN,
                    120.,
                )
                .into(),
            );
        }
        9 => {
            mount.turn();
            return "turn requested".into();
        }
        _ => {}
    }
    let mut page = editor.page.borrow_mut();
    match command {
        0 | 5..=8 => {}
        1 => {
            let y = 16 + 24 * page.lines.len() as u32;
            page.lines.push(Stroke {
                brush: mount.brush.get(),
                points: vec![[16, y], [111, y]],
            });
            page.redo.clear();
        }
        2 => page.zoomed = !page.zoomed,
        3 => {
            if let Some(line) = page.lines.pop() {
                page.redo.push(line)
            }
        }
        4 => {
            if let Some(line) = page.redo.pop() {
                page.lines.push(line)
            }
        }
        _ => unreachable!(),
    }
    // A read only inspects what the new mount has already presented.
    if (1..=4).contains(&command) {
        mount.frame.replace(mount.draw(&page));
    }
    let pixels = mount.frame.borrow();
    let [w, h] = mount.size.get();
    assert_eq!(pixels.len(), (w * h * 4) as usize);
    if command == 0
        && let Some((size, previous)) = &page.previous
        && *size == [w, h]
    {
        assert!(*pixels == *previous, "a redraw changed the document pixels");
    }
    let ink = pixels.chunks_exact(4).filter(|p| p[2] < 128).count();
    let first = pixels.chunks_exact(4).position(|p| p[2] < 128).unwrap_or(0);
    page.previous = Some(([w, h], pixels.clone()));
    let contact = mount.contact.borrow();
    let pending = contact.as_ref().map_or(0, |c| c.stroke.points.len());
    let points = page.lines.last().map_or(0, |line| line.points.len());
    format!(
        "lines={} redo={} zoom={} ink={ink} first={first} brush={} mounts={} cleanups={} pending={pending} points={points} size={w}x{h}",
        page.lines.len(),
        page.redo.len(),
        if page.zoomed { 2 } else { 1 },
        mount.brush.get(),
        editor.mounts.get(),
        cleanups
    )
}

impl Mount {
    #[cfg(target_os = "macos")]
    fn mouse(&self, command: u8) {
        use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType as M};
        let window = self.view.window().unwrap();
        let rect = self.view.convertRect_toView(self.view.bounds(), None);
        let recognizers = self.view.gestureRecognizers();
        assert_eq!(recognizers.count(), 1);
        let recognizer = recognizers.objectAtIndex(0);
        let send = |kind, x: f64| {
            let mut point = rect.origin;
            point.x += x;
            point.y += rect.size.height - 16.;
            let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind, point, NSEventModifierFlags::empty(), x / 1000., window.windowNumber(),
                None, x as isize, 1, 1.
            ).unwrap();
            // Avoid taking focus from the developer's window.
            match kind {
                M::LeftMouseDown => recognizer.mouseDown(&event),
                M::LeftMouseDragged => recognizer.mouseDragged(&event),
                M::LeftMouseUp => recognizer.mouseUp(&event),
                _ => unreachable!(),
            }
        };
        match command {
            5 => send(M::LeftMouseDown, 16.),
            6 => {
                send(M::LeftMouseDragged, 47.);
                send(M::LeftMouseDragged, 79.);
            }
            7 => send(M::LeftMouseUp, 111.),
            _ => unreachable!(),
        }
    }

    fn pointer(&self, batch: PointerBatch) {
        let mut page = self.editor.page.borrow_mut();
        page.previous = None;
        let mut active = self.contact.borrow_mut();
        for p in batch.as_ref() {
            use PointerPhase::*;
            if p.phase == Down && active.is_none() {
                *active = Some(Contact {
                    id: p.id,
                    stroke: Stroke {
                        brush: self.brush.get(),
                        points: vec![],
                    },
                    _hold: self.input.hold_reload(),
                });
            }
            let Some(contact) = active.as_mut().filter(|c| c.id == p.id) else {
                continue;
            };
            if p.phase == Cancel {
                active.take();
                continue;
            }
            if matches!(p.phase, Down | Move | Up) && p.x.is_finite() && p.y.is_finite() {
                let (x, y) = if page.zoomed {
                    ((p.x - 12.) / 2., (p.y - 8.) / 2.)
                } else {
                    (p.x, p.y)
                };
                contact
                    .stroke
                    .points
                    .push([x.clamp(0., 8192.) as u32, y.clamp(0., 8192.) as u32]);
            }
            if p.phase == Up {
                let done = active.take().unwrap();
                if !done.stroke.points.is_empty() {
                    page.lines.push(done.stroke);
                    page.redo.clear();
                }
            }
        }
        drop(active);
        self.frame.replace(self.draw(&page));
    }

    fn resize(&self, width: u32, height: u32) {
        if width == 0 || height == 0 || self.size.get() == [width, height] {
            return;
        }
        self.size.set([width, height]);
        #[cfg(target_os = "ios")]
        self.layer.setFrame(self.view.bounds());
        let mut config = self
            .surface
            .get_default_config(&self.editor.adapter, width, height)
            .unwrap();
        config.format = wgpu::TextureFormat::Bgra8Unorm;
        config.usage |= wgpu::TextureUsages::COPY_SRC;
        self.surface.configure(&self.editor.device, &config);
        self.frame.replace(self.draw(&self.editor.page.borrow()));
        eprintln!("Metal resized to {width}x{height}");
    }

    #[cfg(target_os = "macos")]
    fn turn(&self) {
        let window = self.view.window().unwrap();
        let mut size = window.contentView().unwrap().bounds().size;
        size.width = if size.width < 1100. { 1171. } else { 927. };
        size.height = if size.width > 1100. { 563. } else { 721. };
        window.setContentSize(size);
    }

    #[cfg(target_os = "ios")]
    fn turn(&self) {
        use objc2::AnyThread;
        use objc2_ui_kit::{
            UIInterfaceOrientationMask as Mask, UIWindowSceneGeometryPreferencesIOS as Preferences,
        };
        let window = self.view.window().unwrap();
        let size = window.bounds().size;
        let target = if size.width < size.height {
            Mask::LandscapeRight
        } else {
            Mask::Portrait
        };
        let prefs = Preferences::initWithInterfaceOrientations(Preferences::alloc(), target);
        let report = block2::RcBlock::new(|error: std::ptr::NonNull<objc2_foundation::NSError>| {
            // SAFETY: UIKit lends its error for the duration of this callback.
            eprintln!("Rotation refused: {:?}", unsafe { error.as_ref() });
        });
        window
            .windowScene()
            .unwrap()
            .requestGeometryUpdateWithPreferences_errorHandler(&prefs, Some(&report));
    }

    fn draw(&self, page: &Page) -> Vec<u8> {
        let [w, h] = self.size.get();
        let Editor {
            device,
            queue,
            pipeline,
            ..
        } = &*self.editor;
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => panic!("no drawable for the mounted Metal view"),
        };
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            let (scale, x, y) = if page.zoomed { (2, 12, 8) } else { (1, 0, 0) };
            let active = self.contact.borrow();
            for line in page.lines.iter().chain(active.iter().map(|c| &c.stroke)) {
                // One vertical brush stamp per point along the segment.
                for (i, &[px, py]) in line.points.iter().enumerate() {
                    let [ax, ay] = line.points[i.saturating_sub(1)];
                    let steps = ax.abs_diff(px).max(ay.abs_diff(py)).max(1);
                    for step in 0..=steps {
                        let left = x + (ax * (steps - step) + px * step) / steps * scale;
                        let top = y + (ay * (steps - step) + py * step) / steps * scale;
                        if left < w && top < h {
                            pass.set_scissor_rect(
                                left,
                                top,
                                scale.min(w - left),
                                (line.brush * scale).min(h - top),
                            );
                            pass.draw(0..3, 0..1);
                        }
                    }
                }
            }
        }
        let stride = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        // Read the actual drawable before presentation. Only this test waits
        // for a frame on the UI thread.
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (stride * h).into(),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            frame.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(h),
                },
            },
            frame.texture.size(),
        );
        queue.submit([encoder.finish()]);
        queue.present(frame);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for row in data.chunks_exact(stride as usize) {
            pixels.extend_from_slice(&row[..(w * 4) as usize]);
        }
        pixels
    }
}
