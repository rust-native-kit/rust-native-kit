use super::{density_matrix, render_extent, set_density};
use bevy::prelude::{UVec2, Vec2, vec2};
use windows_dxgi::{
    Win32::Graphics::{
        Direct3D::D3D_FEATURE_LEVEL_11_0,
        Direct3D12::{D3D12CreateDevice, ID3D12CommandQueue, ID3D12Device},
        Dxgi::{Common::*, *},
    },
    core::Interface,
};

#[test]
fn panel_density_preserves_local_coordinates() {
    let points = vec2(241., 193.);
    for scale in [Vec2::ONE, Vec2::splat(1.25), vec2(1., 1.5), vec2(2., 1.75)] {
        let (pixels, density) = render_extent(points, scale);
        let matrix = density_matrix(density).unwrap();
        let logical = pixels.as_vec2() * vec2(matrix._11, matrix._22);
        assert_eq!([matrix._12, matrix._21, matrix._31, matrix._32], [0.; 4]);
        assert!((logical - points).abs().max_element() <= 0.5 / density + 0.0001);
        assert!(density >= scale.x && density >= scale.y);
    }
    assert_eq!(render_extent(points, vec2(1., 2.)).0, UVec2::new(482, 386));
    for density in [0., -1., f32::INFINITY, f32::NAN] {
        assert!(density_matrix(density).is_err());
    }
}

// Exercise the system DXGI implementation without creating a window,
// selecting a desktop session, or sending a frame to another application.
#[test]
#[ignore = "requires a signed-in Windows desktop with a DXGI composition swap chain"]
fn composition_matrix_survives_dpi_and_buffer_changes() -> windows_dxgi::core::Result<()> {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: The default adapter is selected and the typed output is valid.
    unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut device)? };
    let device = device.unwrap();
    // SAFETY: A default descriptor creates a direct queue on this device.
    let queue: ID3D12CommandQueue = unsafe { device.CreateCommandQueue(&Default::default())? };
    // SAFETY: The requested factory interface and flags are valid.
    let factory: IDXGIFactory2 = unsafe { CreateDXGIFactory2(Default::default())? };
    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: 400,
        Height: 300,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
        ..Default::default()
    };
    // SAFETY: The live queue and descriptor match DXGI's composition requirements.
    let chain: IDXGISwapChain2 = unsafe {
        factory.CreateSwapChainForComposition(&queue, &desc, None)
    }
    .inspect_err(|err| {
        eprintln!("DXGI CreateSwapChainForComposition failed {:#010x}. Run in a signed-in desktop session.", err.code().0);
    })?
    .cast()?;
    let mut stats = crate::PresentationStats::default();
    assert!(stats.latest.is_none());
    let mut extent = (desc.Width, desc.Height);
    let mut generation = 1;
    for (w, h, density) in [
        (400, 300, 1.),
        (400, 300, 1.25),
        (400, 300, 1.5),
        (601, 421, 2.),
        (601, 421, 1.),
    ] {
        if extent != (w, h) {
            // SAFETY: No buffers have been acquired, used or retained.
            unsafe { chain.ResizeBuffers(2, w, h, desc.Format, Default::default())? };
            extent = (w, h);
            generation += 1;
        }
        set_density(&chain, density).unwrap();
        // No presents yet, so the query can be disjoint or still empty.
        // Either result is a sample. It must not retain a buffer on resize.
        stats.poll(Some(&chain), generation);
        assert_eq!(stats.latest.unwrap().generation, generation);
        let mut matrix = DXGI_MATRIX_3X2_F::default();
        // SAFETY: The write destination is valid for the duration of the call.
        unsafe { chain.GetMatrixTransform(&mut matrix)? };
        assert_eq!([matrix._12, matrix._21, matrix._31, matrix._32], [0.; 4]);
        assert_eq!([matrix._11, matrix._22], [density.recip(); 2]);
        eprintln!("DXGI {w}x{h} density={density} inverse={}", matrix._11);
    }
    stats.poll(None, generation);
    assert!(stats.latest.is_none());
    Ok(())
}

#[test]
fn missing_render_app_or_instance_is_a_mount_error() {
    let mut app = bevy::prelude::App::new();
    assert!(super::renderer(&app).is_err());
    app.insert_sub_app(bevy::render::RenderApp, bevy::app::SubApp::new());
    assert!(super::renderer(&app).is_err());
}
