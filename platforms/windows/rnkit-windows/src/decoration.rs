//! Decorations stay on the existing StackPanel or Grid. A border participates
//! in native measurement, so remove its reserved space from panel padding once.
use super::{Argb, CornerRadius, Entry, FrameworkElement, Native, Thickness};
use rnkit_renderer::{Color, Decoration, GradientDirection};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::Media::{
        Brush, GradientStop, LinearGradientBrush, RectangleGeometry, Shadow, SolidColorBrush,
        ThemeShadow,
    },
    Windows::Foundation::{Point, Rect},
};
use windows_core::{Interface, Result};

fn uniform(width: f64) -> Thickness {
    Thickness {
        Left: width,
        Top: width,
        Right: width,
        Bottom: width,
    }
}
// Content includes the stroke. WinUI reserves its own border thickness
// during layout, including on subsequent Content commands without Decoration.
pub(super) fn adjust_padding(p: Thickness, delta: f64) -> Thickness {
    Thickness {
        Left: (p.Left + delta).max(0.),
        Top: (p.Top + delta).max(0.),
        Right: (p.Right + delta).max(0.),
        Bottom: (p.Bottom + delta).max(0.),
    }
}

fn argb(Color(r, g, b): Color) -> Argb {
    Argb {
        A: 255,
        R: r,
        G: g,
        B: b,
    }
}

fn background(layers: Decoration) -> Result<Brush> {
    let Some(g) = layers.gradient else {
        let color = layers.fill.map_or_else(Argb::default, argb);
        return SolidColorBrush::CreateInstanceWithColor(color)?.cast();
    };
    let brush = LinearGradientBrush::new()?;
    let (x, y) = match g.direction {
        GradientDirection::Down => (0.5, 0.0),
        GradientDirection::Right => (0.0, 0.5),
        GradientDirection::DownRight => (0.0, 0.0),
        GradientDirection::UpRight => (0.0, 1.0),
    };
    brush.SetStartPoint(Point { X: x, Y: y })?;
    brush.SetEndPoint(Point {
        X: 1. - x,
        Y: 1. - y,
    })?;
    let stops = brush.GradientStops()?;
    for (offset, color) in [(0., g.from), (1., g.to)] {
        let stop = GradientStop::new()?;
        let mut c = argb(color);
        c.A = g.alpha[offset as usize];
        stop.SetColor(c)?;
        stop.SetOffset(offset)?;
        stops.Append(&stop)?;
    }
    brush.cast()
}

/// A panel rounds its own background. The geometry stops what moves outside.
fn cut(element: &FrameworkElement, width: f64, height: f64) -> Result<()> {
    let edge = RectangleGeometry::new()?;
    edge.SetRect(Rect {
        X: 0.,
        Y: 0.,
        Width: width as f32,
        Height: height as f32,
    })?;
    element.SetClip(&edge)
}

// Keep the shadow on a sibling below the real panel. Neither the shadow
// nor its offset participates in layout or receives pointer input.
pub(super) fn backing(child: &FrameworkElement) -> Result<FrameworkElement> {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Grid;
    let wrapper = Grid::new()?;
    let background = Grid::new()?;
    background.SetIsHitTestVisible(false)?;
    wrapper.Children()?.Append(&background)?;
    wrapper.Children()?.Append(child)?;
    wrapper.cast()
}

fn cast_shadow(entry: &Entry, layers: Decoration) -> Result<()> {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::{
        Controls::Grid, Hosting::ElementCompositionPreview as Preview,
    };
    use windows_numerics::{Vector2, Vector3};
    let Some(s) = layers.shadow else {
        return Ok(());
    };
    let outer = entry.element.cast::<Grid>()?;
    let backdrop = outer.Children()?.GetAt(0)?;
    let compositor = Preview::GetElementVisual(&backdrop)?.Compositor()?;
    let sprite = compositor.CreateSpriteVisual()?;
    sprite.SetRelativeSizeAdjustment(Vector2 { x: 1., y: 1. })?;
    let shadow = compositor.CreateDropShadow()?;
    let [a, r, g, b] = s.argb.to_be_bytes();
    shadow.SetColor(Argb {
        A: 255,
        R: r,
        G: g,
        B: b,
    })?;
    shadow.SetOpacity(f32::from(a) / 255.)?;
    shadow.SetOffset(Vector3 {
        x: s.x.into(),
        y: s.y.into(),
        z: 0.,
    })?;
    shadow.SetBlurRadius(f32::from(s.blur).min(250.))?;
    sprite.SetShadow(&shadow)?;
    Preview::SetElementChildVisual(&backdrop, &sprite)?;
    Ok(())
}

pub(super) fn apply(entry: &Entry, layers: Decoration) -> Result<()> {
    let background = background(layers)?;
    let [tl, tr, br, bl] = layers.radii().map(f64::from);
    let corners = CornerRadius {
        TopLeft: tl,
        TopRight: tr,
        BottomRight: br,
        BottomLeft: bl,
    };
    let (width, color) = layers
        .border
        .map_or((0., Argb::default()), |(w, c)| (f64::from(w), argb(c)));
    macro_rules! decorate {
        ($panel:expr) => {{
            let panel = $panel;
            panel.SetBackground(&background)?;
            panel.SetCornerRadius(corners)?;
            let previous = panel.BorderThickness()?.Left;
            if previous != width {
                panel.SetPadding(adjust_padding(panel.Padding()?, previous - width))?;
                panel.SetBorderThickness(uniform(width))?;
            }
            if width > 0. {
                panel.SetBorderBrush(&SolidColorBrush::CreateInstanceWithColor(color)?)?;
            }
        }};
    }
    match &entry.native {
        Native::Stack(stack, ..) => decorate!(stack),
        Native::Overlay(grid) | Native::Weighted(grid, ..) => decorate!(grid),
        _ => return Ok(()),
    }
    let element = &entry.element;
    if layers.clip && element.Clip().is_err() {
        cut(element, element.ActualWidth()?, element.ActualHeight()?)?;
        element
            .SizeChanged(|sender, args| {
                if let (Some(sender), Some(args)) = (sender.as_ref(), args.as_ref())
                    && let Ok(element) = sender.cast::<FrameworkElement>()
                    && let Ok(size) = args.NewSize()
                {
                    let _ = cut(&element, size.Width.into(), size.Height.into());
                }
            })?
            .into_token();
    }
    let mut position = element.Translation()?;
    cast_shadow(entry, layers)?;
    let z = if layers.shadow.is_some() {
        0.
    } else {
        f32::from(layers.elevation)
    };
    if position.z != z {
        if z == 0. {
            element.SetShadow(None::<&Shadow>)?;
        } else if position.z == 0. {
            element.SetShadow(&ThemeShadow::new()?)?;
        }
        position.z = z;
        element.SetTranslation(position)?;
    }
    Ok(())
}
