//! A tiny original model for import, editor and renderer probes. Two scenes,
//! an unanimated parent, eight triangular faces and two translation clips.
use serde_json::{Value, json};

pub fn parts() -> (Value, Vec<u8>) {
    let mut data = Vec::new();
    for p in [
        [0f32, 0.75, 0.],
        [0., -0.75, 0.],
        [0.5, 0., 0.],
        [0., 0., 0.5],
        [-0.5, 0., 0.],
        [0., 0., -0.5],
    ] {
        data.extend(p.into_iter().flat_map(f32::to_le_bytes));
    }
    for pair in [[2u16, 3], [3, 4], [4, 5], [5, 2]] {
        data.extend(
            [0, pair[1], pair[0], 1, pair[0], pair[1]]
                .into_iter()
                .flat_map(u16::to_le_bytes),
        );
    }
    data.extend([0., 1., 2.].into_iter().flat_map(f32::to_le_bytes));
    for axis in [[0., 1.25, 0.], [1.25, 0., 0.]] {
        data.extend(
            [[0.; 3], axis, [0.; 3]]
                .into_iter()
                .flatten()
                .flat_map(f32::to_le_bytes),
        );
    }
    let animation = |name: &str, index: usize| {
        json!({
            "name":name,
            "samplers":[{"input":2,"output":index,"interpolation":"LINEAR"}],
            "channels":[{"sampler":0,"target":{"node":2,"path":"translation"}}]
        })
    };
    let doc = json!({
        "asset":{"version":"2.0","generator":"RNKit SDK test fixture"},
        "scene":1,
        "scenes":[{"name":"Anchor","nodes":[0]},{"name":"Cut stone","nodes":[1]}],
        "nodes":[{"name":"Origin"},{"name":"Stand","children":[2]},{"name":"Crystal","mesh":0}],
        "meshes":[{"name":"Gem","primitives":[{"attributes":{"POSITION":0},"indices":1,"material":0}]}],
        "materials":[{"name":"Jade","emissiveFactor":[0.01,0.28,0.15],
            "pbrMetallicRoughness":{"baseColorFactor":[0.04,0.8,0.38,1.0],"metallicFactor":0.1,"roughnessFactor":0.25}}],
        "animations":[animation("Lift",3),animation("Slide",4)],
        "accessors":[
          {"bufferView":0,"componentType":5126,"count":6,"type":"VEC3","min":[-0.5,-0.75,-0.5],"max":[0.5,0.75,0.5]},
          {"bufferView":1,"componentType":5123,"count":24,"type":"SCALAR"},
          {"bufferView":2,"componentType":5126,"count":3,"type":"SCALAR","min":[0],"max":[2]},
          {"bufferView":3,"componentType":5126,"count":3,"type":"VEC3"},
          {"bufferView":4,"componentType":5126,"count":3,"type":"VEC3"}],
        "bufferViews":[
          {"buffer":0,"byteOffset":0,"byteLength":72,"target":34962},
          {"buffer":0,"byteOffset":72,"byteLength":48,"target":34963},
          {"buffer":0,"byteOffset":120,"byteLength":12},
          {"buffer":0,"byteOffset":132,"byteLength":36},
          {"buffer":0,"byteOffset":168,"byteLength":36}],
        "buffers":[{"byteLength":data.len()}]
    });
    (doc, data)
}

pub fn encode(doc: &Value, data: &[u8]) -> Vec<u8> {
    let mut json = serde_json::to_vec(doc).unwrap();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut result = b"glTF".to_vec();
    result.extend(2u32.to_le_bytes());
    result.extend(((28 + json.len() + data.len().next_multiple_of(4)) as u32).to_le_bytes());
    result.extend((json.len() as u32).to_le_bytes());
    result.extend(b"JSON");
    result.extend(json);
    result.extend((data.len().next_multiple_of(4) as u32).to_le_bytes());
    result.extend(b"BIN\0");
    result.extend(data);
    result.resize(result.len().next_multiple_of(4), 0);
    result
}

pub fn glb() -> Vec<u8> {
    let (doc, bytes) = parts();
    encode(&doc, &bytes)
}
