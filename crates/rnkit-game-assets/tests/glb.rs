#![cfg(feature = "glb")]
#[path = "fixtures/crystal.rs"]
mod crystal;

use crystal::{encode, parts};
use rnkit_game_assets::*;
use serde_json::json;

#[test]
fn visible_scene_uses_local_hierarchy_and_matches_animation_targets() {
    let (mut doc, bin) = parts();
    doc["nodes"][1]["translation"] = json!([2., 3., 4.]);
    doc["nodes"][2]["scale"] = json!([-2., 1., 3.]);
    let info = inspect_glb(&encode(&doc, &bin)).unwrap();
    assert_eq!(
        (info.vertices, info.triangles, info.texture_bytes),
        (6, 8, 0)
    );
    assert_eq!(info.default_scene, 1);
    assert_eq!(info.first_visible(), Some(1));
    assert_eq!(info.first_clip(0), None);
    assert_eq!(info.first_clip(1), Some(0));
    assert_eq!(info.clips[0].duration, 2.);
    assert_eq!(info.clips[1].name.as_deref(), Some("Slide"));
    assert_eq!(
        info.scenes[1].bounds,
        Some(ModelBounds {
            center: [2., 3., 4.],
            size: [2., 1.5, 3.]
        })
    );
}

#[test]
fn malformed_buffers_references_and_graphs_return_contextual_errors() {
    let (doc, bin) = parts();
    for (at, value, why) in [
        ("/buffers/0/byteLength", json!(1000), "buffer"),
        ("/bufferViews/0/byteLength", json!(12), "accessor 0"),
        ("/bufferViews/0/byteOffset", json!(204), "view 0"),
        (
            "/meshes/0/primitives/0/attributes/POSITION",
            json!(99),
            "mesh 0",
        ),
        ("/accessors/0/count", json!(1_000_000_000), "192 MiB"),
        ("/accessors/0/max", json!([0., 0., 0.]), "min/max"),
        ("/animations/0/channels/0/target/node", json!(100), "target"),
        (
            "/animations/0/channels/0/target/path",
            json!("spin"),
            "property",
        ),
        ("/animations/0/samplers/0/output", json!(1), "keyframe"),
        ("/nodes/1/children", json!([1]), "cyclic"),
        ("/scenes/1/nodes", json!([1, 1]), "duplicate"),
    ] {
        let mut edit = doc.clone();
        *edit.pointer_mut(at).unwrap() = value;
        let msg = inspect_glb(&encode(&edit, &bin)).unwrap_err().to_string();
        assert!(msg.contains(why), "{at} expected {why}, got {msg}");
    }
    for (at, value, why) in [
        (0, f32::NAN.to_le_bytes(), "finite"),
        (72, 31u32.to_le_bytes(), "missing vertex"),
        (124, 0f32.to_le_bytes(), "increasing"),
    ] {
        let mut corrupt = bin.clone();
        corrupt[at..at + 4].copy_from_slice(&value);
        let msg = inspect_glb(&encode(&doc, &corrupt))
            .unwrap_err()
            .to_string();
        assert!(msg.contains(why), "{msg}");
    }
    let mut file = crystal::glb();
    for len in 0..file.len() {
        assert!(inspect_glb(&file[..len]).is_err());
    }
    for offset in [8, 12, file.len() - bin.len() - 8] {
        file[offset..offset + 4].copy_from_slice(&0u32.to_le_bytes());
        assert!(inspect_glb(&file).is_err());
        file = crystal::glb();
    }
}

#[test]
fn rejects_external_buffers_and_images_before_any_loader_can_follow_them() {
    let (mut doc, bin) = parts();
    doc["buffers"][0]["uri"] = json!("mesh.bin");
    assert!(
        inspect_glb(&encode(&doc, &bin))
            .unwrap_err()
            .to_string()
            .contains("embed")
    );
    let (mut doc, bin) = parts();
    doc["images"] = json!([{"uri":"data:image/png;base64,AA"}]);
    assert!(
        inspect_glb(&encode(&doc, &bin))
            .unwrap_err()
            .to_string()
            .contains("embed")
    );
}

#[test]
fn embedded_image_type_and_contents_are_checked() {
    use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
    let (mut doc, mut data) = parts();
    let offset = data.len();
    PngEncoder::new(&mut data)
        .write_image(&[13; 32], 2, 4, ExtendedColorType::Rgba8)
        .unwrap();
    doc["buffers"][0]["byteLength"] = json!(data.len());
    doc["bufferViews"]
        .as_array_mut()
        .unwrap()
        .push(json!({"buffer":0,"byteOffset":offset,"byteLength":data.len()-offset}));
    doc["images"] = json!([{"bufferView":5,"mimeType":"image/png"}]);
    doc["textures"] = json!([{"source":0}]);
    assert_eq!(inspect_glb(&encode(&doc, &data)).unwrap().texture_bytes, 32);
    doc["images"][0]["mimeType"] = json!("image/jpeg");
    assert!(
        inspect_glb(&encode(&doc, &data))
            .unwrap_err()
            .to_string()
            .contains("image 0")
    );
    doc["images"][0]["mimeType"] = json!("image/png");
    data[offset + 36] ^= 0xff;
    assert!(inspect_glb(&encode(&doc, &data)).is_err());
}

#[cfg(feature = "texture-import")]
#[test]
fn images_of_a_model_get_small_versions_and_formats_by_their_use() {
    use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
    let (mut doc, mut data) = parts();
    let before = inspect_glb(&encode(&doc, &data)).unwrap();
    doc["images"] = json!([{}, {}, {}]);
    doc["textures"] = json!([{}, {}, {}]);
    // Three images, the last one a tiny palette that asks for hard pixels.
    let sizes = [(130u32, 70u32), (128, 128), (4, 4)];
    for (i, (w, h)) in sizes.into_iter().enumerate() {
        data.resize(data.len().next_multiple_of(4), 0);
        let offset = data.len();
        let pixels: Vec<u8> = (0..w * h).flat_map(|p| [p as u8, 128, 255, 255]).collect();
        PngEncoder::new(&mut data)
            .write_image(&pixels, w, h, ExtendedColorType::Rgba8)
            .unwrap();
        doc["bufferViews"]
            .as_array_mut()
            .unwrap()
            .push(json!({"buffer":0,"byteOffset":offset,"byteLength":data.len()-offset}));
        doc["images"][i] = json!({"bufferView":5 + i,"mimeType":"image/png"});
        doc["textures"][i] = json!({"source":i});
    }
    doc["buffers"][0]["byteLength"] = json!(data.len());
    doc["textures"][2]["sampler"] = json!(0);
    doc["samplers"] = json!([{"minFilter":9728}]);
    doc["materials"] = json!([
        {"pbrMetallicRoughness":{"baseColorTexture":{"index":0}},"normalTexture":{"index":1}},
        {"pbrMetallicRoughness":{"baseColorTexture":{"index":2}}}
    ]);
    let source = encode(&doc, &data);
    let blocks = |w: usize, h: usize| {
        let (mut w, mut h, mut sum) = (w, h, 0);
        loop {
            sum += w.div_ceil(4) * h.div_ceil(4) * 16;
            if w.max(h) == 1 {
                return sum;
            }
            (w, h) = ((w / 2).max(1), (h / 2).max(1));
        }
    };
    let compressed = blocks(132, 72) + blocks(128, 128) + 64;
    for target in [BlockTarget::Computer, BlockTarget::Phone] {
        let built = compress_images(source.clone(), target).unwrap();
        let info = inspect_glb(&built).unwrap();
        assert_eq!(info.texture_bytes, compressed, "{target:?}");
        assert_eq!(info.scenes, before.scenes);
        assert_eq!(info.clips, before.clips);
        let all = BlockSupport {
            bc: true,
            astc: true,
        };
        // A device that reads the format gets the file as it is.
        assert_eq!(prepare_images(built.clone(), all).unwrap(), built);
        let plain = prepare_images(built, BlockSupport::default()).unwrap();
        let expected: usize = [(132usize, 72usize), (128, 128)]
            .map(|(w, h)| (0..8).map(|i| (w >> i).max(1) * (h >> i).max(1) * 4).sum())
            .iter()
            .sum();
        assert_eq!(inspect_glb(&plain).unwrap().texture_bytes, expected + 64);
    }
    // Without a build only the smaller versions are added.
    let ready = prepare_images(source, BlockSupport::default()).unwrap();
    assert!(inspect_glb(&ready).unwrap().texture_bytes > (130 * 70 + 128 * 128 + 16) * 4);
    // A model without images is left alone.
    assert_eq!(
        compress_images(crystal::glb(), BlockTarget::Phone).unwrap(),
        crystal::glb()
    );
}
