use std::ops::{Range, RangeInclusive};
use std::rc::Rc;

use material3_tokens::TypeKey;
use material3_ui::{
    AutoSize, Color, Modifier, Overflow, Rect, Semantics, Size, SpanStyle, TextAlign, TextInput,
    TextLayout, TextPart, TextSpec, TextStyle, Ui, Val,
};

use crate::text_parts::{Inline, Link, Mixed, Part, link, link_style};
use crate::theme::Material;

pub(crate) const SELECTION_OPACITY: f32 = 0.4;
const SIZE_STEP: f32 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub enum Style {
    Role(TypeKey),
    Custom(TextStyle),
}

impl From<TypeKey> for Style {
    fn from(role: TypeKey) -> Self {
        Self::Role(role)
    }
}

impl From<TextStyle> for Style {
    fn from(style: TextStyle) -> Self {
        Self::Custom(style)
    }
}

#[derive(Clone)]
#[must_use = "call `show` to add the text"]
pub struct Text {
    pub(crate) text: Rc<str>,
    modifier: Modifier,
    style: Option<Style>,
    color: Option<Val<Color>>,
    size: Option<f32>,
    weight: Option<f32>,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    align: TextAlign,
    overflow: Overflow,
    min_lines: usize,
    max_lines: usize,
    wrap: bool,
    spans: Vec<(Range<usize>, SpanStyle)>,
    links: Vec<Link>,
    inlines: Vec<Inline>,
    auto_size: Option<AutoSize>,
    selectable: bool,
    on_layout: Option<Rc<dyn Fn(&TextLayout)>>,
}

impl<T: Into<Rc<str>>> From<T> for Text {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

impl Text {
    pub fn new(text: impl Into<Rc<str>>) -> Self {
        Self {
            text: text.into(),
            modifier: Modifier::new(),
            style: None,
            color: None,
            size: None,
            weight: None,
            italic: false,
            underline: false,
            strikethrough: false,
            align: TextAlign::Start,
            overflow: Overflow::Clip,
            min_lines: 1,
            max_lines: usize::MAX,
            wrap: true,
            spans: Vec::new(),
            links: Vec::new(),
            inlines: Vec::new(),
            auto_size: None,
            selectable: false,
            on_layout: None,
        }
    }

    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    pub fn style(mut self, style: impl Into<Style>) -> Self {
        self.style = Some(style.into());
        self
    }

    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    #[doc(alias = "TextAutoSize")]
    pub fn auto_size(mut self, sizes: RangeInclusive<f32>) -> Self {
        let (min, max) = sizes.into_inner();
        self.auto_size = Some(AutoSize { min, max, step: SIZE_STEP });
        self
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn max_lines(mut self, lines: usize) -> Self {
        self.max_lines = lines;
        self.overflow = Overflow::Ellipsis;
        self
    }

    pub fn min_lines(mut self, lines: usize) -> Self {
        self.min_lines = lines;
        self
    }

    pub fn overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }

    pub fn no_wrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    #[doc(alias = "AnnotatedString")]
    pub fn span(mut self, part: impl Part, style: SpanStyle) -> Self {
        self.spans.extend(part.within(&self.text).map(|range| (range, style)));
        self
    }

    #[doc(alias = "LinkAnnotation")]
    #[doc(alias = "withLink")]
    pub fn link(mut self, part: impl Part, on_click: impl Fn() + 'static) -> Self {
        let link = |range| Link { range, style: None, on_click: Rc::new(on_click) };
        self.links.extend(part.within(&self.text).map(link));
        self
    }

    #[doc(alias = "TextLinkStyles")]
    pub fn styled_link(
        mut self,
        part: impl Part,
        style: SpanStyle,
        on_click: impl Fn() + 'static,
    ) -> Self {
        let link = |range| Link { range, style: Some(style), on_click: Rc::new(on_click) };
        self.links.extend(part.within(&self.text).map(link));
        self
    }

    #[doc(alias = "InlineTextContent")]
    pub fn inline(
        mut self,
        part: impl Part,
        width: f32,
        height: f32,
        content: impl Fn(&mut Ui<'_>) + 'static,
    ) -> Self {
        let (size, content) = (Size::new(width, height), Rc::new(content));
        let inline = |range| Inline { range, size, content };
        self.inlines.extend(part.within(&self.text).map(inline));
        self
    }

    #[doc(alias = "onTextLayout")]
    pub fn on_layout(mut self, f: impl Fn(&TextLayout) + 'static) -> Self {
        self.on_layout = Some(Rc::new(f));
        self
    }

    #[doc(alias = "SelectionContainer")]
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let mut style = match self.style {
            Some(Style::Role(role)) => ui.theme().style(role),
            Some(Style::Custom(style)) => style,
            None => ui.text_style(),
        };
        if let Some(size) = self.size {
            style = style.resized(size);
        }
        if let Some(weight) = self.weight {
            style = style.with_weight(weight);
        }
        style.italic |= self.italic;
        style.underline |= self.underline;
        style.strikethrough |= self.strikethrough;
        let spec = TextSpec {
            align: self.align,
            overflow: self.overflow,
            min_lines: self.min_lines,
            max_lines: self.max_lines,
            wrap: self.wrap,
            auto_size: self.auto_size,
            ..TextSpec::new(self.text.clone(), style)
        };
        let color = self.color.unwrap_or_else(|| ui.content_color());
        let mut modifier = self.modifier;
        if let Some(on_layout) = self.on_layout {
            modifier = modifier.on_text_layout(move |layout| on_layout(layout));
        }
        if self.links.is_empty() && self.inlines.is_empty() && !self.selectable {
            let spec = TextSpec { spans: self.spans.into(), ..spec };
            return ui.text_node(modifier, spec, color);
        }

        let Self { text, mut spans, links, mut inlines, .. } = self;
        ui.component(|ui| {
            let mixed = Mixed::new(&text, &mut inlines);
            let theme = ui.theme();
            let look = |link: &Link| link.style.clone().unwrap_or_else(|| link_style(&theme));
            spans.splice(0..0, links.iter().map(|link| (link.range.clone(), look(link))));
            let spans = spans.iter().map(|(range, span)| (mixed.range(range), span.clone()));

            let mut parts = mixed.parts(&inlines);
            let lines: Vec<_> = (0..links.len())
                .map(|i| ui.key(i, |ui| ui.remember(|| Rc::<[Rect]>::from([]))))
                .collect();
            let over = |(link, lines): (&Link, _)| TextPart::Over(mixed.range(&link.range), lines);
            parts.extend(links.iter().zip(lines.iter().copied()).map(over));
            let spec = TextSpec { spans: spans.collect(), parts: parts.into(), ..spec };

            if !inlines.is_empty() {
                modifier = modifier.semantics(Semantics::default().label(text.clone()));
            }
            let content = |ui: &mut Ui<'_>| {
                for (i, inline) in inlines.into_iter().enumerate() {
                    ui.key(i, |ui| ui.stack(Modifier::new(), |ui| (inline.content)(ui)));
                }
                for (i, (own, lines)) in links.into_iter().zip(lines).enumerate() {
                    let words = text.get(own.range.clone()).unwrap_or_default();
                    ui.key(i, |ui| link(ui, words, own, lines));
                }
            };
            if !self.selectable {
                let spec = TextSpec { text: mixed.text.into(), ..spec };
                return ui.text_with(modifier, spec, color, content);
            }

            let (state, interaction) = (ui.text_state(&*mixed.text), ui.interaction());
            ui.effect(mixed.text.clone(), move || {
                if state.with(|old| old != mixed.text) {
                    state.set_text(mixed.text);
                }
            });
            let mut input = TextInput::label(state, interaction);
            (input.style, input.align, input.color) = (spec.style, spec.align, color);
            (input.spans, input.parts) = (spec.spans, spec.parts);
            (input.min_lines, input.max_lines) = (spec.min_lines, spec.max_lines);
            input.single_line = !spec.wrap;
            input.selection_color = theme.colors.primary.with_alpha(SELECTION_OPACITY).into();
            input.handle_color = Some(theme.colors.primary.into());
            ui.text_input_with(modifier, input, content);
        });
    }
}
