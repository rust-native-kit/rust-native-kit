//! The part of the renderer that puts small pictures together.
use super::*;
use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{Core2d, Core2dSystems, FullscreenShader, prepass::ViewPrepassTextures},
    diagnostic::FrameCount,
    platform::collections::HashMap,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
        camera::TemporalJitter,
        diagnostic::RecordDiagnostics,
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        sync_world::RenderEntity,
        texture::GpuImage,
        view::ViewTarget,
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// All shaders of the pass are compiled, so that it can start at any time.
#[derive(Resource, Clone, Default)]
pub(super) struct Ready(Arc<AtomicBool>);
impl Ready {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

const MEMORY: TextureFormat = TextureFormat::Rgba16Float;

#[derive(ShaderType, Clone, Copy, Default)]
struct Frame {
    small: Vec2,
    full: Vec2,
    jitter: Vec2,
    keep: f32,
    memory: f32,
}

/// [`Screen`] with entities of the render world.
#[derive(Component)]
struct View {
    eye: Entity,
    image: AssetId<Image>,
    steady: bool,
}

struct Past {
    size: UVec2,
    views: [TextureView; 2],
    write: usize,
    /// The frame in which it was written. A gap means that it is outdated.
    frame: Option<u32>,
}
#[derive(Resource)]
struct Upscaler {
    shader: Handle<Shader>,
    vertex: VertexState,
    sampler: Sampler,
    steady: BindGroupLayoutDescriptor,
    plain: BindGroupLayoutDescriptor,
    pipelines: HashMap<(TextureFormat, bool), CachedRenderPipelineId>,
    uniform: UniformBuffer<Frame>,
    past: Option<Past>,
}

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "upscale.wgsl");
    let ready = Ready::default();
    app.insert_resource(ready.clone());
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render
        .insert_resource(ready)
        .add_systems(RenderStartup, init)
        .add_systems(ExtractSchedule, extract)
        .add_systems(
            Render,
            (
                jitter.in_set(RenderSystems::PrepareViews),
                prepare.in_set(RenderSystems::PrepareResources),
            ),
        )
        .add_systems(Core2d, draw.in_set(Core2dSystems::EarlyPostProcess));
}

fn init(
    mut commands: Commands,
    device: Res<RenderDevice>,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    let color = || texture_2d(TextureSampleType::Float { filterable: true });
    let smooth = || sampler(SamplerBindingType::Filtering);
    let stage = ShaderStages::FRAGMENT;
    let mut upscaler = Upscaler {
        shader: load_embedded_asset!(assets.as_ref(), "upscale.wgsl"),
        vertex: fullscreen.to_vertex_state(),
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        steady: BindGroupLayoutDescriptor::new(
            "scene_upscale_steady",
            &BindGroupLayoutEntries::sequential(
                stage,
                (
                    uniform_buffer::<Frame>(false),
                    color(),
                    smooth(),
                    color(),
                    color(),
                    texture_depth_2d(),
                ),
            ),
        ),
        plain: BindGroupLayoutDescriptor::new(
            "scene_upscale_plain",
            &BindGroupLayoutEntries::sequential(
                stage,
                (uniform_buffer::<Frame>(false), color(), smooth()),
            ),
        ),
        pipelines: HashMap::default(),
        uniform: UniformBuffer::default(),
        past: None,
    };
    // The format of a camera without a wide color range.
    for steady in [false, true] {
        upscaler.pipeline(&cache, TextureFormat::Rgba8UnormSrgb, steady);
    }
    commands.insert_resource(upscaler);
}

impl Upscaler {
    fn pipeline(
        &mut self,
        cache: &PipelineCache,
        format: TextureFormat,
        steady: bool,
    ) -> CachedRenderPipelineId {
        *self.pipelines.entry((format, steady)).or_insert_with(|| {
            let mut targets = vec![Some(format.into())];
            if steady {
                targets.push(Some(MEMORY.into()));
            }
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("scene_upscale".into()),
                layout: vec![if steady { &self.steady } else { &self.plain }.clone()],
                vertex: self.vertex.clone(),
                fragment: Some(FragmentState {
                    shader: self.shader.clone(),
                    entry_point: Some(if steady { "steady" } else { "plain" }.into()),
                    targets,
                    ..default()
                }),
                ..default()
            })
        })
    }
}

fn extract(
    mut commands: Commands,
    screens: Extract<Query<(RenderEntity, &Screen)>>,
    eyes: Extract<Query<RenderEntity, With<SceneEye>>>,
) {
    for (entity, screen) in &screens {
        if let Ok(eye) = eyes.get(screen.eye) {
            commands.entity(entity).insert(View {
                eye,
                image: screen.image.id(),
                steady: screen.steady,
            });
        }
    }
}

/// Places in a pixel that cover it evenly after any number of frames.
fn halton(mut index: u32, base: u32) -> f32 {
    let (mut result, mut part) = (0., 1.);
    while index > 0 {
        part /= base as f32;
        result += part * (index % base) as f32;
        index /= base;
    }
    result
}

fn jitter(
    frame: Res<FrameCount>,
    screens: Query<&View>,
    mut eyes: Query<(&mut TemporalJitter, &bevy::render::camera::ExtractedCamera)>,
    targets: Query<&bevy::render::camera::ExtractedCamera, With<View>>,
) {
    for view in screens.iter().filter(|v| v.steady) {
        let Ok((mut jitter, eye)) = eyes.get_mut(view.eye) else {
            continue;
        };
        let height = |camera: &bevy::render::camera::ExtractedCamera| {
            camera.physical_target_size.map_or(1., |s| s.y as f32)
        };
        let ratio = targets.iter().map(height).fold(1., f32::max) / height(eye).max(1.);
        // Each pixel of the full picture is seen about eight times.
        let count = (8. * ratio * ratio).ceil().clamp(8., 64.) as u32;
        let index = frame.0 % count + 1;
        jitter.offset = vec2(halton(index, 2), halton(index, 3)) - 0.5;
    }
}

fn prepare(
    cache: Res<PipelineCache>,
    ready: Res<Ready>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    frame: Res<FrameCount>,
    mut upscaler: ResMut<Upscaler>,
    screens: Query<(&View, &ViewTarget, &bevy::render::camera::ExtractedCamera)>,
    eyes: Query<&TemporalJitter>,
    images: Res<RenderAssets<GpuImage>>,
) {
    let upscaler = &mut *upscaler;
    if let Ok((view, target, camera)) = screens.single() {
        upscaler.pipeline(&cache, target.main_texture_format(), view.steady);
        let full = camera.physical_target_size.unwrap_or(UVec2::ONE);
        let small = images
            .get(view.image)
            .map_or(UVec2::ONE, |image| image.size_2d());
        if view.steady && upscaler.past.as_ref().is_none_or(|p| p.size != full) {
            let make = || {
                device
                    .create_texture(&TextureDescriptor {
                        label: Some("scene_upscale_past"),
                        size: Extent3d {
                            width: full.x,
                            height: full.y,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: TextureDimension::D2,
                        format: MEMORY,
                        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&TextureViewDescriptor::default())
            };
            upscaler.past = Some(Past {
                size: full,
                views: [make(), make()],
                write: 0,
                frame: None,
            });
        }
        let mut keep = 0.;
        if let Some(past) = &mut upscaler.past {
            keep = f32::from(past.frame == Some(frame.0.wrapping_sub(1)));
            past.write ^= 1;
            past.frame = view.steady.then_some(frame.0);
        }
        let ratio = full.y as f32 / small.y.max(1) as f32;
        upscaler.uniform.set(Frame {
            small: small.as_vec2(),
            full: full.as_vec2(),
            jitter: eyes.get(view.eye).map_or(Vec2::ZERO, |j| j.offset),
            keep,
            memory: (6. * ratio * ratio).clamp(8., 24.),
        });
        upscaler.uniform.write_buffer(&device, &queue);
    } else {
        // Free the memory of a full picture.
        upscaler.past = None;
    }
    let done = upscaler
        .pipelines
        .values()
        .all(|id| cache.get_render_pipeline(*id).is_some());
    ready.0.store(done, Ordering::Relaxed);
}

fn draw(
    view: ViewQuery<(&View, &ViewTarget)>,
    eyes: Query<&ViewPrepassTextures>,
    images: Res<RenderAssets<GpuImage>>,
    upscaler: Res<Upscaler>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (view, target) = view.into_inner();
    let key = (target.main_texture_format(), view.steady);
    let (Some(pipeline), Some(picture), Some(uniform)) = (
        upscaler
            .pipelines
            .get(&key)
            .and_then(|id| cache.get_render_pipeline(*id)),
        images.get(view.image),
        upscaler.uniform.binding(),
    ) else {
        return;
    };
    let past = upscaler.past.as_ref();
    let layers = eyes
        .get(view.eye)
        .ok()
        .and_then(|t| Some((t.motion_vectors.as_ref()?, t.depth.as_ref()?)));
    let group = if view.steady {
        let (Some(past), Some((motion, depth))) = (past, layers) else {
            return;
        };
        ctx.render_device().create_bind_group(
            "scene_upscale_steady",
            &cache.get_bind_group_layout(&upscaler.steady),
            &BindGroupEntries::sequential((
                uniform,
                &picture.texture_view,
                &upscaler.sampler,
                &past.views[past.write ^ 1],
                &motion.texture.default_view,
                &depth.texture.default_view,
            )),
        )
    } else {
        ctx.render_device().create_bind_group(
            "scene_upscale_plain",
            &cache.get_bind_group_layout(&upscaler.plain),
            &BindGroupEntries::sequential((uniform, &picture.texture_view, &upscaler.sampler)),
        )
    };
    let write = |view| {
        Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })
    };
    let output = target.post_process_write();
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let mut attachments = vec![write(output.destination)];
    if let Some(past) = past.filter(|_| view.steady) {
        attachments.push(write(&past.views[past.write]));
    }
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("scene_upscale"),
        color_attachments: &attachments,
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = diagnostics.pass_span(&mut pass, "scene_upscale");
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
}
