use super::{Change, Follow, Source};
impl Source {
    /// Return the scroll offset, in logical units, after a committed change.
    /// A removed anchor gives its place to its successor. A moved anchor
    /// carries the reader's intra-row offset to its new location.
    pub fn scroll_offset(&self, change: Change, current: f64, viewport: f64) -> f64 {
        let end = (self.extent() as f64 - viewport.max(0.0)).max(0.);
        let y = current.max(0.);
        let top = |index| self.top(index) as f64;
        let next = match change {
            Change::Prepend {
                extent,
                preserve: true,
                ..
            } => y + extent as f64,
            Change::Append {
                follow: Follow::Always,
                ..
            } => end,
            Change::Append {
                count,
                follow: Follow::WhenAtEnd,
            } if y + viewport + 1. >= top(self.len().saturating_sub(count)) => end,
            Change::Insert {
                index,
                count,
                preserve: true,
            } if y >= top(index) => y + (top(index.saturating_add(count)) - top(index)),
            Change::Remove {
                index,
                height,
                preserve: true,
                ..
            } if y >= top(index) => (y - f64::from(height)).max(top(index)),
            Change::Move {
                to,
                old_top,
                preserve: true,
                ..
            } => {
                let from = old_top as f64;
                let height = self.height(to) as f64;
                let dest = top(to);
                if (from..from + height).contains(&y) {
                    dest + (y - from)
                } else {
                    let without = if y >= from + height { y - height } else { y };
                    if without >= dest {
                        without + height
                    } else {
                        without
                    }
                }
            }
            Change::Update {
                index,
                top: previous,
                delta,
                preserve: true,
            } if delta != 0 && y >= previous as f64 => {
                let bottom = top(index.saturating_add(1));
                let by = f64::from(delta);
                if y >= bottom - by {
                    y + by
                } else {
                    y.min(bottom - 1.)
                }
            }
            Change::Scroll { index, end: to_end } => {
                if to_end {
                    end
                } else {
                    top(index)
                }
            }
            Change::Clear => 0.,
            _ => y,
        };
        next.clamp(0., end)
    }
}
