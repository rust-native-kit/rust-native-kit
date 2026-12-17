//! Share a native stack's residual length with proportional constraints.
//! A single retained anchor per weighted stack suffices for all its siblings.
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSLayoutDimension, NSUserInterfaceLayoutOrientation as Direction, NSView as View,
};
#[cfg(target_os = "ios")]
use objc2_ui_kit::{NSLayoutDimension, UILayoutConstraintAxis as Direction, UIView as View};
use rnkit_core::ViewId;
use std::collections::HashMap;

#[derive(Default)]
pub struct Groups(HashMap<ViewId, (Retained<NSLayoutDimension>, u16)>);

impl Groups {
    pub fn remove(&mut self, id: ViewId) {
        if !self.0.is_empty() {
            self.0.remove(&id);
        }
    }

    pub fn attach(
        &mut self,
        parent: ViewId,
        view: &View,
        weight: u16,
        axis: Direction,
        reused: bool,
    ) {
        debug_assert!(weight > 0);
        let (length, cross) = if axis == Direction::Horizontal {
            (view.widthAnchor(), view.heightAnchor())
        } else {
            (view.heightAnchor(), view.widthAnchor())
        };
        if !reused {
            #[cfg(target_os = "macos")]
            {
                use objc2_app_kit::NSLayoutConstraintOrientation as LayoutAxis;
                let axis = if axis == Direction::Horizontal {
                    LayoutAxis::Horizontal
                } else {
                    LayoutAxis::Vertical
                };
                view.setContentHuggingPriority_forOrientation(10., axis);
                view.setContentCompressionResistancePriority_forOrientation(249., axis);
            }
            #[cfg(target_os = "ios")]
            {
                view.setContentHuggingPriority_forAxis(10., axis);
                view.setContentCompressionResistancePriority_forAxis(249., axis);
            }
            // Empty spacers have no intrinsic cross-axis size.
            let fit = cross.constraintEqualToConstant(0.);
            fit.setPriority(1.);
            fit.setActive(true);
            let fit = length.constraintEqualToConstant(0.);
            fit.setPriority(1.);
            fit.setActive(true);
        }
        if let Some((first, scale)) = self.0.get(&parent) {
            // A recycled UIKit prefix already owns these constraints.
            if !reused {
                let ratio = length.constraintEqualToAnchor_multiplier(
                    first,
                    f64::from(weight) / f64::from(*scale),
                );
                ratio.setPriority(999.);
                ratio.setActive(true);
            }
        } else {
            self.0.insert(parent, (length, weight));
        }
    }
}
