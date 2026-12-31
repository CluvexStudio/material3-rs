use std::rc::Rc;

use material3_icons::{VISIBILITY, VISIBILITY_OFF};
use material3_tokens::{ColorKey, ShapeKey, filled_text_field, motion, outlined_text_field};
use material3_ui::{
    Align, Anim, Axis, Brush, Canvas, Click, Color, Constraints, Cross, Easing, Edit, EnterKey,
    Insets, Interaction, Intrinsic, Keyboard, Measure, MeasureCx, Modifier, Motion, Overflow,
    Point, Rect, Role, Semantics, Shape, ShownText, Size, Stack, State, TextAlign, TextInput,
    TextLayout, TextSpec, TextState, Ui, Val, untracked,
};

use crate::Label;
use crate::color::ColorScheme;
use crate::icon::ToIcon;
use crate::icon_button::{IconButton, IconButtonStyle};
use crate::setters::{Slot, setters, slots};
use crate::text::{SELECTION_OPACITY, Style};
use crate::theme::Material;

const MIN_WIDTH: f32 = 280.0;
const MIN_HEIGHT: f32 = 56.0;
const PADDING: Insets = Insets::all(16.0);
const PADDING_AROUND_LABEL: Insets = Insets::symmetric(16.0, 8.0);
const PADDING_ABOVE: Insets = Insets::new(4.0, 0.0, 4.0, 4.0);
const SUPPORTING_PADDING: Insets = Insets::new(16.0, 4.0, 16.0, 0.0);
const ICON_SPACE: f32 = 48.0;
const ICON_MARGIN: f32 = (ICON_SPACE - filled_text_field::LEADING_ICON_SIZE) / 2.0;
const AFFIX_GAP: f32 = 2.0;
const CUTOUT_GAP: f32 = 4.0;
const LINE: f32 = 24.0;
const SMALL_LINE: f32 = 16.0;
const FOCUSED_THICKNESS: f32 = filled_text_field::FOCUS_ACTIVE_INDICATOR_HEIGHT;
const THICKNESS: f32 = filled_text_field::ACTIVE_INDICATOR_HEIGHT;
const BULLET: char = '•';
const ACCELERATE: Easing = Easing::Cubic(motion::EASING_EMPHASIZED_ACCELERATE_CUBIC_BEZIER);

const CONTAINER: u32 = 0;
const LABEL: u32 = 1;
const LEADING: u32 = 2;
const PREFIX: u32 = 3;
const PLACEHOLDER: u32 = 4;
const TEXT: u32 = 5;
const SUFFIX: u32 = 6;
const TRAILING: u32 = 7;
const SUPPORTING: u32 = 8;

/// The place of the label of a [`TextField`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(alias = "TextFieldLabelPosition")]
pub enum LabelPosition {
    /// Inside the container. The label moves to the top edge while the field has focus or text.
    Inside,
    /// In a gap of the outline. The label rests in the middle until the field has focus or text.
    Cutout,
    /// Always above the container.
    Above,
}

/// A color of a [`TextField`] with one value for every state.
///
/// A single [`Color`] converts into a `FieldColor` that is the same in all states. If several
/// states apply, `disabled` comes first, then `error`, then `focused`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldColor {
    /// The color without focus.
    pub rest: Color,
    /// The color while the field has focus.
    pub focused: Color,
    /// The color of a field with [`TextField::error`].
    pub error: Color,
    /// The color if the field is disabled.
    pub disabled: Color,
}

impl From<Color> for FieldColor {
    fn from(color: Color) -> Self {
        Self { rest: color, focused: color, error: color, disabled: color }
    }
}

impl FieldColor {
    fn pick(
        &self,
        enabled: bool,
        error: bool,
        is_focused: impl Fn() -> bool + 'static,
    ) -> Val<Color> {
        let Self { rest, focused, .. } = *self;
        if !enabled {
            self.disabled.into()
        } else if error {
            self.error.into()
        } else if rest == focused {
            rest.into()
        } else {
            Val::new(move || if is_focused() { focused } else { rest })
        }
    }
}

/// The colors of a [`TextField`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFieldColors {
    /// The color of the container.
    pub container: FieldColor,
    /// The color of the line at the bottom of a filled field or of the outline of an outlined one.
    pub line: FieldColor,
    /// The color of the entered text.
    pub text: FieldColor,
    /// The color of the label.
    pub label: FieldColor,
    /// The color of the placeholder.
    pub placeholder: FieldColor,
    /// The color of the content in front of the text.
    pub leading: FieldColor,
    /// The color of the content behind the text.
    pub trailing: FieldColor,
    /// The color of the prefix.
    pub prefix: FieldColor,
    /// The color of the suffix.
    pub suffix: FieldColor,
    /// The color of the supporting text.
    pub supporting: FieldColor,
    /// The color of the caret.
    pub caret: Color,
    /// The color of the caret of a field with [`TextField::error`].
    pub error_caret: Color,
    /// The color behind selected text.
    pub selection: Color,
    /// The color of the handles at the ends of the selection on touch screens.
    pub handle: Color,
}

macro_rules! field_colors {
    ($c:ident, $t:ident, $container:expr, $line:expr) => {{
        let faded = |key, opacity| $c.get(key).with_alpha(opacity);
        let hint = |key, disabled| FieldColor {
            disabled: faded(disabled, $t::DISABLED_INPUT_OPACITY),
            ..$c.get(key).into()
        };
        TextFieldColors {
            container: $container,
            line: $line,
            text: FieldColor {
                rest: $c.get($t::INPUT_COLOR),
                focused: $c.get($t::FOCUS_INPUT_COLOR),
                error: $c.get($t::ERROR_INPUT_COLOR),
                disabled: faded($t::DISABLED_INPUT_COLOR, $t::DISABLED_INPUT_OPACITY),
            },
            label: FieldColor {
                rest: $c.get($t::LABEL_COLOR),
                focused: $c.get($t::FOCUS_LABEL_COLOR),
                error: $c.get($t::ERROR_LABEL_COLOR),
                disabled: faded($t::DISABLED_LABEL_COLOR, $t::DISABLED_LABEL_OPACITY),
            },
            leading: FieldColor {
                rest: $c.get($t::LEADING_ICON_COLOR),
                focused: $c.get($t::FOCUS_LEADING_ICON_COLOR),
                error: $c.get($t::ERROR_LEADING_ICON_COLOR),
                disabled: faded($t::DISABLED_LEADING_ICON_COLOR, $t::DISABLED_LEADING_ICON_OPACITY),
            },
            trailing: FieldColor {
                rest: $c.get($t::TRAILING_ICON_COLOR),
                focused: $c.get($t::FOCUS_TRAILING_ICON_COLOR),
                error: $c.get($t::ERROR_TRAILING_ICON_COLOR),
                disabled: faded(
                    $t::DISABLED_TRAILING_ICON_COLOR,
                    $t::DISABLED_TRAILING_ICON_OPACITY,
                ),
            },
            supporting: FieldColor {
                rest: $c.get($t::SUPPORTING_COLOR),
                focused: $c.get($t::FOCUS_SUPPORTING_COLOR),
                error: $c.get($t::ERROR_SUPPORTING_COLOR),
                disabled: faded($t::DISABLED_SUPPORTING_COLOR, $t::DISABLED_SUPPORTING_OPACITY),
            },
            placeholder: hint($t::INPUT_PLACEHOLDER_COLOR, $t::DISABLED_INPUT_COLOR),
            prefix: hint($t::INPUT_PREFIX_COLOR, $t::INPUT_PREFIX_COLOR),
            suffix: hint($t::INPUT_SUFFIX_COLOR, $t::INPUT_SUFFIX_COLOR),
            caret: $c.get($t::CARET_COLOR),
            error_caret: $c.get($t::ERROR_FOCUS_CARET_COLOR),
            selection: $c.primary.with_alpha(SELECTION_OPACITY),
            handle: $c.primary,
        }
    }};
}

impl TextFieldColors {
    /// Returns the colors of [`TextField::filled`] in the color scheme `c`.
    pub fn filled(c: &ColorScheme) -> Self {
        use filled_text_field as t;
        let line = FieldColor {
            rest: c.get(t::ACTIVE_INDICATOR_COLOR),
            focused: c.get(t::FOCUS_ACTIVE_INDICATOR_COLOR),
            error: c.get(t::ERROR_ACTIVE_INDICATOR_COLOR),
            disabled: c
                .get(t::DISABLED_ACTIVE_INDICATOR_COLOR)
                .with_alpha(t::DISABLED_ACTIVE_INDICATOR_OPACITY),
        };
        field_colors!(c, t, c.get(t::CONTAINER_COLOR).into(), line)
    }

    /// Returns the colors of [`TextField::outlined`] in the color scheme `c`.
    pub fn outlined(c: &ColorScheme) -> Self {
        use outlined_text_field as t;
        let line = FieldColor {
            rest: c.get(t::OUTLINE_COLOR),
            focused: c.get(t::FOCUS_OUTLINE_COLOR),
            error: c.get(t::ERROR_OUTLINE_COLOR),
            disabled: c.get(t::DISABLED_OUTLINE_COLOR).with_alpha(t::DISABLED_OUTLINE_OPACITY),
        };
        field_colors!(c, t, Color::TRANSPARENT.into(), line)
    }

    /// Returns the colors of a filled field with [`TextField::tonal`] in the color scheme `c`.
    pub fn filled_tonal(c: &ColorScheme) -> Self {
        let container = FieldColor {
            error: c.error_container,
            disabled: c.surface_container.with_alpha(filled_text_field::DISABLED_INPUT_OPACITY),
            ..c.surface_container.into()
        };
        Self::tonal(c, container, Color::TRANSPARENT.into())
    }

    /// Returns the colors of an outlined field with [`TextField::tonal`] in the color scheme `c`.
    pub fn outlined_tonal(c: &ColorScheme) -> Self {
        let line = FieldColor { error: c.error, ..c.outline_variant.into() };
        Self::tonal(c, Color::TRANSPARENT.into(), line)
    }

    fn tonal(c: &ColorScheme, container: FieldColor, line: FieldColor) -> Self {
        use filled_text_field as t;
        let color = |key: ColorKey, opacity| FieldColor {
            disabled: c.get(key).with_alpha(opacity),
            ..c.get(key).into()
        };
        let quiet = |opacity| color(ColorKey::OnSurfaceVariant, opacity);
        let affix = FieldColor { focused: c.on_background, ..quiet(t::DISABLED_INPUT_OPACITY) };
        Self {
            container,
            line,
            text: FieldColor {
                focused: c.on_background,
                error: c.on_background,
                ..color(ColorKey::OnSurface, t::DISABLED_INPUT_OPACITY)
            },
            label: FieldColor { error: c.error, ..quiet(t::DISABLED_LABEL_OPACITY) },
            placeholder: quiet(t::DISABLED_INPUT_OPACITY),
            leading: quiet(t::DISABLED_LEADING_ICON_OPACITY),
            trailing: FieldColor { error: c.error, ..quiet(t::DISABLED_TRAILING_ICON_OPACITY) },
            prefix: affix,
            suffix: affix,
            supporting: FieldColor {
                error: c.error,
                ..color(ColorKey::OnBackground, t::DISABLED_SUPPORTING_OPACITY)
            },
            caret: c.primary,
            error_caret: c.error,
            selection: c.primary.with_alpha(SELECTION_OPACITY),
            handle: c.primary,
        }
    }
}

#[derive(Clone)]
enum Content {
    Input(TextState),
    Choice(Rc<str>),
}

impl Content {
    fn is_empty(&self) -> bool {
        match self {
            Self::Input(state) => state.is_empty(),
            Self::Choice(text) => text.is_empty(),
        }
    }
}

pub(crate) struct Opener<'a> {
    pub open: State<bool>,
    pub toggle: Rc<dyn Fn()>,
    pub menu: Box<dyn FnOnce(&mut Ui<'_>, f32) + 'a>,
}

/// A field in which text can be entered and edited.
///
/// The text is in a [`TextState`], which the application reads and changes. The field is at least
/// 280 dp wide and 56 dp high.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let mail = ui.text_state("");
/// let is_wrong = mail.with(|text| !text.is_empty() && !text.contains('@'));
/// TextField::filled(mail)
///     .label("Email")
///     .leading_icon(icons::MAIL)
///     .keyboard(Keyboard::Email)
///     .error(is_wrong)
///     .supporting(if is_wrong { "The address has no @" } else { "" })
///     .single_line()
///     .show(ui);
/// # }
/// ```
///
/// A field for a password:
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let password = ui.text_state("");
/// TextField::outlined(password).label("Password").secure().show(ui);
/// # }
/// ```
#[doc(alias = "OutlinedTextField")]
#[doc(alias = "SecureTextField")]
#[must_use = "call `show` to add the text field"]
#[doc(alias = "OutlinedSecureTextField")]
pub struct TextField<'a> {
    content: Content,
    pub(crate) opener: Option<Opener<'a>>,
    pub(crate) outlined: bool,
    tonal: bool,
    label: Option<Rc<str>>,
    label_position: Option<LabelPosition>,
    minimized_label: bool,
    label_align: [Cross; 2],
    placeholder: Option<Rc<str>>,
    leading: Option<Slot<'a>>,
    pub(crate) trailing: Option<Slot<'a>>,
    prefix: Option<Rc<str>>,
    suffix: Option<Rc<str>>,
    supporting: Option<Slot<'a>>,
    error: bool,
    pub(crate) enabled: bool,
    read_only: bool,
    single_line: bool,
    min_lines: usize,
    max_lines: usize,
    secure: bool,
    mask: Option<char>,
    reveal_label: Rc<str>,
    keyboard: Keyboard,
    enter_key: EnterKey,
    pattern: Option<Rc<str>>,
    display: Option<Rc<dyn Fn(&mut ShownText)>>,
    pub(crate) revise: Option<Rc<dyn Fn(&mut Edit)>>,
    accept: Option<Rc<dyn Fn(&str) -> bool>>,
    on_submit: Option<Rc<dyn Fn()>>,
    on_layout: Option<Rc<dyn Fn(&TextLayout)>>,
    style: Option<Style>,
    align: TextAlign,
    colors: Option<TextFieldColors>,
    shape: Option<Shape>,
    padding: Option<Insets>,
    pub(crate) interaction: Option<Interaction>,
    modifier: Modifier,
}

impl<'a> TextField<'a> {
    fn new(content: Content, outlined: bool) -> Self {
        Self {
            content,
            opener: None,
            outlined,
            tonal: false,
            label: None,
            label_position: None,
            minimized_label: false,
            label_align: [Cross::START; 2],
            placeholder: None,
            leading: None,
            trailing: None,
            prefix: None,
            suffix: None,
            supporting: None,
            error: false,
            enabled: true,
            read_only: false,
            single_line: false,
            min_lines: 1,
            max_lines: usize::MAX,
            secure: false,
            mask: None,
            reveal_label: "Show password".into(),
            keyboard: Keyboard::Text,
            enter_key: EnterKey::Done,
            pattern: None,
            display: None,
            revise: None,
            accept: None,
            on_submit: None,
            on_layout: None,
            style: None,
            align: TextAlign::Start,
            colors: None,
            shape: None,
            padding: None,
            interaction: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a text field with a filled container and a line at the bottom.
    pub fn filled(state: TextState) -> Self {
        Self::new(Content::Input(state), false)
    }

    /// Creates a text field with an outline.
    pub fn outlined(state: TextState) -> Self {
        Self::new(Content::Input(state), true)
    }

    pub(crate) fn choice(text: Rc<str>) -> Self {
        Self::new(Content::Choice(text), false).single_line()
    }

    pub(crate) fn name(&self) -> Option<Rc<str>> {
        self.label.clone().or_else(|| self.placeholder.clone())
    }

    setters!(modifier enabled interaction);

    slots! {
        /// Sets the content in front of the text.
        leading
        /// Sets the content behind the text.
        trailing
    }

    /// Sets the label, which is also the name for screen readers.
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the place of the label.
    ///
    /// The default is [`LabelPosition::Inside`] for filled and [`LabelPosition::Cutout`] for
    /// outlined fields.
    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = Some(position);
        self
    }

    /// Keeps the label small at the top edge, also if the field is empty and has no focus.
    pub fn minimized_label(mut self) -> Self {
        self.minimized_label = true;
        self
    }

    /// Sets the horizontal place of the small label. The default is [`Cross::START`].
    #[doc(alias = "minimizedAlignment")]
    pub fn label_align(mut self, align: Cross) -> Self {
        self.label_align[0] = align;
        self
    }

    /// Sets the horizontal place of the label in an empty field without focus. The default is
    /// [`Cross::START`].
    pub fn expanded_label_align(mut self, align: Cross) -> Self {
        self.label_align[1] = align;
        self
    }

    /// Sets the text that an empty field shows.
    ///
    /// If there is a label inside the field or in its outline, the placeholder appears only with
    /// focus.
    pub fn placeholder(mut self, placeholder: impl Into<Rc<str>>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the icon in front of the text. It replaces [`leading`](Self::leading).
    pub fn leading_icon(self, icon: impl ToIcon) -> Self {
        let icon = icon.to_icon();
        self.leading(move |ui| ui.icon(icon))
    }

    /// Sets the icon behind the text. It replaces [`trailing`](Self::trailing).
    pub fn trailing_icon(self, icon: impl ToIcon) -> Self {
        let icon = icon.to_icon();
        self.trailing(move |ui| ui.icon(icon))
    }

    /// Sets a fixed text in front of the entered text, for example a currency.
    ///
    /// It is hidden while the label rests in the place of the text.
    pub fn prefix(mut self, prefix: impl Into<Rc<str>>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Sets a fixed text behind the entered text, for example a unit.
    ///
    /// It is hidden while the label rests in the place of the text.
    pub fn suffix(mut self, suffix: impl Into<Rc<str>>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Sets the text below the container, for example a hint or an error message.
    pub fn supporting(self, text: impl Into<Rc<str>>) -> Self {
        let text = text.into();
        self.supporting_with(move |ui| ui.text(text))
    }

    /// Sets your own content below the container. It replaces [`supporting`](Self::supporting).
    pub fn supporting_with(mut self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.supporting = Some(Box::new(content));
        self
    }

    /// Marks the content as wrong, with the error colors and for screen readers. The default is
    /// `false`.
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Limits the field to one line.
    ///
    /// Line breaks in pasted text become spaces, and the enter key calls the function of
    /// [`on_submit`](Self::on_submit).
    pub fn single_line(mut self) -> Self {
        self.single_line = true;
        self
    }

    /// Sets the smallest and the largest height in lines. Longer text scrolls.
    ///
    /// By default the field starts with one line and grows without a limit. This undoes
    /// [`single_line`](Self::single_line). If `max` is smaller than `min`, `min` counts for both.
    pub fn lines(mut self, min: usize, max: usize) -> Self {
        (self.single_line, self.min_lines, self.max_lines) = (false, min, max.max(min));
        self
    }

    /// Makes the field a password field: one line, with hidden characters and a button that shows
    /// them.
    ///
    /// The button takes the place of the trailing content. If [`trailing`](Self::trailing) or
    /// [`trailing_icon`](Self::trailing_icon) is set, there is no button.
    pub fn secure(mut self) -> Self {
        (self.single_line, self.secure) = (true, true);
        self
    }

    /// Shows `mask` instead of every character. With [`secure`](Self::secure) the default is `•`.
    pub fn mask(mut self, mask: char) -> Self {
        self.mask = Some(mask);
        self
    }

    /// Sets the name of the button that shows the password. The default is `"Show password"`.
    pub fn reveal_label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.reveal_label = label.into();
        self
    }

    /// Sets the kind of the on-screen keyboard. The default is [`Keyboard::Text`].
    pub fn keyboard(mut self, keyboard: Keyboard) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// Sets the action that the enter key of the on-screen keyboard shows. The default is
    /// [`EnterKey::Done`].
    ///
    /// With [`EnterKey::Next`], a field with [`single_line`](Self::single_line) and without
    /// [`on_submit`](Self::on_submit) moves the focus to the next field.
    #[doc(alias = "imeAction")]
    pub fn enter_key(mut self, enter_key: EnterKey) -> Self {
        self.enter_key = enter_key;
        self
    }

    /// Shows the text in a pattern, in which every `#` stands for one entered character.
    ///
    /// The other characters of the pattern are only shown and are not part of the text. With
    /// `"#### ####"`, the text `12345678` looks like `1234 5678`.
    ///
    /// A masked field ignores the pattern.
    pub fn pattern(mut self, pattern: impl Into<Rc<str>>) -> Self {
        self.pattern = Some(pattern.into());
        self
    }

    /// Changes how the text is shown, for example to group digits. The text itself stays as it is.
    ///
    /// `f` runs after [`pattern`](Self::pattern). A masked field does not call it.
    #[doc(alias = "OutputTransformation")]
    #[doc(alias = "VisualTransformation")]
    pub fn display(mut self, f: impl Fn(&mut ShownText) + 'static) -> Self {
        self.display = Some(Rc::new(f));
        self
    }

    /// Calls `f` with every edit by the user before it applies, so that `f` can change it.
    #[doc(alias = "InputTransformation")]
    pub fn revise(mut self, f: impl Fn(&mut Edit) + 'static) -> Self {
        self.revise = Some(Rc::new(f));
        self
    }

    /// Calls `f` with the text that an edit would lead to. If `f` returns `false`, the edit is
    /// dropped.
    ///
    /// It runs after [`revise`](Self::revise).
    pub fn accept(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.accept = Some(Rc::new(f));
        self
    }

    /// Calls `f` when the enter key is pressed in a field with [`single_line`](Self::single_line).
    pub fn on_submit(mut self, f: impl Fn() + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    /// Calls `f` with the layout of the text when it changes.
    #[doc(alias = "onTextLayout")]
    pub fn on_layout(mut self, f: impl Fn(&TextLayout) + 'static) -> Self {
        self.on_layout = Some(Rc::new(f));
        self
    }

    /// Keeps the text from being edited. It can still be selected and copied.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Sets the text style of the entered text. By default it is the current text style.
    pub fn style(mut self, style: impl Into<Style>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Sets the alignment of the entered text. The default is [`TextAlign::Start`].
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Gives the field quieter colors and rounded corners on all sides.
    #[doc(alias = "tonalColors")]
    #[doc(alias = "roundedShape")]
    pub fn tonal(mut self) -> Self {
        self.tonal = true;
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: TextFieldColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the space around the content.
    ///
    /// The default is 16 dp, and 8 dp above and below if the label is inside the container.
    #[doc(alias = "contentPadding")]
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Adds the text field to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    pub(crate) fn build(mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let (enabled, error) = (self.enabled, self.error);
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let is_open = self.opener.as_ref().map(|opener| opener.open);
        let is_focused =
            move || interaction.is_focused() || is_open.is_some_and(|is_open| is_open.get());
        let mask = if self.secure { self.protect(ui) } else { self.mask };

        let colors = self.colors.unwrap_or_else(|| {
            let new = match (self.outlined, self.tonal) {
                (false, false) => TextFieldColors::filled,
                (false, true) => TextFieldColors::filled_tonal,
                (true, false) => TextFieldColors::outlined,
                (true, true) => TextFieldColors::outlined_tonal,
            };
            new(&theme.colors)
        });
        let color = |color: FieldColor| color.pick(enabled, error, is_focused);
        let shape = self.shape.take().unwrap_or_else(|| {
            let key = match (self.outlined, self.tonal) {
                (_, true) => ShapeKey::CornerMedium,
                (false, _) => filled_text_field::CONTAINER_SHAPE,
                (true, _) => outlined_text_field::CONTAINER_SHAPE,
            };
            theme.corners(key).into()
        });
        let large = theme.style(filled_text_field::LABEL_FONT);
        let small = theme.style(filled_text_field::SUPPORTING_FONT);

        let motion = &theme.motion;
        let label = self.label.as_ref().map(|_| match (self.label_position, self.outlined) {
            (Some(position), _) => position,
            (None, false) => LabelPosition::Inside,
            (None, true) => LabelPosition::Cutout,
        });
        let expands = label.is_some_and(|p| p != LabelPosition::Above) && !self.minimized_label;
        let content = self.content.clone();
        let empty = ui.derive(move || content.is_empty());
        let phase = move || {
            let (focused, empty) = (is_focused(), empty.get());
            let small = !expands || focused || !empty;
            let hint = focused || (empty && !expands);
            [small, hint].map(|on| on as u8 as f32)
        };
        let [is_small, is_hinted] = untracked(phase);
        let (progress, affixes) = (ui.anim(is_small), ui.anim(is_small));
        let hint = ui.anim(is_hinted);
        let (spatial, fast, slow) = (motion.fast_spatial, motion.fast_effects, motion.slow_effects);
        ui.watch(move || {
            let [small, hinted] = phase();
            progress.animate_to(small, spatial);
            affixes.animate_to(small, fast);
            hint.animate_to(hinted, if hinted > 0.0 { slow } else { fast });
        });
        let shown = ui.derive(move || Shown {
            affixes: affixes.get() > 0.0,
            placeholder: empty.get() && hint.get() > 0.0,
        });
        let line = |motion| if enabled { motion } else { Motion::Snap };
        let gap = ui.remember(|| Rect::ZERO);
        let container = Container {
            shape,
            fill: ui.follow(color(colors.container), fast).into(),
            line: ui.follow(color(colors.line), line(fast)).into(),
            thickness: {
                let is_thick = move || enabled && is_focused();
                let thickness = move || if is_thick() { FOCUSED_THICKNESS } else { THICKNESS };
                ui.follow(Val::new(thickness), line(spatial)).into()
            },
            outlined: self.outlined,
            gap,
        };
        let label_color = ui.follow(color(colors.label), fast);

        let mut semantics = Semantics { label: self.name(), ..Semantics::default() };
        if error {
            semantics.error = Some(ui.label(Label::DefaultErrorMessage).into());
        }
        if let Content::Choice(text) = &self.content {
            semantics.value = Some(text.clone());
        }
        let half_label = small.line_height.unwrap_or(SMALL_LINE) / 2.0;
        let arrangement = Arrangement {
            label,
            align: self.label_align,
            half_label,
            single_line: self.single_line,
            padding: self.padding.unwrap_or(match label {
                Some(LabelPosition::Inside) => PADDING_AROUND_LABEL,
                _ => PADDING,
            }),
            progress,
            shown,
            gap,
        };
        let overhang = if label == Some(LabelPosition::Cutout) { half_label } else { 0.0 };
        let mut modifier = self.modifier.padding(Insets { top: overhang, ..Insets::ZERO });
        let is_input = matches!(self.content, Content::Input(_));
        modifier = match &self.opener {
            None => modifier.semantics(semantics),
            Some(Opener { open, toggle, .. }) => {
                semantics.role = Some(Role::ComboBox);
                let open = *open;
                let click = Click::shared(interaction, toggle.clone()).enabled(enabled);
                modifier
                    .semantics(Val::new(move || semantics.clone().expanded(open.get())))
                    .click(click.focusable(!is_input))
            }
        };
        let modifier =
            modifier.when(is_input, Modifier::text_field).default_min_size(MIN_WIDTH, MIN_HEIGHT);

        let part = |id: u32| Modifier::new().layout_id(id);
        let silent = |id| part(id).semantics(Semantics::hidden());
        let faded = |color: Val<Color>, opacity: Anim<f32>| {
            Val::new(move || color.get().fade(opacity.get()))
        };
        ui.layout(modifier, arrangement, |ui| {
            ui.canvas(part(CONTAINER), move |c| container.draw(c));
            if let Some(text) = self.label {
                let mut modifier = silent(LABEL);
                let mut spec = TextSpec::new(text, small.clone());
                if label == Some(LabelPosition::Above) {
                    modifier = small_line(modifier).padding(PADDING_ABOVE);
                } else {
                    let (large, small) = (large.clone(), small.clone());
                    let style = Val::new(move || large.lerp(&small, progress.get()));
                    spec.live_style = Some(style);
                }
                ui.text_node(modifier, spec, label_color);
            }
            let icon = |ui: &mut Ui<'_>, id, tint, content: Slot<'_>| {
                let space = Stack::new().align(Align::CENTER);
                let space = space.modifier(part(id).min_size(ICON_SPACE, ICON_SPACE));
                ui.with_color(color(tint), |ui| space.show(ui, content));
            };
            if let Some(leading) = self.leading {
                icon(ui, LEADING, colors.leading, leading);
            }
            if let Some(prefix) = self.prefix {
                let color = faded(color(colors.prefix), affixes);
                ui.text_node(part(PREFIX), TextSpec::new(prefix, large.clone()), color);
            }
            if let Some(placeholder) = self.placeholder {
                let color = faded(color(colors.placeholder), hint);
                let spec = TextSpec::new(placeholder, large.clone());
                ui.text_node(silent(PLACEHOLDER), spec, color);
            }
            let style = match self.style {
                Some(Style::Role(role)) => theme.style(role),
                Some(Style::Custom(style)) => style,
                None => ui.text_style(),
            };
            match self.content {
                Content::Input(state) => {
                    let caret = if error { colors.error_caret } else { colors.caret };
                    let mut input = TextInput::new(state, interaction);
                    input.style = style;
                    input.align = self.align;
                    input.color = color(colors.text);
                    input.caret_color = caret.into();
                    input.selection_color = colors.selection.into();
                    input.handle_color = Some(colors.handle.into());
                    input.enabled = enabled;
                    input.read_only = self.read_only;
                    input.keyboard = self.keyboard;
                    input.enter_key = self.enter_key;
                    input.single_line = self.single_line;
                    (input.min_lines, input.max_lines) = (self.min_lines, self.max_lines);
                    input.mask = mask;
                    input.pattern = self.pattern;
                    input.display = self.display;
                    input.revise = self.revise;
                    input.accept = self.accept;
                    input.on_submit = self.on_submit;
                    let mut modifier = part(TEXT);
                    if let Some(on_layout) = self.on_layout {
                        modifier = modifier.on_text_layout(move |layout| on_layout(layout));
                    }
                    ui.text_input(modifier, input);
                }
                Content::Choice(text) => {
                    let mut spec = TextSpec::new(text, style);
                    spec.align = self.align;
                    if self.single_line {
                        (spec.max_lines, spec.overflow) = (1, Overflow::Ellipsis);
                    }
                    ui.text_node(silent(TEXT), spec, color(colors.text));
                }
            }
            if let Some(suffix) = self.suffix {
                let color = faded(color(colors.suffix), affixes);
                ui.text_node(part(SUFFIX), TextSpec::new(suffix, large), color);
            }
            if let Some(trailing) = self.trailing {
                icon(ui, TRAILING, colors.trailing, trailing);
            }
            if let Some(supporting) = self.supporting {
                let modifier = small_line(part(SUPPORTING)).padding(SUPPORTING_PADDING);
                ui.with_content(color(colors.supporting), small, |ui| {
                    ui.stack(modifier, supporting);
                });
            }
            if let Some(opener) = self.opener {
                (opener.menu)(ui, overhang);
            }
        });
    }

    fn protect(&mut self, ui: &mut Ui<'_>) -> Option<char> {
        let revealed = ui.remember(|| false);
        if self.trailing.is_none() {
            let (label, enabled) = (self.reveal_label.clone(), self.enabled);
            self.trailing = Some(Box::new(move |ui| {
                let on = revealed.get();
                let color = ui.content_color();
                let mut colors =
                    IconButtonStyle::Standard.colors(&ui.colors(), color.clone(), true);
                colors.checked_content = color;
                IconButton::standard(if on { VISIBILITY_OFF } else { VISIBILITY }, label)
                    .toggle(on, move |on| revealed.set(on))
                    .colors(colors)
                    .enabled(enabled)
                    .show(ui);
            }));
        }
        (!revealed.get()).then(|| self.mask.unwrap_or(BULLET))
    }
}

fn small_line(modifier: Modifier) -> Modifier {
    modifier.height_in(SMALL_LINE, f32::INFINITY).wrap_height(Align::CENTER)
}

#[derive(Clone, Copy, PartialEq)]
struct Shown {
    affixes: bool,
    placeholder: bool,
}

struct Container {
    shape: Shape,
    fill: Val<Color>,
    line: Val<Color>,
    thickness: Val<f32>,
    outlined: bool,
    gap: State<Rect>,
}

impl Container {
    fn draw(&self, c: &mut Canvas<'_>) {
        let gap = self.gap.get();
        if gap.width() <= 0.0 {
            return self.draw_whole(c);
        }
        let Size { width, height } = c.size();
        let around = [
            Rect::new(0.0, 0.0, gap.x0, height),
            Rect::new(gap.x0, gap.y1, gap.x1, height),
            Rect::new(gap.x1, 0.0, width, height),
        ];
        for part in around {
            c.scoped(|c| {
                c.clip_rect(part);
                self.draw_whole(c);
            });
        }
    }

    fn draw_whole(&self, c: &mut Canvas<'_>) {
        let (fill, line) = (self.fill.get(), self.line.get());
        let thickness = self.thickness.get();
        if fill.a > 0.0 {
            c.fill_shape(&self.shape, &Brush::Solid(fill));
        }
        if line.a <= 0.0 {
            return;
        }
        let brush = Brush::Solid(line);
        if self.outlined {
            let thickness = c.ceil(thickness);
            c.stroke_shape(&self.shape, thickness, &brush);
        } else {
            let Size { width, height } = c.size();
            c.scoped(|c| {
                c.clip_shape(&self.shape);
                c.fill_rect(Rect::new(0.0, height - thickness, width, height), &brush);
            });
        }
    }
}

struct Arrangement {
    label: Option<LabelPosition>,
    align: [Cross; 2],
    half_label: f32,
    single_line: bool,
    padding: Insets,
    progress: Anim<f32>,
    shown: State<Shown>,
    gap: State<Rect>,
}

#[derive(Clone, Copy, Default)]
struct Part {
    child: Option<usize>,
    size: Size,
    inset: Point,
}

impl Part {
    fn new(cx: &mut MeasureCx<'_>, id: u32, sides: [f32; 2], line: f32, c: Constraints) -> Self {
        let Some(child) = cx.find(id) else { return Self::default() };
        let [start, end] = sides.map(|side| cx.round(side));
        let space = Constraints { min_height: 0.0, ..c }.shrink(start + end, 0.0);
        let mut size = cx.measure(child, space);
        if cx.is_intrinsic() {
            let width = cx.intrinsic(child, Axis::Horizontal, Intrinsic::Max, f32::INFINITY);
            size.width = size.width.min(width);
        }
        let height = size.height.max(cx.round(line)).min(c.max_height);
        Self {
            child: Some(child),
            inset: Point::new(start, (height - size.height) / 2.0),
            size: Size::new(size.width + start + end, height),
        }
    }

    fn place(self, cx: &mut MeasureCx<'_>, x: f32, y: f32, width: f32) {
        if let Some(child) = self.child {
            cx.place_start(child, x + self.inset.x, y + self.inset.y, width);
        }
    }
}

impl Measure for Arrangement {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        use LabelPosition::{Above, Cutout, Inside};
        let shown = self.shown.get();
        let progress = if self.label.is_some() { self.progress.get() } else { 1.0 };
        let mix = |a: f32, b: f32| a + (b - a) * progress;
        let bias = |align: Cross, space: f32| match align {
            Cross::Bias(bias) => space * (1.0 + bias) / 2.0,
            Cross::Baseline => 0.0,
        };
        let [top, bottom] = [self.padding.top, self.padding.bottom].map(|side| cx.round(side));
        let loose = c.loose();

        let leading = Part::new(cx, LEADING, [0.0; 2], 0.0, loose);
        let mut used = leading.size.width;
        let trailing = Part::new(cx, TRAILING, [0.0; 2], 0.0, loose.shrink(used, 0.0));
        used += trailing.size.width;
        let side = |padding: f32, icon: Part| match icon.child {
            Some(_) => (padding - ICON_MARGIN).max(0.0),
            None => padding,
        };
        let start = side(self.padding.start, leading);
        let end = side(self.padding.end, trailing);

        let (mut prefix, mut suffix) = (Part::default(), Part::default());
        if shown.affixes {
            prefix = Part::new(cx, PREFIX, [start, AFFIX_GAP], LINE, loose.shrink(used, 0.0));
            used += prefix.size.width;
            suffix = Part::new(cx, SUFFIX, [AFFIX_GAP, end], LINE, loose.shrink(used, 0.0));
            used += suffix.size.width;
        }

        let label_line = mix(LINE, SMALL_LINE);
        let label = match self.label {
            Some(Inside) => {
                Part::new(cx, LABEL, [start, end], label_line, loose.shrink(used, bottom))
            }
            Some(Cutout) => {
                let beside = mix(used, 0.0) + self.padding.start + self.padding.end;
                Part::new(cx, LABEL, [0.0; 2], label_line, loose.shrink(beside, bottom))
            }
            _ => Part::default(),
        };
        let above = if self.label == Some(Above) { cx.find(LABEL) } else { None };
        let supporting = cx.find(SUPPORTING);
        let mut outside = 0.0;
        if c.max_height.is_finite() {
            for child in [above, supporting].into_iter().flatten() {
                outside += cx.intrinsic(child, Axis::Vertical, Intrinsic::Min, c.min_width);
            }
        }

        let text_top = match self.label {
            Some(Inside) => top + label.size.height,
            _ => top.max(label.size.height / 2.0),
        };
        let sides = [
            if prefix.child.is_some() { 0.0 } else { start },
            if suffix.child.is_some() { 0.0 } else { end },
        ];
        let space = c.shrink(used, text_top + bottom + outside);
        let text = Part::new(cx, TEXT, sides, LINE, space);
        let mut placeholder = Part::default();
        if shown.placeholder {
            placeholder = Part::new(cx, PLACEHOLDER, sides, LINE, space.loose());
        }

        let middle =
            text.size.width.max(placeholder.size.width) + prefix.size.width + suffix.size.width;
        let label_width = match self.label {
            Some(Inside) => label.size.width,
            _ => mix(label.size.width, 0.0),
        };
        let mut width = leading.size.width + middle.max(label_width) + trailing.size.width;
        if self.label == Some(Cutout) {
            let small = label.size.width + self.padding.start + self.padding.end;
            width = width.max(cx.round(small * progress));
        }
        if cx.is_intrinsic() && c.max_width.is_finite() {
            width = c.max_width;
        }
        let width = c.constrain_width(width);

        let height = [text, placeholder, prefix, suffix]
            .iter()
            .fold(mix(label.size.height, 0.0), |height, part| height.max(part.size.height));
        let label_space = match self.label {
            Some(Inside) => {
                (label.size.height * ACCELERATE.apply(progress)).max(self.half_label * 2.0)
            }
            Some(Cutout) => mix(0.0, (label.size.height / 2.0 - top).max(0.0)),
            _ => 0.0,
        };
        let height = cx.round(top + label_space + height + bottom);
        let height = height.max(leading.size.height).max(trailing.size.height);
        let across = Constraints { max_width: width, ..loose };
        let mut measure = |child: Option<usize>, c| child.map_or(0.0, |i| cx.measure(i, c).height);
        let above_height = measure(above, across);
        let supporting_height = measure(supporting, across.shrink(0.0, above_height + height));
        let total = c.constrain_height(above_height + height + supporting_height);
        let height = total - above_height - supporting_height;

        if let Some(container) = cx.find(CONTAINER) {
            cx.measure(container, Constraints::fixed(Size::new(width, height)));
            cx.place(container, 0.0, above_height);
        }
        let center = |part: Part| (height - part.size.height) / 2.0;
        let text_y = |part: Part| {
            let y = match self.label {
                None | Some(Cutout) if self.single_line => {
                    center(part).max(label.size.height / 2.0)
                }
                _ => text_top,
            };
            above_height + y
        };
        leading.place(cx, 0.0, above_height + center(leading), width);
        let mut x = leading.size.width;
        prefix.place(cx, x, text_y(prefix), width);
        x += prefix.size.width;
        text.place(cx, x, text_y(text), width);
        placeholder.place(cx, x, text_y(placeholder), width);
        let x = width - trailing.size.width;
        suffix.place(cx, x - suffix.size.width, text_y(suffix), width);
        trailing.place(cx, x, above_height + center(trailing), width);
        if let Some(supporting) = supporting {
            cx.place_start(supporting, 0.0, above_height + height, width);
        }

        let [small, large] = self.align;
        match self.label {
            None => {}
            Some(Above) => {
                if let Some(above) = above {
                    let x = bias(small, width - cx.size(above).width);
                    cx.place_start(above, x, 0.0, width);
                }
            }
            Some(Inside) => {
                let from = if self.single_line { center(label) } else { top + self.half_label };
                let space = width - leading.size.width - trailing.size.width - label.size.width;
                let x = mix(bias(large, space), bias(small, space));
                label.place(cx, leading.size.width + x, mix(from, top), width);
            }
            Some(Cutout) => {
                let from = if self.single_line { center(label) } else { top };
                let (left, right) = (leading.size.width + start, trailing.size.width + end);
                let from_x = left + bias(large, width - left - right - label.size.width);
                let (left, right) = (self.padding.start, self.padding.end);
                let space = width - left - right;
                let to_x = left + bias(small, space - label.size.width);
                let to = -label.size.height / 2.0;
                label.place(cx, mix(from_x, to_x), mix(from, to), width);

                let open = Size::new(label.size.width * progress, label.size.height * progress);
                let x = left + bias(small, space - open.width);
                let mut x0 = (x - CUTOUT_GAP).max(0.0);
                let mut x1 = (x + open.width + CUTOUT_GAP).min(width);
                if cx.is_rtl() {
                    (x0, x1) = (width - x1, width - x0);
                }
                if open.width <= 0.0 {
                    x1 = x0;
                }
                if !cx.is_intrinsic() {
                    let [x0, x1, y1] = [x0, x1, open.height / 2.0].map(|v| cx.round(v));
                    self.gap.set(Rect::new(x0, 0.0, x1, y1));
                }
            }
        }
        if self.label != Some(Cutout) && !cx.is_intrinsic() {
            self.gap.set(Rect::ZERO);
        }
        Size::new(width, total)
    }
}
