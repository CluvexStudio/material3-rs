use std::ops::Range;
use std::rc::Rc;

use material3_ui::{
    Brush, Canvas, Click, CursorIcon, Interaction, Modifier, Path, Radii, Rect, Role, Semantics,
    Shape, Size, SpanStyle, State, TextPart, Ui, Val,
};

use crate::theme::{Material, Theme};

const CORNER: f32 = 4.0;
const OBJECT: char = '\u{fffc}';

/// A part of a text: a range of bytes, or a `&str`, which means its first occurrence.
pub trait Part {
    /// Returns the bytes of `text` that belong to the part, or `None` if it is not in the text.
    fn within(&self, text: &str) -> Option<Range<usize>>;
}

impl Part for Range<usize> {
    fn within(&self, text: &str) -> Option<Range<usize>> {
        text.get(self.clone()).map(|_| self.clone())
    }
}

impl Part for &str {
    fn within(&self, text: &str) -> Option<Range<usize>> {
        let start = text.find(self).filter(|_| !self.is_empty())?;
        Some(start..start + self.len())
    }
}

#[derive(Clone)]
pub(crate) struct Link {
    pub range: Range<usize>,
    pub style: Option<SpanStyle>,
    pub on_click: Rc<dyn Fn()>,
}

#[derive(Clone)]
pub(crate) struct Inline {
    pub range: Range<usize>,
    pub size: Size,
    pub content: Rc<dyn Fn(&mut Ui<'_>)>,
}

pub(crate) struct Mixed {
    pub text: String,
    replaced: Vec<Range<usize>>,
}

impl Mixed {
    pub fn new(text: &str, inlines: &mut Vec<Inline>) -> Self {
        inlines.sort_by_key(|inline| inline.range.start);
        let (mut end, mut mixed) = (0, String::new());
        inlines.retain(|Inline { range, .. }| {
            let fits = range.start >= end && text.get(range.clone()).is_some();
            if fits {
                mixed.push_str(&text[end..range.start]);
                mixed.push(OBJECT);
                end = range.end;
            }
            fits
        });
        mixed.push_str(&text[end..]);
        Self { text: mixed, replaced: inlines.iter().map(|inline| inline.range.clone()).collect() }
    }

    fn place(&self, at: usize) -> usize {
        let before = self.replaced.iter().take_while(|range| range.start < at);
        before.fold(at, |place, range| {
            let gone = at.min(range.end) - range.start;
            place - gone + OBJECT.len_utf8()
        })
    }

    pub fn range(&self, range: &Range<usize>) -> Range<usize> {
        self.place(range.start)..self.place(range.end)
    }

    pub fn parts(&self, inlines: &[Inline]) -> Vec<TextPart> {
        let place = |inline: &Inline| TextPart::Inside(self.place(inline.range.start), inline.size);
        inlines.iter().map(place).collect()
    }
}

pub(crate) fn link(ui: &mut Ui<'_>, words: &str, link: Link, lines: State<Rc<[Rect]>>) {
    let (interaction, theme) = (ui.interaction(), ui.theme());
    let shape = Val::new(move || {
        let lines = lines.get();
        Shape::path(move |_, _| outline(&lines))
    });
    let on_click = link.on_click;
    let modifier = Modifier::new()
        .draw_front(move |c| feedback(c, &theme, interaction, &lines.get()))
        .touch_target()
        .clip(shape)
        .cursor(CursorIcon::Pointer)
        .semantics(Semantics::role(Role::Link).label(words))
        .click(Click::new(interaction, move || on_click()));
    ui.stack(modifier, |_| ());
}

fn outline(lines: &[Rect]) -> Path {
    Path::build(|path| {
        for line in lines {
            path.rect(*line);
        }
    })
}

fn feedback(c: &mut Canvas<'_>, theme: &Theme, interaction: Interaction, lines: &[Rect]) {
    let is_focused = interaction.is_focus_visible();
    let (corners, colors, style) = (Radii::all(CORNER), &theme.colors, &theme.feedback);
    if let Some(ring) = style.ring.filter(|_| is_focused) {
        let brush = Brush::Solid(ring.outer.color.unwrap_or(colors.secondary));
        let width = ring.outer.width;
        lines.iter().for_each(|line| c.stroke_rrect(line.expand(width), corners, width, &brush));
        return;
    }
    let tint = match (interaction.is_pressed(), is_focused) {
        (true, _) => style.pressed,
        (false, true) => style.focused,
        (false, false) => return,
    };
    let brush = Brush::Solid(style.color.unwrap_or(colors.primary).fade(tint));
    lines.iter().for_each(|line| c.fill_rrect(*line, corners, &brush));
}

pub(crate) fn link_style(theme: &Theme) -> SpanStyle {
    SpanStyle { color: Some(theme.colors.primary), underline: true, ..SpanStyle::default() }
}
