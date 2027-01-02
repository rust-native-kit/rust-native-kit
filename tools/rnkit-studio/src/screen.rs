//! Workspace-only reference screens. The sample margins are layout aids,
//! not an assertion about hardware or a substitute for host insets.
use rnkit_game::prelude::*;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum ScreenPreset {
    #[default]
    Free,
    Phone,
    Tablet,
    Desktop,
    Wide,
    Square,
}

impl ScreenPreset {
    pub const ALL: [Self; 6] = [
        Self::Free,
        Self::Phone,
        Self::Tablet,
        Self::Desktop,
        Self::Wide,
        Self::Square,
    ];
    pub fn can_rotate(self) -> bool {
        !matches!(self, Self::Free | Self::Square)
    }
    fn size(self) -> Option<Vec2> {
        Some(match self {
            Self::Free => return None,
            Self::Phone => vec2(390., 844.),
            Self::Tablet => vec2(1024., 768.),
            Self::Desktop => vec2(1152., 720.),
            Self::Wide => vec2(1280., 720.),
            Self::Square => Vec2::splat(720.),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenPreview {
    pub preset: ScreenPreset,
    pub rotated: bool,
    pub guides: bool,
}

impl Default for ScreenPreview {
    fn default() -> Self {
        Self {
            preset: ScreenPreset::Free,
            rotated: false,
            guides: true,
        }
    }
}

impl ScreenPreview {
    /// Pointer and handle bounds need no camera projection.
    pub(crate) fn bounds(self, size: Vec2) -> Rect {
        let full = Rect {
            min: Vec2::ZERO,
            max: size,
        };
        let Some(reference) = self.reference() else {
            return full;
        };
        GameViewport::new(full, reference, ViewFit::Contain, 1.)
            .map_or(Rect::default(), GameViewport::visible_bounds)
    }
    pub fn contains(self, size: Vec2, point: Vec2) -> bool {
        let area = self.bounds(size);
        point.cmpge(area.min).all() && point.cmplt(area.max).all()
    }
    pub fn reference(self) -> Option<Vec2> {
        let s = self.preset.size()?;
        Some(if self.rotated { vec2(s.y, s.x) } else { s })
    }

    pub fn label(self) -> String {
        self.reference().map_or_else(
            || "Free aspect".to_owned(),
            |v| format!("{} × {}", v.x, v.y),
        )
    }

    pub fn frame(self, camera: SceneCamera, size: Vec2) -> Option<SceneFrame> {
        let reference = self.reference()?;
        let insets = match (self.preset, self.rotated) {
            (ScreenPreset::Phone, false) => Insets {
                top: 48.,
                bottom: 34.,
                ..Default::default()
            },
            (ScreenPreset::Phone, true) => Insets {
                left: 48.,
                right: 48.,
                bottom: 21.,
                top: 0.,
            },
            (ScreenPreset::Tablet, _) => Insets {
                top: 24.,
                bottom: 20.,
                ..Default::default()
            },
            _ => Insets::default(),
        };
        camera.fit_frame(size, reference, insets)
    }

    /// A value of zero represents an absent preference on both desktop hosts.
    pub fn preference(self) -> u16 {
        0x40 | self.preset as u16
            | ((self.rotated && self.preset.can_rotate()) as u16) << 3
            | (self.guides as u16) << 4
    }

    pub fn from_preference(value: u16) -> Self {
        if value & !0x1f != 0x40 {
            return Self::default();
        }
        let Some(&preset) = ScreenPreset::ALL.get((value & 7) as usize) else {
            return Self::default();
        };
        Self {
            preset,
            rotated: preset.can_rotate() && value & 8 != 0,
            guides: value & 16 != 0,
        }
    }
}
