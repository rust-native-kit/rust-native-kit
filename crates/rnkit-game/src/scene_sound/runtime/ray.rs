//! Finite sound segments. Geometry and materials belong to the game.
use crate::scene::NodeId;
use bevy::math::{Rect, Vec3};

/// World-space segment from the current listener to one spatial emitter.
/// Keep occluders separate from the listener and the emitter's own collider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundRay {
    pub node: NodeId,
    pub listener: Vec3,
    pub source: Vec3,
}

impl SoundRay {
    /// Pass this displacement and `self.listener` to a finite segment query.
    pub fn delta(self) -> Vec3 {
        self.source - self.listener
    }

    /// Project onto XY. Merely touching an edge or corner does not block sound.
    pub fn crosses_rect(self, rect: Rect) -> bool {
        crosses(
            self.listener.truncate().to_array(),
            self.source.truncate().to_array(),
            rect.min.to_array(),
            rect.max.to_array(),
        )
    }
    /// Test an axis-aligned volume with nonzero extent on all axes.
    pub fn crosses_box(self, min: Vec3, max: Vec3) -> bool {
        crosses(
            self.listener.to_array(),
            self.source.to_array(),
            min.to_array(),
            max.to_array(),
        )
    }
}

// Slab intersection over the open segment. Widen before subtraction so that
// finite coordinates near f32::MAX never turn into infinite directions.
fn crosses<const N: usize>(from: [f32; N], to: [f32; N], min: [f32; N], max: [f32; N]) -> bool {
    if from == to {
        return false;
    }
    let (mut enter, mut exit) = (0.0_f64, 1.0_f64);
    for i in 0..N {
        let [a, b, lo, hi] = [from[i], to[i], min[i], max[i]].map(f64::from);
        if !(a.is_finite() && b.is_finite() && lo.is_finite() && hi.is_finite()) || hi <= lo {
            return false;
        }
        let d = b - a;
        if d == 0. {
            if a <= lo || a >= hi {
                return false;
            }
            continue;
        }
        let (t, u) = ((lo - a) / d, (hi - a) / d);
        enter = enter.max(t.min(u));
        exit = exit.min(t.max(u));
        if exit <= enter {
            return false;
        }
    }
    true
}
