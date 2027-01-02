//! The WinUI panel and the DirectX surface live on the creating apartment.
//! A Bevy image remains stable across presents. The final copy stays on the
//! GPU, so no CPU readback or references to previous DXGI buffers survive
//! a resize. Render targets owned by the game are left alone.
use bevy::{
    camera::CameraUpdateSystems,
    prelude::*,
    render::{
        RenderApp,
        render_asset::RenderAssets,
        renderer::{RenderAdapter, RenderDevice, RenderInstance, RenderQueue},
        texture::GpuImage,
    },
};
use rnkit_gpu::NativeImageTarget;
use rust_native::windows::sdk::Microsoft::UI::Xaml::Controls::SwapChainPanel;
use std::ffi::c_void;
use windows_core::{HRESULT, Interface, Result};
use windows_dxgi::Win32::Graphics::Dxgi::{DXGI_MATRIX_3X2_F, IDXGISwapChain2};

#[cfg(test)]
mod tests;

/// Bevy has one pixel density for both axes. Preserve local coordinates even
/// when a XAML ancestor is stretched. XAML applies that stretch at composition.
pub(super) fn render_extent(size: Vec2, scale: Vec2) -> (UVec2, f32) {
    let density = scale.max_element();
    ((size * density).round().as_uvec2().max(UVec2::ONE), density)
}

fn density_matrix(density: f32) -> Result<DXGI_MATRIX_3X2_F> {
    let inverse = density.recip();
    if !inverse.is_finite() || inverse <= 0. {
        return Err(error("Invalid WinUI game surface density"));
    }
    Ok(DXGI_MATRIX_3X2_F {
        _11: inverse,
        _22: inverse,
        ..Default::default()
    })
}

fn set_density(chain: &IDXGISwapChain2, density: f32) -> Result<()> {
    let matrix = density_matrix(density)?;
    // SAFETY: The chain is a live composition swap chain. DXGI copies the
    // finite, positive, axis-aligned matrix before returning on this thread.
    unsafe { chain.SetMatrixTransform(&matrix) }.map_err(error)?;
    #[cfg(debug_assertions)]
    {
        let mut applied = DXGI_MATRIX_3X2_F::default();
        // SAFETY: Query the same live chain into a valid local destination.
        unsafe { chain.GetMatrixTransform(&mut applied) }.map_err(error)?;
        if applied != matrix {
            return Err(error(
                "DXGI did not apply the requested game surface density",
            ));
        }
    }
    Ok(())
}

windows_core::imp::define_interface!(
    NativePanel,
    NativePanelVtbl,
    0x63aad0b8_7c24_40ff_85a8_640d944cc325
);
#[repr(C)]
pub struct NativePanelVtbl {
    base: windows_core::IUnknown_Vtbl,
    set_swap_chain: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
}

fn error(s: impl std::fmt::Display) -> windows_core::Error {
    windows_core::Error::new(HRESULT(0x80004005u32 as i32), s.to_string())
}

// Bevy 0.20 shares the adapter and device with the main world, but installs
// RenderInstance only in RenderApp. A missing resource must propagate as a
// mount error, since a panic cannot unwind across the WinUI host boundary.
fn render_world(app: &App) -> Result<&World> {
    app.get_sub_app(RenderApp)
        .map(|render| render.world())
        .ok_or_else(|| error("WinUI game view requires a Bevy RenderApp"))
}

fn required<T: Resource>(world: &World) -> Result<&T> {
    world.get_resource::<T>().ok_or_else(|| {
        error(format!(
            "WinUI game view requires {}",
            std::any::type_name::<T>()
        ))
    })
}

fn renderer(app: &App) -> Result<(&RenderInstance, &RenderAdapter)> {
    let render = render_world(app)?;
    Ok((required(render)?, required(render)?))
}

pub struct Surface {
    panel: NativePanel,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    requested: UVec2,
    applied_scale: Option<f32>,
    reconfigure: bool,
    generation: u64,
}
impl Surface {
    pub fn new(panel: &SwapChainPanel, app: &mut App) -> Result<Self> {
        let native = panel.cast::<NativePanel>()?;
        let (instance, adapter) = renderer(app)?;
        // SAFETY: This is the queried native panel interface, never the
        // WinRT IInspectable pointer. wgpu's DX12 implementation takes its
        // own reference. We also hold the panel through explicit detachment.
        let surface = unsafe {
            instance
                .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::SwapChainPanel(native.as_raw()))
        }
        .map_err(error)?;
        let mut config = surface
            .get_default_config(adapter, 1, 1)
            .ok_or_else(|| error("No compatible WinUI swap chain"))?;
        let caps = surface.get_capabilities(adapter);
        if !caps.usages.contains(wgpu::TextureUsages::COPY_DST) {
            return Err(error("DX12 surface cannot accept a GPU copy"));
        }
        config.format = caps
            .formats
            .iter()
            .copied()
            .find(|v| {
                matches!(
                    v,
                    wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
                )
            })
            .or_else(|| {
                caps.formats.iter().copied().find(|v| {
                    matches!(
                        v,
                        wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
                    )
                })
            })
            .ok_or_else(|| error("Unsupported swap chain format"))?;
        config.usage = wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::RENDER_ATTACHMENT;
        config.present_mode = wgpu::PresentMode::Fifo;
        config.desired_maximum_frame_latency = 2;
        let mut image = Image::new_target_texture(1, 1, config.format.add_srgb_suffix(), None);
        image.texture_descriptor.usage |= wgpu::TextureUsages::COPY_SRC;
        let texture = app
            .world_mut()
            .get_resource_mut::<Assets<Image>>()
            .ok_or_else(|| error("Missing image assets for WinUI"))?
            .add(image);
        app.insert_resource(NativeImageTarget { texture, scale: 1. })
            .add_systems(
                PostUpdate,
                NativeImageTarget::redirect.before(CameraUpdateSystems),
            );
        Ok(Self {
            panel: native,
            surface,
            config,
            requested: UVec2::ZERO,
            applied_scale: None,
            reconfigure: true,
            generation: 0,
        })
    }
    pub fn resize(&mut self, app: &mut App, pixels: UVec2, scale: f32) -> Result<()> {
        let world = app.world_mut();
        let limit = required::<RenderDevice>(world)?
            .limits()
            .max_texture_dimension_2d;
        if pixels.min_element() == 0 || pixels.max_element() > limit {
            return Err(error("Invalid game surface extent"));
        }
        let mut target = world
            .get_resource_mut::<NativeImageTarget>()
            .ok_or_else(|| error("Missing WinUI image target"))?;
        if target.scale != scale || self.requested != pixels {
            target.scale = scale;
        }
        let texture = target.texture.clone();
        if self.requested != pixels {
            let mut images = world
                .get_resource_mut::<Assets<Image>>()
                .ok_or_else(|| error("Missing image assets for WinUI"))?;
            let mut image = images
                .get_mut(&texture)
                .ok_or_else(|| error("Missing game render target"))?;
            image.resize(wgpu::Extent3d {
                width: pixels.x,
                height: pixels.y,
                depth_or_array_layers: 1,
            });
            self.requested = pixels;
            self.reconfigure = true;
        }
        if self.reconfigure {
            self.config.width = pixels.x;
            self.config.height = pixels.y;
            let device = required::<RenderDevice>(world)?;
            self.surface.configure(device.wgpu_device(), &self.config);
            self.generation = self.generation.wrapping_add(1);
            self.reconfigure = false;
            self.applied_scale = None;
        }
        if self.applied_scale != Some(scale) {
            // SAFETY: Called on the owning UI thread after configure and
            // before acquire. No buffer access or queue operations. Both
            // references are dropped before any later configure or present.
            let hal = unsafe { self.surface.as_hal::<wgpu::hal::api::Dx12>() }
                .ok_or_else(|| error("WinUI requires a DX12 surface"))?;
            let chain = hal
                .swap_chain()
                .ok_or_else(|| error("Missing WinUI swap chain"))?;
            set_density(&chain, scale)?;
            self.applied_scale = Some(scale);
        }
        Ok(())
    }
    /// A newly allocated target can be in the render extraction queue.
    pub fn present(&mut self, app: &mut App) -> Result<bool> {
        let target = required::<NativeImageTarget>(app.world())?;
        let render = render_world(app)?;
        let Some(image) = required::<RenderAssets<GpuImage>>(render)?.get(&target.texture) else {
            return Ok(false);
        };
        if image.texture.width() != self.requested.x || image.texture.height() != self.requested.y {
            return Ok(false);
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(v) => v,
            wgpu::CurrentSurfaceTexture::Suboptimal(v) => {
                self.reconfigure = true;
                v
            }
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                self.reconfigure = true;
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(error("WinUI surface validation failed"));
            }
        };
        let device = required::<RenderDevice>(render)?;
        let queue = required::<RenderQueue>(render)?;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("RNKit WinUI present"),
        });
        encoder.copy_texture_to_texture(
            image.texture.as_image_copy(),
            frame.texture.as_image_copy(),
            wgpu::Extent3d {
                width: self.requested.x,
                height: self.requested.y,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        queue.present(frame);
        if let Some(mut stats) = app
            .world_mut()
            .get_resource_mut::<crate::PresentationStats>()
        {
            // SAFETY: The UI thread has finished presenting. This scope holds
            // no back buffer, makes read-only DXGI queries and releases the
            // native chain before another reconfiguration or present.
            let chain = unsafe { self.surface.as_hal::<wgpu::hal::api::Dx12>() }
                .and_then(|surface| surface.swap_chain());
            stats.poll(chain.as_deref(), self.generation);
        }
        Ok(true)
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: NativePanel was queried on this WinUI thread. Its first
        // non-IUnknown method is SetSwapChain. A null chain releases the
        // references held by XAML before the device and surface are dropped.
        let result = unsafe {
            (self.panel.vtable().set_swap_chain)(self.panel.as_raw(), std::ptr::null_mut())
        };
        if let Err(e) = result.ok() {
            eprintln!("RNKit detach swap chain failed ({e})");
        }
    }
}
