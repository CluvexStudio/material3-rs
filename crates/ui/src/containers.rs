use material3_render::Size;

use crate::canvas::Canvas;
use crate::layout::{Align, Arrange, Axis, Constraints, Cross, MeasureCx, Policy};
use crate::modifier::{Insets, Modifier};
use crate::state::Val;
use crate::ui::Ui;

macro_rules! modifiers {
    () => {
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.modifier = self.modifier.then(modifier);
            self
        }

        pub fn padding(mut self, padding: impl Into<Val<Insets>>) -> Self {
            self.modifier = self.modifier.padding(padding);
            self
        }

        pub fn fill_width(mut self) -> Self {
            self.modifier = self.modifier.fill_width();
            self
        }

        pub fn fill(mut self) -> Self {
            self.modifier = self.modifier.fill();
            self
        }

        pub fn weight(mut self, weight: f32) -> Self {
            self.modifier = self.modifier.weight(weight);
            self
        }
    };
}

#[derive(Clone)]
#[must_use]
pub struct Row {
    modifier: Modifier,
    arrange: Arrange,
    cross: Cross,
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}

impl Row {
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), arrange: Arrange::START, cross: Cross::CENTER }
    }

    modifiers!();

    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    pub fn spaced(self, gap: f32) -> Self {
        self.arrange(Arrange::spaced(gap))
    }

    pub fn align(mut self, cross: Cross) -> Self {
        self.cross = cross;
        self
    }

    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let Self { modifier, arrange, cross } = self;
        ui.node(modifier, Policy::Linear { axis: Axis::Horizontal, arrange, cross }, content)
    }
}

#[derive(Clone)]
#[must_use]
pub struct Column {
    modifier: Modifier,
    arrange: Arrange,
    cross: Cross,
}

impl Default for Column {
    fn default() -> Self {
        Self::new()
    }
}

impl Column {
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), arrange: Arrange::START, cross: Cross::START }
    }

    modifiers!();

    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    pub fn spaced(self, gap: f32) -> Self {
        self.arrange(Arrange::spaced(gap))
    }

    pub fn align(mut self, cross: Cross) -> Self {
        self.cross = cross;
        self
    }

    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let Self { modifier, arrange, cross } = self;
        ui.node(modifier, Policy::Linear { axis: Axis::Vertical, arrange, cross }, content)
    }
}

#[doc(alias = "Box")]
#[derive(Clone)]
#[must_use]
pub struct Stack {
    modifier: Modifier,
    align: Align,
    stretch: bool,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Stack {
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), align: Align::TOP_START, stretch: false }
    }

    modifiers!();

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn stretch(mut self) -> Self {
        self.stretch = true;
        self
    }

    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.node(self.modifier, Policy::Box(self.align, self.stretch), content)
    }
}

#[doc(alias = "FlowRow")]
#[doc(alias = "FlowColumn")]
#[derive(Clone)]
#[must_use]
pub struct Flow {
    modifier: Modifier,
    gap: Size,
    arrange: f32,
    cross: f32,
}

impl Default for Flow {
    fn default() -> Self {
        Self::new()
    }
}

impl Flow {
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), gap: Size::ZERO, arrange: -1.0, cross: 0.0 }
    }

    modifiers!();

    pub fn spaced(mut self, between: f32, lines: f32) -> Self {
        self.gap = Size::new(between, lines);
        self
    }

    pub fn centered(mut self) -> Self {
        self.arrange = 0.0;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let Self { modifier, gap, arrange, cross } = self;
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let child = Constraints::new(0.0, c.max_width, 0.0, f32::INFINITY);
            let mut lines: Vec<(usize, Size)> = Vec::new();
            for i in 0..cx.len() {
                let size = cx.measure(i, child);
                match lines.last_mut() {
                    Some((_, line)) if line.width + gap.width + size.width <= c.max_width => {
                        line.width += gap.width + size.width;
                        line.height = line.height.max(size.height);
                    }
                    _ => lines.push((i, size)),
                }
            }
            let width = lines.iter().fold(0.0f32, |w, (_, line)| w.max(line.width));
            let width = c.constrain_width(width);
            let mut y = 0.0;
            for (n, &(first, line)) in lines.iter().enumerate() {
                let end = lines.get(n + 1).map_or(cx.len(), |next| next.0);
                let mut x = (width - line.width) * 0.5 * (1.0 + arrange);
                for i in first..end {
                    let size = cx.size(i);
                    let top = (line.height - size.height) * 0.5 * (1.0 + cross);
                    cx.place_start(i, x, y + top, width);
                    x += size.width + gap.width;
                }
                y += line.height + gap.height;
            }
            Size::new(width, c.constrain_height((y - gap.height).max(0.0)))
        };
        ui.layout(modifier, measure, content);
    }
}

impl Ui<'_> {
    #[track_caller]
    pub fn row<R>(&mut self, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Row::new().show(self, content)
    }

    #[track_caller]
    pub fn column<R>(&mut self, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Column::new().show(self, content)
    }

    #[track_caller]
    pub fn stack<R>(&mut self, modifier: Modifier, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Stack::new().modifier(modifier).show(self, content)
    }

    #[doc(alias = "Spacer")]
    #[track_caller]
    pub fn space(&mut self, modifier: Modifier) {
        self.node(modifier, Policy::Empty, |_| ());
    }

    #[track_caller]
    pub fn canvas(&mut self, modifier: Modifier, draw: impl Fn(&mut Canvas<'_>) + 'static) {
        self.space(modifier.draw_behind(draw));
    }
}
