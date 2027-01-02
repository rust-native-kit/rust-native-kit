use super::{Document, invalid, label};
use crate::ModelClip;
use gltf::{
    accessor::{DataType as T, Dimensions as D},
    animation::{Interpolation, Property},
    json::validation::Checked,
};
use std::{collections::BTreeSet, io};

pub(super) fn clips(
    doc: &Document,
    blob: &[u8],
    membership: &[u128],
) -> io::Result<Vec<ModelClip>> {
    let mut clips = Vec::with_capacity(doc.animations().len());
    let mut budget = 4_000_000usize;
    for animation in doc.animations() {
        let mut duration = 0f32;
        let mut mask = 0u128;
        let mut targets = BTreeSet::new();
        for channel in animation.channels() {
            let bad = |why: &str| {
                invalid(format!(
                    "animation {}, channel {}: {why}",
                    animation.index(),
                    channel.index()
                ))
            };
            // The upstream channel validator only checks the sampler index.
            let raw = &doc.as_json().animations[animation.index()].channels[channel.index()].target;
            if raw.node.value() >= membership.len() || matches!(raw.path, Checked::Invalid) {
                return Err(bad("missing target node or unsupported property"));
            }
            let target = channel.target();
            let node = target.node();
            mask |= membership[node.index()];
            if !targets.insert((node.index(), target.property() as u8)) {
                return Err(bad("property is already animated by a different channel"));
            }
            let sampler = channel.sampler();
            let (input, output) = (sampler.input(), sampler.output());
            if input.dimensions() != D::Scalar
                || input.data_type() != T::F32
                || input.sparse().is_some()
            {
                return Err(bad("use a dense list of floating-point key times"));
            }
            let multiplier = if sampler.interpolation() == Interpolation::CubicSpline {
                3
            } else {
                1
            };
            let (shape, components) = match target.property() {
                Property::Translation | Property::Scale => (D::Vec3, 1),
                Property::Rotation => (D::Vec4, 1),
                Property::MorphTargetWeights => {
                    let n = node
                        .mesh()
                        .and_then(|m| m.primitives().next().map(|p| p.morph_targets().len()))
                        .unwrap_or(0);
                    if n == 0 {
                        return Err(bad("missing morph targets"));
                    }
                    (D::Scalar, n)
                }
            };
            if output.dimensions() != shape
                || output.count() != input.count() * multiplier * components
                || !(output.data_type() == T::F32
                    || (matches!(
                        target.property(),
                        Property::Rotation | Property::MorphTargetWeights
                    ) && output.normalized()
                        && matches!(output.data_type(), T::U8 | T::U16 | T::I8 | T::I16)))
            {
                return Err(bad(
                    "keyframe values do not match their target, time count or interpolation",
                ));
            }
            budget = budget
                .checked_sub(output.count())
                .ok_or_else(|| bad("more than 4 million animation values"))?;
            let reader = channel.reader(|_| Some(blob));
            let mut previous = -1.;
            for t in reader
                .read_inputs()
                .ok_or_else(|| bad("missing keyframe times"))?
            {
                if !(0. ..=86400.).contains(&t) || t <= previous {
                    return Err(bad("use increasing key times from 0 to 86400 seconds"));
                }
                previous = t;
            }
            if target.property() == Property::Rotation {
                let Some(gltf::animation::util::ReadOutputs::Rotations(quats)) =
                    reader.read_outputs()
                else {
                    return Err(bad("invalid rotation samples"));
                };
                for q in quats.into_f32().skip(multiplier / 2).step_by(multiplier) {
                    let len = glam::Quat::from_array(q).length_squared();
                    if (len - 1.).abs() > 0.025 {
                        return Err(bad("normalize rotation quaternions before exporting"));
                    }
                }
            }
            duration = duration.max(previous);
        }
        let scenes = (0..doc.scenes().len())
            .filter(|&i| mask & (1u128 << i) != 0)
            .map(|i| i as u16)
            .collect();
        clips.push(ModelClip {
            name: label(animation.name()),
            duration,
            scenes,
        });
    }
    Ok(clips)
}
