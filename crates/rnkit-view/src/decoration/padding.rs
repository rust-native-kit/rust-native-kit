//! A shared getter runs once even when it supplies all four edges. Replacing
//! an axis drops the closures that no longer contribute to any edge.
use super::{Attributes, Insets, Prop, resolve};

pub(super) enum Padding {
    Fixed(Insets),
    Uniform(Box<dyn Fn() -> u16>),
    Axes(Box<[Pair; 2]>),
}

pub(super) enum Pair {
    Same(Prop<u16>),
    Edges(Prop<u16>, Prop<u16>),
}

impl Pair {
    fn values(&self) -> (u16, u16) {
        match self {
            Self::Same(n) => {
                let n = resolve(n);
                (n, n)
            }
            Self::Edges(a, b) => (resolve(a), resolve(b)),
        }
    }

    fn fixed(&self) -> bool {
        matches!(
            self,
            Self::Same(Prop::Fixed(_)) | Self::Edges(Prop::Fixed(_), Prop::Fixed(_))
        )
    }
}

impl Padding {
    pub(super) fn dynamic(&self) -> bool {
        match self {
            Self::Fixed(_) => false,
            Self::Uniform(_) => true,
            Self::Axes(axes) => !axes.iter().all(Pair::fixed),
        }
    }

    pub(super) fn read(&self) -> Insets {
        match self {
            Self::Fixed(value) => *value,
            Self::Uniform(get) => Insets::all(get()),
            Self::Axes(axes) => {
                let (start, end) = axes[0].values();
                let (top, bottom) = axes[1].values();
                Insets {
                    start,
                    top,
                    end,
                    bottom,
                }
            }
        }
    }

    pub(super) fn edges(
        start: Prop<u16>,
        top: Prop<u16>,
        end: Prop<u16>,
        bottom: Prop<u16>,
    ) -> Self {
        match (start, top, end, bottom) {
            (Prop::Fixed(start), Prop::Fixed(top), Prop::Fixed(end), Prop::Fixed(bottom)) => {
                Self::Fixed(Insets {
                    start,
                    top,
                    end,
                    bottom,
                })
            }
            (start, top, end, bottom) => Self::Axes(Box::new([
                Pair::Edges(start, end),
                Pair::Edges(top, bottom),
            ])),
        }
    }

    fn axis(self, index: usize, amount: Prop<u16>) -> Self {
        match self {
            Self::Uniform(get) => {
                let mut axes = [Pair::Same(amount), Pair::Same(Prop::Dynamic(get))];
                axes.swap(0, index);
                Self::Axes(Box::new(axes))
            }
            Self::Axes(mut axes) => {
                axes[index] = Pair::Same(amount);
                Self::Axes(axes)
            }
            Self::Fixed(mut old) => match amount {
                Prop::Fixed(n) => {
                    if index == 0 {
                        old.start = n;
                        old.end = n;
                    } else {
                        old.top = n;
                        old.bottom = n;
                    }
                    Self::Fixed(old)
                }
                Prop::Dynamic(_) => {
                    let (a, b) = if index == 0 {
                        (old.top, old.bottom)
                    } else {
                        (old.start, old.end)
                    };
                    let mut axes = [
                        Pair::Same(amount),
                        Pair::Edges(Prop::Fixed(a), Prop::Fixed(b)),
                    ];
                    axes.swap(0, index);
                    Self::Axes(Box::new(axes))
                }
            },
        }
    }
}

impl Attributes {
    pub(crate) fn set_padding(&mut self, amount: Prop<u16>) {
        match amount {
            Prop::Fixed(n) => {
                self.layout.padding = n;
                if let Some(layers) = self.layers.as_mut() {
                    layers.padding = None;
                }
            }
            Prop::Dynamic(get) => {
                self.layout.padding = 0;
                self.layers.get_or_insert_with(Default::default).padding =
                    Some(Padding::Uniform(get));
            }
        }
    }

    pub(super) fn set_axis(&mut self, index: usize, amount: Prop<u16>) {
        let layers = self.layers.get_or_insert_with(Default::default);
        layers.padded[index] = true;
        let previous = layers
            .padding
            .take()
            .unwrap_or(Padding::Fixed(Insets::all(self.layout.padding)));
        layers.padding = Some(previous.axis(index, amount));
    }
}
