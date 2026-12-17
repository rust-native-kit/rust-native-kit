//! Content dimensions for top-level windows. Native hosts continue to own
//! screen fitting, window decorations, DPI conversion and resize behavior.

/// Logical content size in points on macOS and DIPs on Windows. The title
/// bar and frame are excluded. Omitted sizes keep the platform policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default, deny_unknown_fields))]
pub struct WindowOptions {
    pub size: Option<(u16, u16)>,
    pub min_size: Option<(u16, u16)>,
    pub max_size: Option<(u16, u16)>,
    pub resizable: bool,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            size: None,
            min_size: None,
            max_size: None,
            resizable: true,
        }
    }
}

impl WindowOptions {
    /// Check dimensions before building or creating a platform window.
    pub fn validate(self) -> Result<(), &'static str> {
        let (low_w, low_h) = self.min_size.unwrap_or((1, 1));
        let (high_w, high_h) = self.max_size.unwrap_or((u16::MAX, u16::MAX));
        if low_w == 0
            || low_h == 0
            || high_w == 0
            || high_h == 0
            || matches!(self.size, Some((0, _) | (_, 0)))
        {
            return Err("window dimensions must be positive");
        }
        if high_w < low_w || high_h < low_h {
            return Err("window.max_size must be at least window.min_size on both axes");
        }
        if let Some((width, height)) = self.size
            && (!(low_w..=high_w).contains(&width) || !(low_h..=high_h).contains(&height))
        {
            return Err("window.size must fall within the requested window limits");
        }
        Ok(())
    }

    /// Some hosts can request an initial size only.
    pub fn has_resize_limits(self) -> bool {
        self.min_size.is_some() || self.max_size.is_some() || !self.resizable
    }
}
