//! The graphics card must read compressed pictures as they were meant.
#![cfg(all(feature = "native", feature = "3d"))]
use bevy::tasks::block_on;
use rnkit_game::{
    assets::blocks::{BlockFormat, decode_image, encode_image},
    gpu::wgpu::{self, util::DeviceExt},
};

const SIZE: u32 = 64;

#[test]
#[ignore = "requires a graphics adapter"]
fn graphics_cards_read_the_blocks_as_written() {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&Default::default())).unwrap();
    let wanted = wgpu::Features::TEXTURE_COMPRESSION_BC | wgpu::Features::TEXTURE_COMPRESSION_ASTC;
    let features = adapter.features() & wanted;
    assert!(!features.is_empty());
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: features,
        ..Default::default()
    }))
    .unwrap();
    let mut seed = 1u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    // Shades, sharp edges, wild colors and opacity.
    let pixels: Vec<u8> = (0..SIZE * SIZE)
        .flat_map(|i| {
            let (x, y) = ((i % SIZE) as u8, (i / SIZE) as u8);
            match (x / 32, y / 32) {
                (0, 0) => [x * 6, y * 5, 200 - x * 3, 255],
                (1, 0) => [if x % 7 < 3 { 250 } else { 10 }, 40, 90, 255],
                (0, _) => [noise(), noise(), noise(), 255],
                _ => [x * 4, 120, y * 3, x.wrapping_mul(5)],
            }
        })
        .collect();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            "@group(0) @binding(0) var picture: texture_2d<f32>;
             @group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
             @compute @workgroup_size(8, 8)
             fn main(@builtin(global_invocation_id) id: vec3<u32>) {
                 out[id.y * 64u + id.x] = textureLoad(picture, id.xy, 0);
             }"
            .into(),
        ),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: None,
        compilation_options: Default::default(),
        cache: None,
    });
    use wgpu::{AstcBlock, AstcChannel, TextureFormat as F};
    let astc = F::Astc {
        block: AstcBlock::B4x4,
        channel: AstcChannel::Unorm,
    };
    let mut checked = 0;
    for (block, format, channels) in [
        (BlockFormat::Bc7, F::Bc7RgbaUnorm, 4),
        (BlockFormat::Bc5, F::Bc5RgUnorm, 2),
        (BlockFormat::Astc4x4, astc, 4),
    ] {
        if !features.contains(format.required_features()) {
            eprintln!("BLOCKS {block:?} is not known here");
            continue;
        }
        checked += 1;
        let data = encode_image(block, &pixels, SIZE, SIZE);
        let expected = decode_image(block, &data, SIZE, SIZE);
        let size = wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            Default::default(),
            &data,
        );
        let bytes = u64::from(SIZE * SIZE) * 16;
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: bytes,
                usage,
                mapped_at_creation: false,
            })
        };
        let out = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
        let read = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(
                        &texture.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: out.as_entire_binding(),
                },
            ],
        });
        let mut commands = device.create_command_encoder(&Default::default());
        {
            let mut pass = commands.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(SIZE / 8, SIZE / 8, 1);
        }
        commands.copy_buffer_to_buffer(&out, 0, &read, 0, bytes);
        queue.submit([commands.finish()]);
        read.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let view = read.slice(..).get_mapped_range().unwrap();
        let mut worst = 0f32;
        for (i, texel) in view.chunks(16).enumerate() {
            for c in 0..channels {
                let at = c * 4;
                let value = f32::from_le_bytes(texel[at..at + 4].try_into().unwrap()) * 255.;
                worst = worst.max((value - f32::from(expected[i * 4 + c])).abs());
            }
        }
        eprintln!("BLOCKS {block:?} differs by at most {worst:.2} of 255");
        // Cards round the steps between the ends of BC5 in their own way. For
        // 228 and 7, step 5 is 101.7. An M1 Pro reads 100.2.
        let limit = if block == BlockFormat::Bc5 { 4. } else { 1.1 };
        assert!(worst < limit, "{block:?} {worst}");
    }
    assert!(checked > 0);
}
