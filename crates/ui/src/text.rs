use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use material3_render::{Brush, Color, GlyphRun, Point, Rect, Scene, Size};
use parley::fontique::GenericFamily;
use parley::{
    Affinity, Alignment, AlignmentOptions, BaseDirection, BreakReason, Cursor, FontFamily,
    FontFamilyName, FontStyle, FontWeight, FontWidth, InlineBox, Layout, LayoutContext, LineBreak,
    LineHeight, OverflowWrap, PositionedLayoutItem, Selection, StyleProperty, TextWrapMode,
    VerticalAlign,
};

use crate::fonts::{self, FindFont, Library};
use crate::state::{State, Val};
use crate::words::{self, FindWords};

pub(crate) const OBJECT: char = '\u{fffc}';
const MIDDLE: f32 = 0.355;

#[doc(alias = "FontFamily")]
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Family {
    #[default]
    Default,
    Serif,
    Monospace,
    Named(Rc<str>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

#[doc(alias = "TextOverflow")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overflow {
    #[default]
    Clip,
    Ellipsis,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub family: Family,
    pub size: f32,
    pub weight: f32,
    pub width: f32,
    pub italic: bool,
    pub line_height: Option<f32>,
    pub tracking: f32,
    pub underline: bool,
    pub strikethrough: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            family: Family::Default,
            size: 16.0,
            weight: 400.0,
            width: 100.0,
            italic: false,
            line_height: Some(24.0),
            tracking: 0.5,
            underline: false,
            strikethrough: false,
        }
    }
}

impl TextStyle {
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn with_weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    pub fn resized(mut self, size: f32) -> Self {
        let scale = size / self.size;
        self.line_height = self.line_height.map(|height| height * scale);
        self.with_size(size)
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let nearest = if t < 0.5 { self } else { other };
        Self {
            size: mix(self.size, other.size),
            weight: mix(self.weight, other.weight),
            width: mix(self.width, other.width),
            line_height: self.line_height.zip(other.line_height).map(|(a, b)| mix(a, b)),
            tracking: mix(self.tracking, other.tracking),
            ..nearest.clone()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpanStyle {
    pub color: Option<Color>,
    pub background: Option<Color>,
    pub weight: Option<f32>,
    pub size: Option<f32>,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub family: Option<Family>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextPart {
    Over(Range<usize>, State<Rc<[Rect]>>),
    Inside(usize, Size),
}

#[doc(alias = "TextAutoSize")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoSize {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl AutoSize {
    fn find(self, mut fits: impl FnMut(f32) -> bool) -> f32 {
        let step = self.step.max(0.01);
        let size = |i: u32| self.min + i as f32 * step;
        let (mut low, mut high) = (0, ((self.max - self.min).max(0.0) / step + 1e-3) as u32);
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(size(middle)) { low = middle } else { high = middle - 1 }
        }
        size(low)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextSpec {
    pub text: Rc<str>,
    pub spans: Rc<[(Range<usize>, SpanStyle)]>,
    pub parts: Rc<[TextPart]>,
    pub style: TextStyle,
    pub auto_size: Option<AutoSize>,
    pub align: TextAlign,
    pub max_lines: usize,
    pub min_lines: usize,
    pub overflow: Overflow,
    pub wrap: bool,
    pub rtl: bool,
    pub live_style: Option<Val<TextStyle>>,
}

impl TextSpec {
    pub fn new(text: impl Into<Rc<str>>, style: TextStyle) -> Self {
        Self {
            text: text.into(),
            spans: Rc::new([]),
            parts: Rc::new([]),
            style,
            auto_size: None,
            align: TextAlign::Start,
            max_lines: usize::MAX,
            min_lines: 1,
            overflow: Overflow::Clip,
            wrap: true,
            rtl: false,
            live_style: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ink {
    color: Option<Color>,
    background: Option<Color>,
}

fn inks(spans: &[(Range<usize>, SpanStyle)], len: usize) -> Vec<(Range<usize>, Ink)> {
    let colored = spans.iter().filter(|(_, s)| s.color.is_some() || s.background.is_some());
    if spans.iter().all(|(_, span)| span.background.is_none()) {
        let ink = |color| Ink { color, background: None };
        return colored.map(|(range, span)| (range.clone(), ink(span.color))).collect();
    }
    let colored: Vec<_> = colored.collect();
    let mut places: Vec<usize> =
        colored.iter().flat_map(|(range, _)| [range.start.min(len), range.end.min(len)]).collect();
    places.sort_unstable();
    places.dedup();
    let ink = |at: usize| {
        let spans = colored.iter().filter(|(range, _)| range.contains(&at));
        spans.fold(Ink::default(), |ink, (_, span)| Ink {
            color: span.color.or(ink.color),
            background: span.background.or(ink.background),
        })
    };
    let parts = places.windows(2).map(|ends| (ends[0]..ends[1], ink(ends[0])));
    parts.filter(|(_, ink)| *ink != Ink::default()).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub text: Range<usize>,
    pub bounds: Rect,
    pub baseline: f32,
}

#[doc(alias = "TextLayoutResult")]
#[derive(Clone)]
pub struct TextLayout {
    pub(crate) id: u64,
    layout: Layout<Ink>,
    size: Size,
    lines: usize,
    text: Rc<str>,
    end: usize,
    is_cut_off: bool,
}

impl TextLayout {
    pub(crate) fn next_id() -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn of_editor(id: u64, layout: &Layout<Ink>, text: &str, lines: usize) -> Self {
        let lines = lines.min(layout.len());
        let bottom = lines.checked_sub(1).and_then(|i| layout.get(i));
        let height = bottom.map_or(0.0, |line| line.metrics().block_max_coord);
        Self {
            id,
            layout: layout.clone(),
            size: Size::new(layout.full_width(), height),
            lines,
            text: text.into(),
            end: text.len(),
            is_cut_off: layout.len() > lines,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn size(&self) -> Size {
        self.size
    }

    #[doc(alias = "hasVisualOverflow")]
    #[doc(alias = "isLineEllipsized")]
    pub fn is_cut_off(&self) -> bool {
        self.is_cut_off
    }

    pub fn lines(&self) -> impl Iterator<Item = TextLine> {
        self.layout.lines().take(self.lines).map(|line| {
            let (text, m) = (line.text_range(), *line.metrics());
            let left = if self.layout.is_rtl() { m.offset + m.hanging_advance } else { m.offset };
            let width = m.advance - m.hanging_advance;
            TextLine {
                text: text.start.min(self.end)..text.end.min(self.end),
                bounds: Rect::new(left, m.block_min_coord, left + width, m.block_max_coord),
                baseline: m.baseline,
            }
        })
    }

    #[doc(alias = "getOffsetForPosition")]
    pub fn index_at(&self, at: Point) -> usize {
        Cursor::from_point(&self.layout, at.x, at.y).index().min(self.end)
    }

    #[doc(alias = "getCursorRect")]
    pub fn caret(&self, index: usize) -> Rect {
        let index = self.text.floor_char_boundary(index.min(self.end));
        let caret = Cursor::from_byte_index(&self.layout, index, Affinity::Downstream);
        let r = caret.geometry(&self.layout, 0.0);
        Rect::new(r.x0 as f32, r.y0 as f32, r.x1 as f32, r.y1 as f32)
    }

    pub fn first_baseline(&self) -> f32 {
        self.layout.first_baseline().unwrap_or(self.size.height)
    }

    pub fn last_baseline(&self) -> f32 {
        let last = self.lines.min(self.layout.len()).checked_sub(1);
        last.and_then(|i| self.layout.get(i))
            .map_or(self.size.height, |line| line.metrics().baseline)
    }

    pub fn line_count(&self) -> usize {
        self.lines
    }

    #[doc(alias = "getPathForRange")]
    #[doc(alias = "getBoundingBox")]
    pub fn rects(&self, range: Range<usize>) -> Vec<Rect> {
        rects(&self.layout, self.lines, range)
    }

    pub(crate) fn places(&self, parts: &[TextPart]) -> Vec<Vec<Rect>> {
        places(&self.layout, self.lines, parts)
    }

    pub fn paint(&self, scene: &mut Scene, at: Point, brush: &Brush) {
        paint(&self.layout, self.lines, scene, at, brush);
    }
}

fn rects(layout: &Layout<Ink>, lines: usize, range: Range<usize>) -> Vec<Rect> {
    let at = |index| Cursor::from_byte_index(layout, index, Affinity::Downstream);
    let mut rects = Vec::new();
    Selection::new(at(range.start), at(range.end)).geometry_with(layout, |r, line| {
        if line < lines && r.x1 > r.x0 {
            rects.push(Rect::new(r.x0 as f32, r.y0 as f32, r.x1 as f32, r.y1 as f32));
        }
    });
    rects
}

pub(crate) fn places(layout: &Layout<Ink>, lines: usize, parts: &[TextPart]) -> Vec<Vec<Rect>> {
    let items = || layout.lines().take(lines).flat_map(|line| line.items().collect::<Vec<_>>());
    let place = |(i, part): (usize, &TextPart)| match part {
        TextPart::Over(range, _) => rects(layout, lines, range.clone()),
        TextPart::Inside(..) => items()
            .filter_map(|item| match item {
                PositionedLayoutItem::InlineBox(b) if b.id == i as u64 => {
                    Some(Rect::from_origin_size(Point::new(b.x, b.y), Size::new(b.width, b.height)))
                }
                _ => None,
            })
            .collect(),
    };
    parts.iter().enumerate().map(place).collect()
}

pub(crate) fn paint(
    layout: &Layout<Ink>,
    lines: usize,
    scene: &mut Scene,
    at: Point,
    brush: &Brush,
) {
    scene.save();
    scene.translate(at.x, at.y);
    for line in layout.lines().take(lines) {
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(glyphs) = item
                && let Some(background) = glyphs.style().brush.background
            {
                let (x, lines) = (glyphs.offset(), line.metrics());
                let (top, bottom) = (lines.block_min_coord, lines.block_max_coord);
                let rect = Rect::new(x, top, x + glyphs.advance(), bottom);
                scene.fill_rect(rect, &Brush::Solid(background));
            }
        }
    }
    for line in layout.lines().take(lines) {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(glyphs) = item else { continue };
            let run = glyphs.run();
            let own = glyphs.style().brush.color.map(Brush::Solid);
            let brush = own.as_ref().unwrap_or(brush);
            let synthesis = run.synthesis();
            let glyph_run = GlyphRun {
                font: run.font(),
                size: run.font_size(),
                coords: bytemuck::cast_slice(run.normalized_coords()),
                embolden: synthesis.embolden(),
                skew: synthesis.skew().map_or(0.0, |degrees| degrees.to_radians().tan()),
            };
            scene.glyphs(&glyph_run, glyphs.positioned_glyphs().map(|g| (g.id, g.x, g.y)), brush);

            let metrics = run.font_metrics();
            let (x0, x1) = (glyphs.offset(), glyphs.offset() + glyphs.advance());
            let mut rule = |offset: f32, size: f32| {
                let top = glyphs.baseline() - offset;
                scene.fill_rect(Rect::new(x0, top, x1, top + size.max(1.0)), brush);
            };
            if glyphs.style().underline.is_some() {
                rule(metrics.underline_offset, metrics.underline_size);
            }
            if glyphs.style().strikethrough.is_some() {
                rule(metrics.strikethrough_offset, metrics.strikethrough_size);
            }
        }
    }
    scene.restore();
}

pub struct Fonts {
    pub(crate) library: Library,
    scratch: LayoutContext<Ink>,
}

impl Fonts {
    pub(crate) fn new() -> Self {
        Self { library: Library::new(), scratch: LayoutContext::new() }
    }

    pub fn prepare() {
        fonts::prepare();
    }

    pub fn find_with(find: FindFont) {
        fonts::find_with(find);
    }

    pub fn split_with(find: FindWords) {
        words::split_with(find);
    }

    pub fn register(&mut self, data: impl Into<Cow<'static, [u8]>>) -> Vec<String> {
        self.library.register(data.into())
    }

    pub fn covers(&mut self, text: &str) -> bool {
        self.library.covers(text)
    }

    fn shape(&mut self, spec: &TextSpec, text: &str) -> Layout<Ink> {
        let emoji = fonts::emoji(text);
        self.library.complete(spec, text, &emoji);
        let context = &mut self.library.context;
        let mut builder = self.scratch.ranged_builder(context, text, 1.0, false);
        push_style(&spec.style, |property| builder.push_default(property));
        builder.set_base_direction(direction(text, spec.rtl));
        builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
        if !spec.wrap {
            builder.push_default(StyleProperty::TextWrapMode(TextWrapMode::NoWrap));
        }
        let place = |at: usize| text.floor_char_boundary(at);
        let within = |range: &Range<usize>| place(range.start)..place(range.end);
        for (range, ink) in inks(&spec.spans, text.len()) {
            let range = within(&range);
            if !range.is_empty() {
                builder.push(StyleProperty::Brush(ink), range);
            }
        }
        for (range, span) in spec.spans.iter() {
            let range = within(range);
            if range.is_empty() {
                continue;
            }
            if let Some(weight) = span.weight {
                builder.push(StyleProperty::FontWeight(FontWeight::new(weight)), range.clone());
            }
            if let Some(size) = span.size {
                builder.push(StyleProperty::FontSize(size), range.clone());
            }
            if span.italic {
                builder.push(StyleProperty::FontStyle(FontStyle::Italic), range.clone());
            }
            if span.underline {
                builder.push(StyleProperty::Underline(true), range.clone());
            }
            if span.strikethrough {
                builder.push(StyleProperty::Strikethrough(true), range.clone());
            }
            if let Some(name) = &span.family {
                builder.push(StyleProperty::FontFamily(family(name)), range.clone());
            }
        }
        for range in words::line_starts(text) {
            builder.push(StyleProperty::LineBreak(LineBreak::Anywhere), range);
        }
        for range in emoji {
            let families = [GenericFamily::Emoji, GenericFamily::SansSerif];
            let families = families.map(FontFamilyName::Generic).to_vec();
            builder.push(StyleProperty::FontFamily(FontFamily::List(families.into())), range);
        }
        for (i, part) in spec.parts.iter().enumerate() {
            if let TextPart::Inside(index, Size { width, height }) = *part
                && text.get(index..).is_some_and(|rest| rest.starts_with(OBJECT))
            {
                let vertical_align = VerticalAlign::length(spec.style.size * MIDDLE - height / 2.0);
                let (id, baseline) = (i as u64, None);
                builder.push_inline_box(InlineBox {
                    id,
                    index,
                    width,
                    height,
                    baseline,
                    vertical_align,
                });
            }
        }
        builder.build(text)
    }

    pub(crate) fn layout_editor(
        &mut self,
        spec: &TextSpec,
        single_line: bool,
        width: f32,
    ) -> Layout<Ink> {
        let mut layout = self.shape(spec, &spec.text);
        let line = if single_line { layout.calculate_content_widths().max.ceil() } else { 0.0 };
        let width = width.max(line);
        layout.set_alignment(alignment(spec.align), AlignmentOptions::default());
        layout.break_all_lines(width.is_finite().then_some(width));
        layout
    }

    pub fn content_widths(&mut self, spec: &TextSpec) -> (f32, f32) {
        if let Some(sizes) = spec.auto_size {
            return self.content_widths(&with_size(spec, sizes.max));
        }
        let widths = self.shape(spec, &spec.text).calculate_content_widths();
        (widths.min, widths.max)
    }

    pub(crate) fn fit(
        &mut self,
        spec: &TextSpec,
        min_width: f32,
        max_width: f32,
        max_height: f32,
    ) -> TextLayout {
        let Some(sizes) = spec.auto_size else { return self.layout(spec, min_width, max_width) };
        let size = sizes.find(|size| {
            let spec = with_size(spec, size);
            let mut layout = self.shape(&spec, &spec.text);
            break_lines(&mut layout, &spec, min_width, max_width);
            layout.len() <= spec.max_lines
                && layout.width() <= max_width + 0.01
                && layout.height() <= max_height + 0.01
        });
        self.layout(&with_size(spec, size), min_width, max_width)
    }

    pub fn layout(&mut self, spec: &TextSpec, min_width: f32, max_width: f32) -> TextLayout {
        let mut layout = self.shape(spec, &spec.text);
        break_lines(&mut layout, spec, min_width, max_width);
        let overflows = |layout: &Layout<Ink>| {
            layout.len() > spec.max_lines || layout.width() > max_width + 0.01
        };
        let width = outer_width(&layout, min_width, max_width);
        let (mut end, mut is_cut_off) = (spec.text.len(), overflows(&layout));
        if spec.overflow == Overflow::Ellipsis && is_cut_off {
            (layout, end) = self.ellipsize(spec, layout, width, max_width, overflows);
        }

        let lines = layout.len().min(spec.max_lines);
        let mut height = match lines.checked_sub(1).and_then(|i| layout.get(i)) {
            Some(line) => line.metrics().block_max_coord,
            None => 0.0,
        };
        if spec.min_lines > lines {
            let line_height = spec.style.line_height.unwrap_or(spec.style.size * 1.2);
            height += line_height * (spec.min_lines - lines) as f32;
        }
        is_cut_off |= layout.width() > width + 0.01;
        let (id, size, text) = (TextLayout::next_id(), Size::new(width, height), spec.text.clone());
        TextLayout { id, layout, size, lines, text, end, is_cut_off }
    }

    fn ellipsize(
        &mut self,
        spec: &TextSpec,
        full: Layout<Ink>,
        min_width: f32,
        max_width: f32,
        overflows: impl Fn(&Layout<Ink>) -> bool,
    ) -> (Layout<Ink>, usize) {
        let shown = full.len().min(spec.max_lines);
        let last = full.get(shown.saturating_sub(1));
        let goes_on = last.is_some_and(|line| wraps(line.break_reason()));
        let limit = full.get(shown).filter(|_| goes_on).or(last);
        let limit = limit.map_or(0, |line| line.text_range().end);
        let cuts: Vec<usize> =
            spec.text[..limit].char_indices().map(|(i, _)| i).chain([limit]).collect();
        let mut try_cut = |cut: usize| {
            let left = spec.text[..cut].trim_end();
            let mut layout = self.shape(spec, &format!("{left}…"));
            break_lines(&mut layout, spec, min_width, max_width);
            (layout, left.len())
        };
        let (mut low, mut high) = (0, cuts.len() - 1);
        let mut best = try_cut(cuts[low]);
        while low < high {
            let mid = (low + high).div_ceil(2);
            let cut = try_cut(cuts[mid]);
            if overflows(&cut.0) {
                high = mid - 1;
            } else {
                (low, best) = (mid, cut);
            }
        }
        best
    }
}

fn with_size(spec: &TextSpec, size: f32) -> TextSpec {
    TextSpec { style: spec.style.clone().resized(size), auto_size: None, ..spec.clone() }
}

fn wraps(reason: BreakReason) -> bool {
    matches!(reason, BreakReason::Regular | BreakReason::Emergency)
}

fn outer_width(layout: &Layout<Ink>, min_width: f32, max_width: f32) -> f32 {
    if layout.lines().any(|line| wraps(line.break_reason())) {
        return max_width;
    }
    layout.width().max(min_width).min(max_width)
}

fn break_lines(layout: &mut Layout<Ink>, spec: &TextSpec, min_width: f32, max_width: f32) {
    let alignment = alignment(spec.align);
    let options = AlignmentOptions { align_when_overflowing: true, ..Default::default() };
    layout.set_alignment(alignment, options);
    layout.break_all_lines(max_width.is_finite().then_some(max_width));
    let width = outer_width(layout, min_width, max_width);
    let flush_left = spec.align == TextAlign::Start && !layout.is_rtl();
    if !flush_left && width != max_width {
        layout.set_alignment(alignment, options);
        layout.break_all_lines(Some(width + 0.01));
    }
}

fn alignment(align: TextAlign) -> Alignment {
    match align {
        TextAlign::Start => Alignment::Start,
        TextAlign::Center => Alignment::Center,
        TextAlign::End => Alignment::End,
        TextAlign::Justify => Alignment::Justify,
    }
}

fn direction(text: &str, rtl: bool) -> BaseDirection {
    let mut letters = text.chars().filter(|c| c.is_alphabetic()).peekable();
    let is_foreign = letters.peek().is_some() && !(rtl && letters.any(is_rtl));
    match (is_foreign, rtl) {
        (true, _) => BaseDirection::Auto,
        (false, true) => BaseDirection::Rtl,
        (false, false) => BaseDirection::Ltr,
    }
}

fn is_rtl(letter: char) -> bool {
    matches!(letter,
        '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}'
        | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}

pub(crate) fn push_style(style: &TextStyle, mut push: impl FnMut(StyleProperty<'static, Ink>)) {
    push(StyleProperty::FontFamily(family(&style.family)));
    push(StyleProperty::FontSize(style.size));
    push(StyleProperty::FontWeight(FontWeight::new(style.weight)));
    push(StyleProperty::FontWidth(FontWidth::from_percentage(style.width)));
    push(StyleProperty::LetterSpacing(style.tracking));
    if style.italic {
        push(StyleProperty::FontStyle(FontStyle::Italic));
    }
    if style.underline {
        push(StyleProperty::Underline(true));
    }
    if style.strikethrough {
        push(StyleProperty::Strikethrough(true));
    }
    if let Some(height) = style.line_height {
        push(StyleProperty::LineHeight(LineHeight::Absolute(height)));
    }
}

fn family(family: &Family) -> FontFamily<'static> {
    let generic = |g| FontFamily::Single(FontFamilyName::Generic(g));
    match family {
        Family::Default => generic(GenericFamily::SansSerif),
        Family::Serif => generic(GenericFamily::Serif),
        Family::Monospace => generic(GenericFamily::Monospace),
        Family::Named(name) => FontFamily::List(
            vec![
                FontFamilyName::Named(name.to_string().into()),
                FontFamilyName::Generic(GenericFamily::SansSerif),
            ]
            .into(),
        ),
    }
}
