//! A fixed-size Metal drawing pad for the hot reload integration check.
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::NSView as View;
use objc2_quartz_core::CAMetalLayer;
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIView as View;
#[cfg(target_os = "ios")]
use rust_native::ios::native_with_cleanup;
#[cfg(target_os = "macos")]
use rust_native::macos::native_with_cleanup;
use rust_native::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

const W: u32 = 320;
const H: u32 = 192;

#[derive(Default)]
struct Page {
    lines: Vec<u32>,
    redo: Vec<u32>,
    zoomed: bool,
    previous: Option<Vec<u8>>,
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
            frame: RefCell::default(),
        });
        ACTIVE.with_borrow_mut(|slot| *slot = Rc::downgrade(&mount));
        (view, move || {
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
    let mut page = editor.page.borrow_mut();
    match command {
        0 => {}
        1 => {
            page.lines.push(mount.brush.get());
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
    if command != 0 {
        mount.frame.replace(mount.draw(&page));
    }
    let pixels = mount.frame.borrow();
    assert_eq!(pixels.len(), (W * H * 4) as usize);
    if command == 0
        && let Some(previous) = &page.previous
    {
        assert!(*pixels == *previous, "a redraw changed the document pixels");
    }
    let ink = pixels.chunks_exact(4).filter(|p| p[2] < 128).count();
    let first = pixels.chunks_exact(4).position(|p| p[2] < 128).unwrap_or(0);
    page.previous = Some(pixels.clone());
    format!(
        "lines={} redo={} zoom={} ink={ink} first={first} brush={} mounts={} cleanups={}",
        page.lines.len(),
        page.redo.len(),
        if page.zoomed { 2 } else { 1 },
        mount.brush.get(),
        editor.mounts.get(),
        cleanups
    )
}

impl Mount {
    fn draw(&self, page: &Page) -> Vec<u8> {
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
            for (i, width) in page.lines.iter().enumerate() {
                let top = y + (16 + i as u32 * 24) * scale;
                if top >= H {
                    break;
                }
                pass.set_scissor_rect(
                    x + 16 * scale,
                    top,
                    96 * scale,
                    (width * scale).min(H - top),
                );
                pass.draw(0..3, 0..1);
            }
        }
        // Read the actual drawable before presentation. Only this test waits
        // for a frame on the UI thread.
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (W * H * 4).into(),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            frame.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(W * 4),
                    rows_per_image: Some(H),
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
        buffer.slice(..).get_mapped_range().unwrap().to_vec()
    }
}
