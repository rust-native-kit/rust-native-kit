//! At which distances from the camera a part of a 3D scene is drawn.
use crate::{SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// Applies to the node and everything below it, unless a child has its own.
/// Two groups at the same place, one ending where the other begins, are the
/// near and far version of an object. Physics and sound ignore it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DrawDistance {
    /// Meters from the camera where it appears.
    pub from: f32,
    /// Meters from the camera where it is gone. 0 has no limit.
    pub to: f32,
    /// Meters before both limits over which it blends with its counterpart.
    pub fade: f32,
}
impl Default for DrawDistance {
    fn default() -> Self {
        Self {
            from: 0.,
            to: 50.,
            fade: 2.,
        }
    }
}
impl DrawDistance {
    pub const KEY: &'static str = "rnkit.draw_distance";
    const FAR: f32 = 1e30;

    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [("from", self.from), ("to", self.to), ("fade", self.fade)] {
            if !(0. ..=1_000_000.).contains(&value) {
                return Err(format!("Set {name} between 0 and 1000000."));
            }
        }
        if self.to != 0. && self.to <= self.from {
            return Err("Set To farther away than From, or to 0 for no limit.".into());
        }
        if self.to != 0. && self.fade > self.to - self.from {
            return Err("Use a fade no longer than the distance between From and To.".into());
        }
        Ok(())
    }
    /// Begin and end of appearing, then of disappearing.
    pub fn margins(&self) -> [f32; 4] {
        let to = if self.to == 0. { Self::FAR } else { self.to };
        let gone = if self.to == 0. { to } else { to - self.fade };
        [(self.from - self.fade).max(0.), self.from, gone, to]
    }
    pub(crate) fn read(
        id: crate::NodeId,
        name: &str,
        value: &serde_json::Value,
    ) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{name:?} · {} ({e})", Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_limits_blend_over_the_same_meters() {
        let near = DrawDistance {
            from: 0.,
            to: 20.,
            fade: 4.,
        };
        let far = DrawDistance {
            from: 20.,
            to: 0.,
            fade: 4.,
        };
        let ([a, b, near_out, near_gone], [far_in, far_full, _, end]) =
            (near.margins(), far.margins());
        assert_eq!((a, b), (0., 0.));
        assert_eq!((near_out, near_gone), (far_in, far_full));
        assert!(end > 1e9);
        near.validate().unwrap();
        far.validate().unwrap();
        for bad in [
            DrawDistance {
                to: 5.,
                from: 5.,
                ..near
            },
            DrawDistance { fade: 21., ..near },
            DrawDistance {
                from: f32::NAN,
                ..near
            },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
    }
}
