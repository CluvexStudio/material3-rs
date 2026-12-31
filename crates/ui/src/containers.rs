use material3_render::Size;

use crate::canvas::Canvas;
use crate::layout::{Align, Arrange, Axis, Constraints, Cross, MeasureCx, Policy};
use crate::modifier::{Insets, Modifier};
use crate::state::Val;
use crate::ui::Ui;

macro_rules! modifiers {
    () => {
        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.modifier = self.modifier.then(modifier);
            self
        }

        /// Adds space around the content, in dp. Several calls add up.
        pub fn padding(mut self, padding: impl Into<Val<Insets>>) -> Self {
            self.modifier = self.modifier.padding(padding);
            self
        }

        /// Takes the whole available width.
        pub fn fill_width(mut self) -> Self {
            self.modifier = self.modifier.fill_width();
            self
        }

        /// Takes the whole available width and height.
        pub fn fill(mut self) -> Self {
            self.modifier = self.modifier.fill();
            self
        }

        /// Takes a share of the space that is left in the surrounding [`Row`] or [`Column`].
        ///
        /// See [`Modifier::weight`].
        pub fn weight(mut self, weight: f32) -> Self {
            self.modifier = self.modifier.weight(weight);
            self
        }
    };
}

/// A container that places its content side by side, from the start to the end.
///
/// Elements are measured in order, and each may take the width that the ones before have left.
/// Elements with [`Modifier::weight`] share the rest. In right-to-left layouts the start is on the
/// right.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Row::new().padding(16.0).spaced(8.0).show(ui, |ui| {
///     ui.space(Modifier::new().square(40.0).background(Color::rgb(0x6750a4), Shape::PILL));
///     let name = TextSpec::new("Ada Lovelace", TextStyle::default());
///     ui.text_node(Modifier::new().weight(1.0), name, Color::BLACK);
/// });
/// # }
/// ```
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
    /// Creates a row that starts at the start edge and centers its content vertically.
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), arrange: Arrange::START, cross: Cross::CENTER }
    }

    modifiers!();

    /// Sets how the content is distributed over the width. The default is [`Arrange::START`].
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Puts `gap` dp between the elements. This replaces the arrangement.
    pub fn spaced(self, gap: f32) -> Self {
        self.arrange(Arrange::spaced(gap))
    }

    /// Sets the vertical alignment. The default is [`Cross::CENTER`].
    ///
    /// [`Modifier::align`] overrides it for one element.
    pub fn align(mut self, cross: Cross) -> Self {
        self.cross = cross;
        self
    }

    /// Adds the row to the interface and returns the result of `content`.
    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let Self { modifier, arrange, cross } = self;
        ui.node(modifier, Policy::Linear { axis: Axis::Horizontal, arrange, cross }, content)
    }
}

/// A container that places its content one below the other.
///
/// Elements are measured in order, and each may take the height that the ones before have left.
/// Elements with [`Modifier::weight`] share the rest. A column does not scroll by itself, see
/// [`Modifier::vertical_scroll`] and [`LazyList`](crate::LazyList).
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Column::new().fill_width().padding(16.0).spaced(4.0).align(Cross::CENTER).show(ui, |ui| {
///     for name in ["Monday", "Tuesday", "Wednesday"] {
///         let text = TextSpec::new(name, TextStyle::default());
///         ui.text_node(Modifier::new(), text, Color::BLACK);
///     }
/// });
/// # }
/// ```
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
    /// Creates a column that starts at the top and aligns its content to the start edge.
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), arrange: Arrange::START, cross: Cross::START }
    }

    modifiers!();

    /// Sets how the content is distributed over the height. The default is [`Arrange::START`].
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Puts `gap` dp between the elements. This replaces the arrangement.
    pub fn spaced(self, gap: f32) -> Self {
        self.arrange(Arrange::spaced(gap))
    }

    /// Sets the horizontal alignment. The default is [`Cross::START`].
    ///
    /// [`Modifier::align`] overrides it for one element.
    pub fn align(mut self, cross: Cross) -> Self {
        self.cross = cross;
        self
    }

    /// Adds the column to the interface and returns the result of `content`.
    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let Self { modifier, arrange, cross } = self;
        ui.node(modifier, Policy::Linear { axis: Axis::Vertical, arrange, cross }, content)
    }
}

/// A container that places its content on top of each other.
///
/// It is as large as its largest element. The first element is at the back, unless
/// [`Modifier::z_index`] says otherwise.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>, photo: Image) {
/// Stack::new().align(Align::BOTTOM_END).show(ui, |ui| {
///     Picture::new(photo).label("Harbor at night").show(ui);
///     let badge = Modifier::new().square(12.0).background(Color::rgb(0xb3261e), Shape::PILL);
///     ui.space(badge);
/// });
/// # }
/// ```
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
    /// Creates a stack that aligns its content to the top start corner.
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), align: Align::TOP_START, stretch: false }
    }

    modifiers!();

    /// Sets the alignment of the content. The default is [`Align::TOP_START`].
    ///
    /// [`Modifier::align`] overrides it for one element.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Makes every element at least as large as the minimum size of the stack.
    ///
    /// By default elements are as small as they want.
    pub fn stretch(mut self) -> Self {
        self.stretch = true;
        self
    }

    /// Adds the stack to the interface and returns the result of `content`.
    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.node(self.modifier, Policy::Box(self.align, self.stretch), content)
    }
}

/// A container that places its content side by side and continues in a new line when a line is
/// full.
///
/// The elements of a line are centered vertically. In right-to-left layouts lines start on the
/// right.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Flow::new().spaced(8.0, 4.0).show(ui, |ui| {
///     for tag in ["Vegetarian", "Quick", "Spicy", "Under 10 dollars"] {
///         let text = TextSpec::new(tag, TextStyle::default());
///         ui.text_node(Modifier::new().padding_xy(12.0, 6.0), text, Color::BLACK);
///     }
/// });
/// # }
/// ```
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
    /// Creates a container without gaps, whose lines begin at the start edge.
    pub fn new() -> Self {
        Self { modifier: Modifier::new(), gap: Size::ZERO, arrange: -1.0, cross: 0.0 }
    }

    modifiers!();

    /// Puts `between` dp between the elements of a line and `lines` dp between the lines.
    pub fn spaced(mut self, between: f32, lines: f32) -> Self {
        self.gap = Size::new(between, lines);
        self
    }

    /// Centers every line horizontally.
    pub fn centered(mut self) -> Self {
        self.arrange = 0.0;
        self
    }

    /// Adds the container to the interface.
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
    /// Adds a [`Row`] with default settings and returns the result of `content`.
    #[track_caller]
    pub fn row<R>(&mut self, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Row::new().show(self, content)
    }

    /// Adds a [`Column`] with default settings and returns the result of `content`.
    #[track_caller]
    pub fn column<R>(&mut self, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Column::new().show(self, content)
    }

    /// Adds a [`Stack`] with the given modifier and returns the result of `content`.
    #[track_caller]
    pub fn stack<R>(&mut self, modifier: Modifier, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        Stack::new().modifier(modifier).show(self, content)
    }

    /// Adds an empty element, for example as a gap or a colored area. The modifier sets its size.
    #[doc(alias = "Spacer")]
    #[track_caller]
    pub fn space(&mut self, modifier: Modifier) {
        self.node(modifier, Policy::Empty, |_| ());
    }

    /// Adds an element that `draw` paints. The modifier sets its size.
    ///
    /// When a state that `draw` reads changes, the element is only drawn again. See [`Canvas`].
    #[track_caller]
    pub fn canvas(&mut self, modifier: Modifier, draw: impl Fn(&mut Canvas<'_>) + 'static) {
        self.space(modifier.draw_behind(draw));
    }
}
