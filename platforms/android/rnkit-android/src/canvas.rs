//! Android Canvas and MotionEvent through the generated SDK. No retained
//! Activity, and no Kotlin property bridge on the input or drawing path.
use crate::pointer::{Input, Stream};
use rnkit_android_sdk::{
    Env, Global, Reference,
    android::{
        content::Context,
        graphics::{Canvas, Paint, Paint_Cap, Paint_Join, Paint_Style, Path},
        view::View,
    },
    extend_local,
};
use rnkit_canvas::{Cache, Op, Scene, Surface};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

struct Figure {
    path: Global<Path>,
    paint: Global<Paint>,
}
type Figures = RefCell<Vec<Figure>>;

struct Pad {
    input: Option<Stream>,
    content: Weak<Figures>,
    width: f32,
    height: f32,
}

impl Pad {
    fn draw(&self, env: Env<'_>, view: &View, canvas: &Canvas) {
        let Some(figures) = self.content.upgrade() else {
            return;
        };
        let saved = canvas.save();
        canvas.scale_float_float(
            view.get_width() as f32 / self.width,
            view.get_height() as f32 / self.height,
        );
        for figure in figures.borrow().iter() {
            canvas.draw_path(figure.path.get(env), figure.paint.get(env));
        }
        canvas.restore_to_count(saved);
    }
}

pub(super) struct Binding {
    view: Global<View>,
    content: Rc<Figures>,
    cache: Cache,
}

impl Binding {
    pub fn new(env: Env<'_>, context: &Context, frame: &Surface, id: u64, input: &Input) -> Self {
        let content = Rc::new(Figures::default());
        let class = extend_local::<View, Pad>(env, |class| {
            class.on_draw(|pad, this, canvas| pad.draw(this.env(), this, canvas));
            class.on_touch_event(|pad, this, event| {
                event.is_some_and(|event| {
                    pad.input
                        .as_ref()
                        .is_some_and(|stream| stream.touch(this.env(), this, event, false))
                })
            });
            class.on_hover_event(|pad, this, event| {
                if let (Some(event), Some(stream)) = (event, &pad.input) {
                    stream.touch(this.env(), this, event, true);
                }
                this.above().on_hover_event(event)
            });
        });
        let pad = Pad {
            width: frame.width as f32,
            height: frame.height as f32,
            input: frame
                .interactive
                .then(|| Stream::drawing(input, id, frame.width as f32, frame.height as f32)),
            content: Rc::downgrade(&content),
        };
        let view = class.new_context(env, pad, context);
        view.set_will_not_draw(false);
        if !frame.alt.is_empty() {
            view.set_content_description(&frame.alt);
        }
        Self {
            view: view.global(),
            content,
            cache: Cache::default(),
        }
    }
    pub fn view<'a>(&'a self, env: Env<'a>) -> &'a View {
        self.view.get(env)
    }
    pub fn set(&mut self, env: Env<'_>, scene: &Scene) {
        let (keep, tail) = self.cache.replace(scene);
        let mut figures = self.content.borrow_mut();
        figures.truncate(keep);
        let mut start = scene.0.elements().len() - tail.len();
        for e in tail {
            if !matches!(e.op, Op::Fill | Op::Stroke) {
                continue;
            }
            // Path and Paint outlive this temporary JNI frame. The frame
            // bounds local references even when a drawing has many figures.
            let drawing = scene.0.clone();
            let (figure, next) = env.frame(move |env| {
                let path = Path::new(env);
                let paint = Paint::new_int(env, Paint::ANTI_ALIAS_FLAG);
                let mut i = start;
                for cmd in &drawing.elements()[start..] {
                    i += 1;
                    let [x, y, a, b, c, d] = cmd.data;
                    match cmd.op {
                        Op::Move => path.move_to(x, y),
                        Op::Line => path.line_to(x, y),
                        Op::Quad => path.quad_to(x, y, a, b),
                        Op::Cubic => path.cubic_to(x, y, a, b, c, d),
                        Op::Close => path.close(),
                        Op::Fill | Op::Stroke => {
                            paint.set_color(cmd.argb as i32);
                            if cmd.op == Op::Stroke {
                                paint.set_style(Paint_Style::stroke(env));
                                paint.set_stroke_cap(Paint_Cap::round(env));
                                paint.set_stroke_join(Paint_Join::round(env));
                                paint.set_stroke_width(x);
                            }
                            break;
                        }
                    }
                }
                (
                    Figure {
                        path: path.global(),
                        paint: paint.global(),
                    },
                    i,
                )
            });
            figures.push(figure);
            start = next;
        }
        drop(figures);
        self.view.get(env).invalidate();
    }
}
