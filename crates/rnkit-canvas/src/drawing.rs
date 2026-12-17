//! Immutable, contiguous commands. Each path ends with exactly one paint.
//! Rasterization stays in the target's vector API.
use rnkit_style::Rgba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Op {
    Move = 1,
    Line,
    Quad,
    Cubic,
    Close,
    Fill,
    Stroke,
}

/// One 32-byte C-compatible record, consumed in one pass by an adapter.
/// The opcodes and field offsets are also used by the Swift bridge.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Element {
    pub op: Op,
    pub argb: u32,
    pub data: [f32; 6],
}
const _: () = {
    assert!(std::mem::size_of::<Element>() == 32);
    assert!(std::mem::offset_of!(Element, argb) == 4);
    assert!(std::mem::offset_of!(Element, data) == 8);
};

/// The path is written straight into the drawing. No allocation per segment.
pub struct Path<'a> {
    elements: &'a mut Vec<Element>,
    open: bool,
    valid: bool,
    has_segment: bool,
}

impl Path<'_> {
    fn append<const N: usize>(&mut self, op: Op, values: [f32; N]) {
        if !self.valid || !values.iter().all(|n| n.is_finite()) || (!self.open && op != Op::Move) {
            self.valid = false;
            return;
        }
        let mut data = [0.; 6];
        data[..N].copy_from_slice(&values);
        self.open = op != Op::Close;
        self.has_segment |= !matches!(op, Op::Move | Op::Close);
        self.elements.push(Element { op, argb: 0, data });
    }
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.append(Op::Move, [x, y]);
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        self.append(Op::Line, [x, y]);
    }
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.append(Op::Quad, [cx, cy, x, y]);
    }
    pub fn cubic_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.append(Op::Cubic, [ax, ay, bx, by, x, y]);
    }
    pub fn close(&mut self) {
        self.append(Op::Close, []);
    }

    /// An elliptical corner is approximated by a cubic quarter arc.
    pub fn rounded_rect(&mut self, x: f32, y: f32, width: f32, height: f32, radius: f32) {
        if ![x, y, width, height, radius]
            .into_iter()
            .all(f32::is_finite)
            || width <= 0.
            || height <= 0.
        {
            self.valid = false;
            return;
        }
        let (x2, y2) = (x + width, y + height);
        let r = radius.clamp(0., width.min(height) * 0.5);
        if r == 0. {
            self.move_to(x, y);
            self.line_to(x2, y);
            self.line_to(x2, y2);
            self.line_to(x, y2);
            self.close();
            return;
        }
        let k = r * 0.552_284_8;
        self.move_to(x + r, y);
        if width > 2. * r {
            self.line_to(x2 - r, y);
        }
        self.cubic_to(x2 - r + k, y, x2, y + r - k, x2, y + r);
        if height > 2. * r {
            self.line_to(x2, y2 - r);
        }
        self.cubic_to(x2, y2 - r + k, x2 - r + k, y2, x2 - r, y2);
        if width > 2. * r {
            self.line_to(x + r, y2);
        }
        self.cubic_to(x + r - k, y2, x, y2 - r + k, x, y2 - r);
        if height > 2. * r {
            self.line_to(x, y + r);
        }
        self.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
        self.close();
    }
    pub fn circle(&mut self, x: f32, y: f32, radius: f32) {
        self.rounded_rect(x - radius, y - radius, 2. * radius, 2. * radius, radius);
    }
}

/// A display list in logical coordinates, (0,0) at the top left.
/// Each fill uses non-zero winding. Strokes have round joins and caps.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    width: u16,
    height: u16,
    elements: Vec<Element>,
}
impl Default for Drawing {
    fn default() -> Self {
        Self::new(256, 180)
    }
}
impl Drawing {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            elements: Vec::new(),
        }
    }
    pub fn width(&self) -> f32 {
        self.width as f32
    }
    pub fn height(&self) -> f32 {
        self.height as f32
    }
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }
    pub fn reserve(&mut self, elements: usize) {
        self.elements.reserve(elements)
    }
    fn paint(&mut self, color: Rgba, width: Option<f32>, path: impl FnOnce(&mut Path<'_>)) {
        if color.alpha == 0 || width.is_some_and(|w| !w.is_finite() || w <= 0.) {
            return;
        }
        let start = self.elements.len();
        let mut out = Path {
            elements: &mut self.elements,
            open: false,
            valid: true,
            has_segment: false,
        };
        path(&mut out);
        if !out.valid || !out.has_segment {
            self.elements.truncate(start);
            return;
        }
        self.elements.push(Element {
            op: if width.is_some() {
                Op::Stroke
            } else {
                Op::Fill
            },
            argb: color.argb(),
            data: [width.unwrap_or_default(), 0., 0., 0., 0., 0.],
        });
    }
    pub fn fill(&mut self, color: impl Into<Rgba>, path: impl FnOnce(&mut Path<'_>)) {
        self.paint(color.into(), None, path);
    }
    pub fn stroke(&mut self, color: impl Into<Rgba>, width: f32, path: impl FnOnce(&mut Path<'_>)) {
        self.paint(color.into(), Some(width), path);
    }
    pub fn fill_circle(&mut self, x: f32, y: f32, radius: f32, color: impl Into<Rgba>) {
        self.fill(color, |p| p.circle(x, y, radius));
    }
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: impl Into<Rgba>) {
        self.fill(color, |p| p.rounded_rect(x, y, w, h, 0.));
    }
    pub fn line(&mut self, start: (f32, f32), end: (f32, f32), color: impl Into<Rgba>, width: f32) {
        self.stroke(color, width, |p| {
            p.move_to(start.0, start.1);
            p.line_to(end.0, end.1);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_style::Color;
    #[test]
    fn invalid_paths_and_empty_paints_are_atomic() {
        let mut d = Drawing::new(90, 100);
        d.fill_rect(1., 2., 3., 4., Color::WHITE);
        let good = d.clone();
        d.fill(Color::WHITE, |p| p.line_to(2., 3.));
        d.fill(Color::WHITE, |p| {
            p.move_to(0., 0.);
            p.line_to(2., 5.);
            p.line_to(f32::NAN, 4.);
        });
        d.line((1., 0.), (5., 6.), Color::WHITE, 0.);
        d.fill_circle(1., 2., 3., Color::WHITE.with_alpha(0));
        d.fill_rect(0., 0., -1., 2., Color::WHITE);
        assert_eq!(d, good);
    }
    #[test]
    fn quarter_arcs_use_one_path_and_preserve_straight_argb() {
        let mut d = Drawing::new(100, 50);
        d.fill_circle(10., 20., 5., Color::rgb(5, 6, 7).with_alpha(96));
        let e = d.elements();
        assert_eq!(e.len(), 7);
        assert_eq!(e[0].data[..2], [10., 15.]);
        assert!(e[1..5].iter().all(|item| item.op == Op::Cubic));
        assert_eq!(e[5].op, Op::Close);
        assert_eq!(e[6].argb, 0x60050607);
    }
}
