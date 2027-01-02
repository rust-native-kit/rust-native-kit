//! A pre-content fallback for standalone games. Use the native UI for
//! embedded games. This never renders into offscreen targets.
use super::RendererStartup;
use bevy::{
    camera::NormalizedRenderTarget,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        camera::ExtractedCamera,
        renderer::{RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue},
        view::ViewTarget,
    },
};
use rnkit_gpu::wgpu as gpu;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default)]
pub enum LoadingTheme {
    #[default]
    Azure,
    Blossom,
}

#[derive(Resource)]
pub(super) struct LoadingScreen {
    start: Instant,
    theme: LoadingTheme,
    state: Option<Pass>,
}
/// Cover the first window while warm_up() prepares the game. This small
/// pipeline uses no atlas, font, ECS scene, texture or async asset system.
/// Call once, after warm_up(), before the first update.
pub fn loading_screen(app: &mut App, theme: LoadingTheme) -> bool {
    if !app
        .world()
        .get_resource::<RendererStartup>()
        .is_some_and(|s| s.blocks_simulation())
    {
        return false;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return false;
    };
    if render.world().contains_resource::<LoadingScreen>() {
        return false;
    }
    render
        .insert_resource(LoadingScreen {
            start: Instant::now(),
            theme,
            state: None,
        })
        .add_systems(
            Render,
            prepare
                .in_set(RenderSystems::Prepare)
                .run_if(resource_exists::<LoadingScreen>),
        )
        .add_systems(
            RenderGraph,
            cover
                .in_set(RenderGraphSystems::Finish)
                .run_if(resource_exists::<LoadingScreen>),
        );
    app.world_mut()
        .resource_mut::<RendererStartup>()
        .expect_loading();
    true
}
struct Pass {
    format: gpu::TextureFormat,
    pipeline: gpu::RenderPipeline,
    buffer: gpu::Buffer,
    bindings: gpu::BindGroup,
}
impl Pass {
    fn new(device: &gpu::Device, format: gpu::TextureFormat) -> Self {
        let label = Some("RNKit startup cover");
        let shader = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label,
            source: gpu::ShaderSource::Wgsl(include_str!("curtain.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: gpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                buffers: &[],
                compilation_options: default(),
            },
            fragment: Some(gpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                targets: &[Some(format.into())],
                compilation_options: default(),
            }),
            depth_stencil: None,
            primitive: default(),
            multisample: default(),
            multiview_mask: None,
            cache: None,
        });
        let buffer = device.create_buffer(&gpu::BufferDescriptor {
            label,
            size: 16,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&gpu::BindGroupDescriptor {
            label,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self {
            format,
            pipeline,
            buffer,
            bindings,
        }
    }
}
/// Before the pipelines of the game keep every compiler busy. The usual format
/// of a window is only a guess, which `cover` checks.
fn prepare(
    mut config: ResMut<LoadingScreen>,
    views: Query<&ViewTarget>,
    device: Res<RenderDevice>,
) {
    if config.state.is_none() {
        let known = views.iter().find_map(ViewTarget::out_texture_view_format);
        let format = known.unwrap_or(gpu::TextureFormat::Bgra8UnormSrgb);
        config.state = Some(Pass::new(device.wgpu_device(), format));
    }
}
fn cover(
    mut config: ResMut<LoadingScreen>,
    mark: Res<RendererStartup>,
    views: Query<(&ViewTarget, &ExtractedCamera)>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut commands: Commands,
) {
    if mark.pipelines_ready().is_some() || mark.timed_out() {
        commands.remove_resource::<LoadingScreen>();
        return;
    }
    let Some((target, size, format)) = views.iter().find_map(|(target, camera)| {
        if !matches!(camera.target, Some(NormalizedRenderTarget::Window(_))) {
            return None;
        }
        Some((
            target,
            camera.physical_target_size?,
            target.out_texture_view_format()?,
        ))
    }) else {
        return;
    };
    let Some(mut output) = target.out_texture_color_attachment(None) else {
        return;
    };
    if size.min_element() == 0 {
        return;
    }
    output.ops.load = gpu::LoadOp::Clear(gpu::Color::BLACK);
    if config.state.as_ref().is_none_or(|s| s.format != format) {
        config.state = Some(Pass::new(device.wgpu_device(), format));
    }
    let pass = config.state.as_ref().unwrap();
    let params = [
        size.x as f32,
        size.y as f32,
        config.start.elapsed().as_secs_f32(),
        match config.theme {
            LoadingTheme::Azure => 0.,
            LoadingTheme::Blossom => 1.,
        },
    ];
    queue.write_buffer(&pass.buffer, 0, params.map(f32::to_ne_bytes).as_flattened());
    let mut encoder = device.create_command_encoder(&default());
    {
        let mut draw = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            label: Some("RNKit warm-up"),
            color_attachments: &[Some(output)],
            ..default()
        });
        draw.set_pipeline(&pass.pipeline);
        draw.set_bind_group(0, &pass.bindings, &[]);
        draw.draw(0..3, 0..1);
    }
    queue.submit([encoder.finish()]);
    mark.mark_loading();
}
