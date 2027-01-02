//! Additional fixed-tick controls for v2 recordings. An authored v1
//! document still has the original, intentionally small set of fields.
use serde::{Deserialize, Serialize};
fn zero(v: &u64) -> bool {
    *v == 0
}
fn idle(v: &[f32; 2]) -> bool {
    *v == [0., 0.]
}

/// Logical game area at the first tick, independent of display scale.
/// The safe insets are left, top, right, bottom in logical points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedViewport {
    pub size: [f32; 2],
    #[serde(default)]
    pub insets: [f32; 4],
}

impl RecordedViewport {
    pub(super) fn valid(&self) -> bool {
        let [w, h] = self.size;
        let [l, t, r, b] = self.insets;
        self.size.iter().all(|&v| v > 0. && v <= 65536.)
            && self.insets.iter().all(|&v| v.is_finite() && v >= 0.)
            && w - r > l
            && h - b > t
    }
}

/// Direct input before an automatic touch zone contributes movement or taps.
/// A HUD with its own stick can use this value without duplicating the touch.
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecordedDevice {
    #[serde(skip_serializing_if = "idle")]
    pub direction: [f32; 2],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub action: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub secondary: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
}

/// One entry per recorded step. Holds persist for the entire step,
/// presses, releases, deltas and resets apply only on its first tick.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecordedControls {
    #[serde(skip_serializing_if = "zero")]
    pub down: u64,
    #[serde(skip_serializing_if = "zero")]
    pub presses: u64,
    #[serde(skip_serializing_if = "zero")]
    pub releases: u64,
    #[serde(skip_serializing_if = "idle")]
    pub mouse: [f32; 2],
    #[serde(skip_serializing_if = "idle")]
    pub scroll: [f32; 2],
    #[serde(skip_serializing_if = "idle")]
    pub look: [f32; 2],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub resumed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<RecordedDevice>,
    /// Local ID of the touch controlling movement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction_pointer: Option<u8>,
    /// Overrides the taps inferred from pointer-down events when the game
    /// also received a direct SceneRunner::tap call.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub taps: Vec<[f32; 2]>,
}

impl RecordedControls {
    /// The continuous portion carried into each additional tick of a step.
    pub fn held(&self) -> Self {
        Self {
            down: self.down,
            look: self.look,
            direction_pointer: self.direction_pointer,
            device: self.device.map(|d| RecordedDevice {
                direction: d.direction,
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    pub(super) fn valid(&self) -> bool {
        let axes = |v: [f32; 2]| v.into_iter().all(|n| (-1.0..=1.0).contains(&n));
        self.taps.len() <= crate::InputScript::MAX_POINTERS
            && self
                .taps
                .iter()
                .flatten()
                .all(|p| p.is_finite() && p.abs() <= 65536.)
            && axes(self.look)
            && self.device.is_none_or(|d| axes(d.direction))
            && self
                .mouse
                .into_iter()
                .chain(self.scroll)
                .all(|v| v.is_finite() && v.abs() <= 65536.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CaptureRequest, InputScript, InputStep};
    use serde_json::json;

    #[test]
    fn recorded_runs_round_trip_across_the_capture_boundary_including_bit_63() {
        let step = InputStep {
            ticks: 2,
            direction: [0.125, -0.25],
            action: false,
            secondary: true,
            reset: false,
            pointers: Vec::new(),
        };
        let state = RecordedControls {
            down: (1 << 63) + 1,
            presses: 1 << 63,
            releases: 1,
            device: Some(RecordedDevice {
                direction: [1., 1.],
                action: true,
                ..Default::default()
            }),
            mouse: [0.125, 0.75],
            scroll: [-0.25, 1.],
            look: [-0.25, 0.4],
            ..Default::default()
        };
        let script =
            InputScript::from_recording(120, vec![step; 40], vec![state.clone(); 40]).unwrap();
        assert!(script.is_recording());
        assert_eq!(script.controls(39), Some(&state));
        assert_eq!(script.controls(40), None);
        let encoded = serde_json::to_vec(&script).unwrap();
        assert!(encoded.len() > InputScript::MAX_BYTES);
        assert_eq!(InputScript::parse(&encoded).unwrap(), script);
        let request = CaptureRequest {
            id: "demo".into(),
            frames: 600,
            warmup: 40,
            target_hz: Some(120),
            gpu_passes: false,
            render_timing: true,
        };
        let manifest = request.encode_with_input(true, Some(&script)).unwrap();
        assert!(manifest.len() > CaptureRequest::MAX_SCRIPT_REQUEST);
        let read = CaptureRequest::parse_with_input(manifest.as_bytes()).unwrap();
        assert_eq!(read, (request, true, Some(script)));
        assert!(
            CaptureRequest::parse_with_input(&vec![
                b' ';
                CaptureRequest::MAX_RECORDING_REQUEST + 1
            ])
            .is_none()
        );
    }

    #[test]
    fn malformed_extended_recordings_do_not_enter_the_runtime() {
        let base = json!({"version":2,"hz":60,"steps":[{"ticks":1}],"recording":[{}]});
        let valid =
            |v: &serde_json::Value| InputScript::parse(&serde_json::to_vec(v).unwrap()).is_ok();
        assert!(valid(&base));
        let mut layout = base.clone();
        layout["viewport"] = json!({"size":[800,480],"insets":[12,0,12,8]});
        assert!(valid(&layout));
        for bad in [
            json!({"size":[65537,1]}),
            json!({"size":[0,240]}),
            json!({"size":[800,480],"insets":[12,0,789,0]}),
            json!({"size":[1,2],"insets":[0,-1,0,0]}),
        ] {
            layout["viewport"] = bad;
            assert!(!valid(&layout));
        }
        assert!(!valid(
            &json!({"version":1,"hz":120,"steps":[{"ticks":1}],"viewport":null})
        ));
        for bad in [
            json!({"down":-1}),
            json!({"look":[1.1,0]}),
            json!({"mouse":[0,70000]}),
            json!({"device":{"direction":[2.,1.]}}),
            json!({"direction_pointer":9}),
            json!({"extra":"x"}),
        ] {
            let mut doc = base.clone();
            doc["recording"][0] = bad;
            assert!(!valid(&doc));
        }
        let mut doc = base.clone();
        doc["steps"][0]["direction"] = json!([1., 1.]);
        assert!(!valid(&doc));
        let mut doc = base.clone();
        doc["recording"] = json!([]);
        assert!(!valid(&doc));
        doc["version"] = json!(1);
        assert!(!valid(&doc));
        let mut doc = base;
        doc["steps"] = json!(vec![json!({"ticks":1}); 513]);
        doc["recording"] = json!(vec![json!({}); 513]);
        assert!(!valid(&doc));
    }
}
