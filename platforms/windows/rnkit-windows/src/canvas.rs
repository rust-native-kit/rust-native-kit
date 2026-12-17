//! A clipped WinUI canvas in a Viewbox. Pointer coordinates are requested
//! relative to the inner logical surface, independently of DPI and scale.
use crate::pointer::Input;
use rnkit_canvas::{Cache, Op, Scene, Surface};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Automation::AutomationProperties,
        Controls::{Canvas, Grid, Viewbox},
        FrameworkElement,
        Media::{
            BezierSegment, FillRule, LineSegment, PathFigure, PathGeometry, PenLineCap,
            PenLineJoin, QuadraticBezierSegment, RectangleGeometry, SolidColorBrush, Stretch,
        },
        Shapes::Path,
    },
    Windows::{
        Foundation::{Point, Rect},
        UI::Color,
    },
};
use windows_core::{EventRevoker, HSTRING, Interface, Result};

fn brush(argb: u32) -> Result<SolidColorBrush> {
    let [a, r, g, b] = argb.to_be_bytes();
    SolidColorBrush::CreateInstanceWithColor(Color {
        A: a,
        R: r,
        G: g,
        B: b,
    })
}

pub(super) struct Binding {
    pub grid: Grid,
    canvas: Canvas,
    cache: Cache,
    _events: Vec<EventRevoker>,
}
impl Binding {
    pub fn new(frame: &Surface, id: u64, send: &Input) -> Result<(Self, FrameworkElement)> {
        let grid = Grid::new()?;
        let scale = Viewbox::new()?;
        let canvas = Canvas::new()?;
        canvas.SetWidth(frame.width.into())?;
        canvas.SetHeight(frame.height.into())?;
        canvas.SetBackground(&brush(0)?)?;
        let bounds = RectangleGeometry::new()?;
        bounds.SetRect(Rect {
            X: 0.,
            Y: 0.,
            Width: frame.width as f32,
            Height: frame.height as f32,
        })?;
        canvas.SetClip(&bounds)?;
        scale.SetStretch(Stretch::Fill)?;
        scale.SetChild(&canvas)?;
        grid.Children()?.Append(&scale)?;
        let element = grid.cast::<FrameworkElement>()?;
        if !frame.alt.is_empty() {
            AutomationProperties::SetName(&element, &HSTRING::from(&frame.alt))?;
        }
        let events = if frame.interactive {
            crate::pointer::bind(&canvas.cast()?, id, send, true)?
        } else {
            canvas.SetIsHitTestVisible(false)?;
            Vec::new()
        };
        Ok((
            Self {
                grid,
                canvas,
                cache: Cache::default(),
                _events: events,
            },
            element,
        ))
    }

    pub fn set(&mut self, scene: &Scene) -> Result<()> {
        let (keep, tail) = self.cache.replace(scene);
        let shapes = self.canvas.Children()?;
        let count = shapes.Size()?;
        for _ in keep as u32..count {
            shapes.RemoveAtEnd()?;
        }
        let mut geometry = None;
        let mut figure: Option<PathFigure> = None;
        for element in tail {
            let [x, y, a, b, c, d] = element.data;
            let point = Point { X: x, Y: y };
            match element.op {
                Op::Move => {
                    if geometry.is_none() {
                        let path = PathGeometry::new()?;
                        path.SetFillRule(FillRule::Nonzero)?;
                        geometry = Some(path);
                    }
                    let f = PathFigure::new()?;
                    f.SetStartPoint(point)?;
                    f.SetIsFilled(true)?;
                    geometry.as_ref().unwrap().Figures()?.Append(&f)?;
                    figure = Some(f);
                }
                Op::Line => {
                    let line = LineSegment::new()?;
                    line.SetPoint(point)?;
                    figure.as_ref().unwrap().Segments()?.Append(&line)?;
                }
                Op::Quad => {
                    let curve = QuadraticBezierSegment::new()?;
                    curve.SetPoint1(point)?;
                    curve.SetPoint2(Point { X: a, Y: b })?;
                    figure.as_ref().unwrap().Segments()?.Append(&curve)?;
                }
                Op::Cubic => {
                    let curve = BezierSegment::new()?;
                    curve.SetPoint1(point)?;
                    curve.SetPoint2(Point { X: a, Y: b })?;
                    curve.SetPoint3(Point { X: c, Y: d })?;
                    figure.as_ref().unwrap().Segments()?.Append(&curve)?;
                }
                Op::Close => {
                    figure.take().unwrap().SetIsClosed(true)?;
                }
                Op::Stroke | Op::Fill => {
                    let shape = Path::new()?;
                    shape.SetStretch(Stretch::None)?;
                    shape.SetIsHitTestVisible(false)?;
                    shape.SetData(&geometry.take().expect("a painted path"))?;
                    let color = brush(element.argb)?;
                    if element.op == Op::Fill {
                        shape.SetFill(&color)?;
                    } else {
                        shape.SetStroke(&color)?;
                        shape.SetStrokeThickness(x.into())?;
                        shape.SetStrokeStartLineCap(PenLineCap::Round)?;
                        shape.SetStrokeEndLineCap(PenLineCap::Round)?;
                        shape.SetStrokeLineJoin(PenLineJoin::Round)?;
                    }
                    shapes.Append(&shape)?;
                    figure = None;
                }
            }
        }
        Ok(())
    }
}
