use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use material3_render::{Brush, Color, Point, Rect, Scene, Size};
use parley::{Affinity, Cluster, Cursor, Layout, Selection};

use crate::input::{FocusMove, ImeEvent, Interaction, Key, KeyEvent, move_focus};
use crate::layout::{Axis, Constraints};
use crate::preferences::Preferences;
use crate::scroll::ScrollState;
use crate::shown_text::{ShownText, Side as Beside};
use crate::state::{State, Val, untracked};
use crate::text::{
    self, Fonts, Ink, OBJECT, SpanStyle, TextAlign, TextLayout, TextPart, TextSpec, TextStyle,
};
use crate::text_tools::{Busy, End, MenuAt, Side, Tools};
use crate::words;

const UNDO_LIMIT: usize = 200;
const BLINK: f64 = 0.5;
const CARET_WIDTH: f32 = 2.0;

/// A clipboard for [`set_clipboard`].
#[doc(alias = "ClipboardManager")]
pub trait Clipboard {
    /// Returns the text in the clipboard, or `None` if there is no text.
    fn get(&mut self) -> Option<String>;
    /// Puts a text into the clipboard.
    fn set(&mut self, text: &str);

    /// Returns whether there is a text to paste. By default this reads the text.
    fn has_text(&mut self) -> bool {
        self.get().is_some_and(|text| !text.is_empty())
    }
}

struct Local(Option<String>);

impl Clipboard for Local {
    fn get(&mut self) -> Option<String> {
        self.0.clone()
    }

    fn set(&mut self, text: &str) {
        self.0 = Some(text.to_owned());
    }
}

thread_local! {
    static CLIPBOARD: RefCell<Box<dyn Clipboard>> = RefCell::new(Box::new(Local(None)));
}

/// Sets the clipboard for all interfaces of this thread.
///
/// Without it, copied text stays within the thread.
pub fn set_clipboard(clipboard: impl Clipboard + 'static) {
    CLIPBOARD.with(|c| *c.borrow_mut() = Box::new(clipboard));
}

/// Puts a text into the clipboard.
#[doc(alias = "LocalClipboard")]
pub fn copy_text(text: &str) {
    CLIPBOARD.with(|c| c.borrow_mut().set(text));
}

/// Returns the text in the clipboard, or `None` if there is no text.
#[doc(alias = "LocalClipboard")]
pub fn paste_text() -> Option<String> {
    CLIPBOARD.with(|c| c.borrow_mut().get())
}

pub(crate) fn can_paste() -> bool {
    CLIPBOARD.with(|c| c.borrow_mut().has_text())
}

/// The text of a [`TextInput`] with its cursor, its selection and the steps that can be undone.
///
/// The handle is `Copy`. All indices are in bytes.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let name = ui.text_state("Ada");
/// let mut input = TextInput::new(name, ui.interaction());
/// input.single_line = true;
/// ui.text_input(Modifier::new().width(240.0), input);
/// let greeting = TextSpec::new(format!("Hello, {}", name.text()), TextStyle::default());
/// ui.text_node(Modifier::new(), greeting, Color::BLACK);
/// # }
/// ```
#[doc(alias = "TextFieldState")]
#[doc(alias = "TextFieldValue")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextState {
    text: State<String>,
    revision: State<u32>,
    editor: State<Rc<RefCell<Editor>>>,
    pub(crate) tools: State<Tools>,
    unmasked: State<Option<usize>>,
}

#[derive(Default)]
struct Editor {
    text: String,
    shown: ShownText,
    version: u32,
    view: View,
    others: Vec<View>,
    selection: Selection,
    first_word: Option<Range<usize>>,
    compose: Option<Composition>,
    hide_caret: bool,
    follow: bool,
    select: Option<Range<usize>>,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
    typing: bool,
    grip: Option<Grip>,
    touched: bool,
    blink_start: f64,
}

struct Composition {
    range: Range<usize>,
    text: String,
}

impl Editor {
    fn composed(&self) -> Option<Range<usize>> {
        self.compose.as_ref().map(|composition| composition.range.clone())
    }
}

struct View {
    field: Option<Interaction>,
    layout: Layout<Ink>,
    layout_id: u64,
    setup: Option<Setup>,
    version: u32,
    scroll: ScrollState,
}

impl Default for View {
    fn default() -> Self {
        let (layout, scroll) = (Layout::default(), ScrollState::new(0.0));
        Self { field: None, layout, layout_id: 0, setup: None, version: 0, scroll }
    }
}

impl Editor {
    fn turn_to(&mut self, field: Interaction) {
        if self.view.field == Some(field) {
            return;
        }
        let is_gone = |view: &View| view.field.is_none_or(|field| !field.is_alive());
        if let Some(at) = self.others.iter().position(|view| view.field == Some(field)) {
            std::mem::swap(&mut self.view, &mut self.others[at]);
        } else if !is_gone(&self.view) {
            self.others.push(std::mem::take(&mut self.view));
        }
        self.view.field = Some(field);
        for view in self.others.extract_if(.., |view| is_gone(view)) {
            view.scroll.dispose();
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Grip {
    at: Point,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Cut,
    Copy,
    Paste,
    SelectAll,
    ToggleMenu,
    Grab(End),
    Pull(Point),
    Release,
}

#[derive(Clone, PartialEq)]
struct Setup {
    style: TextStyle,
    spans: Rc<[(Range<usize>, SpanStyle)]>,
    align: TextAlign,
    rtl: bool,
    single_line: bool,
    width: f32,
    compose: Option<Range<usize>>,
}

impl TextState {
    /// Creates a state that lives as long as the thread.
    ///
    /// Inside the interface, use [`Ui::text_state`](crate::Ui::text_state) instead.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: State::new(text.into()),
            revision: State::new(0),
            editor: State::new(Rc::default()),
            tools: State::new(Tools::default()),
            unmasked: State::new(None),
        }
    }

    pub(crate) fn dispose(self) {
        let editor = self.editor();
        let Editor { view, others, .. } = &*editor.borrow();
        others.iter().chain([view]).for_each(|view| view.scroll.dispose());
        self.text.dispose();
        self.revision.dispose();
        self.editor.dispose();
        self.tools.dispose();
        self.unmasked.dispose();
    }

    /// Returns the text and subscribes the reader to changes.
    pub fn text(self) -> String {
        self.text.get()
    }

    /// Calls `f` with the text without cloning it and subscribes the reader to changes.
    pub fn with<R>(self, f: impl FnOnce(&str) -> R) -> R {
        self.text.with(|text| f(text))
    }

    /// Returns whether there is no text and subscribes the reader to changes.
    pub fn is_empty(self) -> bool {
        self.text.with(String::is_empty)
    }

    /// Replaces the text. The cursor moves to its end.
    pub fn set_text(self, text: impl Into<String>) {
        self.mask_all();
        self.text.set(text.into());
        self.touch();
    }

    /// Removes the text.
    pub fn clear(self) {
        self.set_text("");
    }

    /// Selects a range of the text, with the cursor at its end. An empty range only moves the
    /// cursor.
    pub fn select(self, range: Range<usize>) {
        self.editor().borrow_mut().select = Some(range);
        self.touch();
    }

    /// Selects the whole text.
    pub fn select_all(self) {
        self.select(0..self.text.peek_with(String::len));
    }

    pub(crate) fn is_unmasked(self) -> bool {
        self.unmasked.peek().is_some()
    }

    pub(crate) fn mask_all(self) {
        self.unmasked.set(None);
    }

    fn touch(self) {
        self.editor().borrow_mut().follow = true;
        self.revision.update(|r| *r = r.wrapping_add(1));
    }

    fn editor(self) -> Rc<RefCell<Editor>> {
        self.editor.peek()
    }
}

/// The kind of on-screen keyboard for a text field. It does not limit what can be entered.
#[doc(alias = "KeyboardType")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keyboard {
    /// A keyboard for any text.
    #[default]
    Text,
    /// A keyboard for digits.
    Number,
    /// A keyboard for digits and a decimal separator.
    Decimal,
    /// A keyboard for phone numbers.
    Phone,
    /// A keyboard for email addresses.
    Email,
    /// A keyboard for web addresses.
    Url,
}

/// What the Enter key of an on-screen keyboard shows in a text field with a single line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "ImeAction")]
pub enum EnterKey {
    /// The input is finished.
    #[default]
    Done,
    /// The next text field follows. Without [`TextInput::on_submit`], the key moves the focus
    /// there.
    Next,
    /// A search begins.
    Search,
    /// A message is sent.
    Send,
    /// The entered address is opened.
    Go,
}

/// The content of a text field, as an input method sees it. All indices are in bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextContent {
    /// The whole text.
    pub text: String,
    /// The beginning of the selection and the cursor. Both are equal if nothing is selected.
    pub selection: (usize, usize),
    /// The range that the input method is still composing.
    pub compose: Option<(usize, usize)>,
}

/// What an input method has to know about the text field with the focus, see
/// [`Root::editing`](crate::Root::editing).
#[derive(Clone, Debug, PartialEq)]
pub struct Editing {
    /// The text and the selection.
    pub content: TextContent,
    /// The kind of on-screen keyboard.
    pub keyboard: Keyboard,
    /// What the Enter key shows.
    pub enter_key: EnterKey,
    /// Whether the text has only one line.
    pub single_line: bool,
    /// Whether the text is hidden, as in a field for a password.
    pub secret: bool,
}

/// A change that the user is making to a text, for [`TextInput::revise`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The text after the change.
    pub text: String,
    /// The range of the text that has been typed or pasted, in bytes. The cursor moves to its end.
    pub inserted: Range<usize>,
}

/// A text that can be edited or selected, without any decoration. See
/// [`Ui::text_input`](crate::Ui::text_input).
///
/// Set the fields that differ from the defaults of [`new`](Self::new).
pub struct TextInput {
    /// The text with its cursor and its selection.
    pub state: TextState,
    /// Receives the focus and hovering.
    pub interaction: Interaction,
    /// Whether the text reacts to input. The default is `true`.
    pub enabled: bool,
    /// Whether the text can only be selected and copied. The default is `false`.
    pub read_only: bool,
    /// Whether this is ordinary text that can be selected, as created by [`label`](Self::label).
    pub is_label: bool,
    /// The style of the text.
    pub style: TextStyle,
    /// The alignment of the lines.
    pub align: TextAlign,
    /// The color of the text. The default is black.
    pub color: Val<Color>,
    /// Styles for ranges of the text, in bytes.
    pub spans: Rc<[(Range<usize>, SpanStyle)]>,
    /// The places of elements in the text.
    pub parts: Rc<[TextPart]>,
    /// The color of the cursor. The default is black.
    pub caret_color: Val<Color>,
    /// The color of the handles for selecting with a finger. `None` takes the color of the cursor.
    pub handle_color: Option<Val<Color>>,
    /// The color behind selected text. The default is a transparent black.
    pub selection_color: Val<Color>,
    /// The kind of on-screen keyboard.
    pub keyboard: Keyboard,
    /// What the Enter key of an on-screen keyboard shows.
    pub enter_key: EnterKey,
    /// Whether the text stays on one line and scrolls sideways. Pasted line breaks become spaces.
    pub single_line: bool,
    /// The number of lines for which there is always space. The default is `1`.
    pub min_lines: usize,
    /// The number of lines up to which the field grows. Then it scrolls. The default is unlimited.
    pub max_lines: usize,
    /// A character that is shown instead of every character, for passwords. The text cannot be
    /// copied then.
    pub mask: Option<char>,
    /// A pattern for showing the text, in which every `#` stands for one character of it.
    ///
    /// For example, `"(###) ###-####"` formats a phone number. The text itself does not change.
    pub pattern: Option<Rc<str>>,
    /// Changes how the text is shown without changing the text itself. Has no effect with a
    /// [`mask`](Self::mask).
    pub display: Option<Rc<dyn Fn(&mut ShownText)>>,
    /// Changes what the user enters before it is applied.
    pub revise: Option<Rc<dyn Fn(&mut Edit)>>,
    /// Decides whether a change by the user is applied. It gets the whole new text after
    /// [`revise`](Self::revise).
    pub accept: Option<Rc<dyn Fn(&str) -> bool>>,
    /// Runs when Enter is pressed in a field with a single line.
    pub on_submit: Option<Rc<dyn Fn()>>,
    pub(crate) rtl: bool,
}

impl TextInput {
    pub(crate) fn is_alive(&self) -> bool {
        self.state.text.is_alive()
    }

    /// Creates a text that can be edited and reports its focus to `interaction`.
    pub fn new(state: TextState, interaction: Interaction) -> Self {
        Self {
            state,
            interaction,
            enabled: true,
            read_only: false,
            is_label: false,
            style: TextStyle::default(),
            align: TextAlign::Start,
            color: Color::BLACK.into(),
            spans: Rc::new([]),
            parts: Rc::new([]),
            caret_color: Color::BLACK.into(),
            handle_color: None,
            selection_color: Color::BLACK.with_alpha(0.3).into(),
            keyboard: Keyboard::Text,
            enter_key: EnterKey::Done,
            single_line: false,
            min_lines: 1,
            max_lines: usize::MAX,
            mask: None,
            pattern: None,
            display: None,
            revise: None,
            accept: None,
            on_submit: None,
            rtl: false,
        }
    }

    /// Creates ordinary text that can be selected and copied, but not edited.
    pub fn label(state: TextState, interaction: Interaction) -> Self {
        Self { is_label: true, read_only: true, ..Self::new(state, interaction) }
    }

    pub(crate) fn same_layout(&self, other: &Self) -> bool {
        (self.state, self.interaction) == (other.state, other.interaction)
            && self.style == other.style
            && self.align == other.align
            && self.single_line == other.single_line
            && (self.min_lines, self.max_lines) == (other.min_lines, other.max_lines)
            && (self.mask, &self.pattern) == (other.mask, &other.pattern)
            && match (&self.display, &other.display) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            }
            && (self.is_label, &self.spans) == (other.is_label, &other.spans)
            && self.parts == other.parts
    }

    fn caret_width(&self) -> f32 {
        if self.is_label { 0.0 } else { CARET_WIDTH }
    }

    fn editor(&self) -> Rc<RefCell<Editor>> {
        let editor = self.state.editor();
        editor.borrow_mut().turn_to(self.interaction);
        editor
    }

    pub(crate) fn scroll(&self) -> ScrollState {
        self.editor().borrow().view.scroll
    }

    pub(crate) fn show(&self, text: &str) -> ShownText {
        if let Some(mask) = self.mask {
            return ShownText::masked(text, mask, self.state.unmasked.get());
        }
        let mut shown = match &self.pattern {
            Some(pattern) => ShownText::patterned(text, pattern),
            None => ShownText::new(text),
        };
        if let Some(display) = &self.display {
            display(&mut shown);
        }
        shown
    }

    fn setup(&self, width: f32, compose: Option<Range<usize>>) -> Setup {
        let Self { align, rtl, single_line, .. } = *self;
        let (style, spans) = (self.style.clone(), self.spans.clone());
        Setup { style, spans, align, rtl, single_line, width, compose }
    }

    fn spec(&self, shown: &ShownText, setup: &Setup) -> TextSpec {
        let at = |range: &Range<usize>| {
            let start = shown.place_of(range.start);
            start..shown.place_of(range.end).max(start)
        };
        let underline = SpanStyle { underline: true, ..Default::default() };
        let composed = setup.compose.as_ref().map(|range| (at(range), underline));
        let spans = setup.spans.iter().map(|(range, span)| (at(range), span.clone()));
        TextSpec {
            align: setup.align,
            rtl: setup.rtl,
            spans: spans.chain(shown.spans().iter().cloned()).chain(composed).collect(),
            parts: self.parts.clone(),
            ..TextSpec::new(&**shown, setup.style.clone())
        }
    }

    fn lay_out(&self, fonts: &mut Fonts, shown: &ShownText, setup: &Setup) -> Layout<Ink> {
        fonts.layout_editor(&self.spec(shown, setup), setup.single_line, setup.width)
    }

    pub(crate) fn content_widths(&self, fonts: &mut Fonts) -> (f32, f32) {
        if !self.is_label {
            return (0.0, 0.0);
        }
        let shown = self.state.text.with(|text| self.show(text));
        fonts.content_widths(&self.spec(&shown, &self.setup(f32::INFINITY, None)))
    }

    fn lines(&self) -> usize {
        if self.is_label { self.max_lines } else { usize::MAX }
    }

    pub(crate) fn layout_id(&self) -> u64 {
        self.editor().borrow().view.layout_id
    }

    pub(crate) fn text_layout(&self) -> TextLayout {
        let editor = self.editor();
        let Editor { view, shown, .. } = &*editor.borrow();
        TextLayout::of_editor(view.layout_id, &view.layout, shown, self.lines())
    }

    pub(crate) fn places(&self) -> Vec<Vec<Rect>> {
        if self.parts.is_empty() {
            return Vec::new();
        }
        text::places(&self.editor().borrow().view.layout, self.lines(), &self.parts)
    }

    pub(crate) fn baseline(&self, last: bool) -> f32 {
        let editor = self.editor();
        let layout = &editor.borrow().view.layout;
        let line = if last { layout.len().min(self.max_lines).max(1) - 1 } else { 0 };
        layout.get(line).map_or(0.0, |line| line.metrics().baseline)
    }

    fn refresh(&self, fonts: &mut Fonts, editor: &mut Editor, width: Option<f32>) -> bool {
        let shown = self.state.text.with(|text| self.show(text));
        let edited = *shown != *editor.shown;
        let restyled = shown.spans() != editor.shown.spans();
        let is_new = edited || editor.view.version != editor.version;
        let goes_on = |c: &Composition| self.state.text.with(|text| *text == c.text);
        if !editor.compose.as_ref().is_none_or(goes_on) {
            (editor.compose, editor.hide_caret) = (None, false);
        }

        let old = editor.view.setup.as_ref();
        let width = width.or(old.map(|setup| setup.width)).unwrap_or(f32::INFINITY);
        let setup = self.setup(width, editor.composed());
        if !is_new && !restyled && old == Some(&setup) {
            return false;
        }
        editor.view.layout = self.lay_out(fonts, &shown, &setup);
        editor.view.layout_id = TextLayout::next_id();
        editor.view.setup = Some(setup);
        if !edited {
            editor.view.version = editor.version;
            editor.shown = shown;
            editor.selection = editor.selection.refresh(&editor.view.layout);
            return is_new;
        }
        let is_same_text = self.state.text.with(|text| *text == editor.text);
        let after = |cursor: Cursor| match is_same_text {
            true => shown.place_of(editor.shown.own_place(cursor.index(), Beside::Before)),
            false => shown.len(),
        };
        let (anchor, focus) = (after(editor.selection.anchor()), after(editor.selection.focus()));
        editor.shown = shown;
        self.state.text.with(|text| editor.text.clone_from(text));
        editor.first_word = None;
        editor.version = editor.version.wrapping_add(1);
        editor.view.version = editor.version;
        self.place(editor, anchor, focus);
        self.put_tools_away();
        !is_same_text
    }

    fn apply_selection(&self, editor: &mut Editor) {
        if let Some(range) = editor.select.take() {
            let at = |i| self.state.text.peek_with(|text| self.place_in(text, i));
            self.place(editor, at(range.start), at(range.end));
        }
    }

    fn place_in(&self, text: &str, own: usize) -> usize {
        untracked(|| self.show(text)).place_of(text.floor_char_boundary(own))
    }

    fn height_of(&self, layout: &Layout<Ink>) -> f32 {
        let line = self.style.line_height.unwrap_or(self.style.size * 1.2);
        let lines = |n: usize| if n == usize::MAX { f32::INFINITY } else { line * n as f32 };
        layout.height().max(lines(self.min_lines)).min(lines(self.max_lines))
    }

    pub(crate) fn intrinsic_height(&self, fonts: &mut Fonts, width: f32) -> f32 {
        let shown = self.state.text.with(|text| self.show(text));
        self.height_of(&self.lay_out(fonts, &shown, &self.setup(width, None)))
    }

    pub(crate) fn measure(&self, fonts: &mut Fonts, c: Constraints) -> Size {
        let editor = self.editor();
        let editor = &mut *editor.borrow_mut();
        let is_new = self.refresh(fonts, editor, Some(c.max_width));
        let content = editor.view.layout.full_width() + self.caret_width();
        let width = content.max(c.min_width).min(c.max_width);
        if width != c.max_width && !c.max_width.is_infinite() {
            self.refresh(fonts, editor, Some(width));
        }
        let content = Size::new(content, editor.view.layout.height());
        let size = c.constrain(Size::new(width, self.height_of(&editor.view.layout)));
        if self.is_label {
            return size;
        }
        let (axis, scroll) = (self.axis(), editor.view.scroll);
        scroll.report(axis.main(size), axis.main(content));
        if is_new && untracked(|| !self.interaction.is_focused()) {
            let from_right = self.single_line && editor.view.layout.is_rtl();
            self.scroll_to(scroll, if from_right { content.width - size.width } else { 0.0 });
        }
        size
    }

    pub(crate) fn axis(&self) -> Axis {
        if self.single_line { Axis::Horizontal } else { Axis::Vertical }
    }

    fn origin(&self, editor: &Editor) -> Point {
        editor.view.scroll.shift(self.axis(), false, self.rtl)
    }

    fn scroll_to(&self, scroll: ScrollState, at: f32) {
        let from_right = self.single_line && self.rtl;
        scroll.scroll_to(if from_right { untracked(|| scroll.max()) - at } else { at });
    }

    pub(crate) fn show_caret(&self) {
        self.state.editor().borrow_mut().touched = true;
    }

    pub(crate) fn follow_caret(&self) {
        self.state.editor().borrow_mut().follow = true;
    }

    pub(crate) fn catch_up_with_caret(&self) -> Option<Rect> {
        let editor = self.editor();
        let editor = &mut *editor.borrow_mut();
        if !std::mem::take(&mut editor.follow) {
            return None;
        }
        self.apply_selection(editor);
        let caret = self.caret(editor);
        if self.is_label {
            return Some(caret);
        }
        let (from, to) = match self.axis() {
            Axis::Horizontal => (caret.x0, caret.x1),
            Axis::Vertical => (caret.y0, caret.y1),
        };
        let (scroll, at) = (editor.view.scroll, self.axis().of(self.origin(editor)));
        let extent = untracked(|| scroll.viewport());
        if from < 0.0 {
            self.scroll_to(scroll, from - at);
        } else if to > extent {
            self.scroll_to(scroll, to - extent - at);
        }
        Some(self.caret(editor))
    }

    fn caret(&self, editor: &Editor) -> Rect {
        let r = editor.selection.focus().geometry(&editor.view.layout, CARET_WIDTH);
        let [x0, y0, x1, y1] = [r.x0, r.y0, r.x1, r.y1].map(|v| v as f32);
        let excess = self.style.line_height.map_or(0.0, |line| (y1 - y0 - line).max(0.0));
        Rect::new(x0, y0 + excess / 2.0, x1, y1 - excess / 2.0).translate(self.origin(editor))
    }

    pub(crate) fn paint(
        &self,
        scene: &mut Scene,
        size: Size,
        now: f64,
        can_type: bool,
    ) -> Option<f64> {
        self.state.revision.get();
        self.state.text.with(|_| ());
        let editor = self.editor();
        let editor = &mut *editor.borrow_mut();
        editor.view.scroll.offset();
        self.apply_selection(editor);
        let focused = self.interaction.is_focused();
        let at = self.origin(editor);
        scene.save();
        let is_cut_off = self.lines() < editor.view.layout.len();
        let scrolls = !self.single_line && (editor.view.scroll.max() > 0.0 || is_cut_off);
        let above = if scrolls { 0.0 } else { 4.0 };
        scene.clip_rect(Rect::new(-1.0, -above, size.width + 1.0, size.height + above));
        if focused && !editor.selection.is_collapsed() {
            let brush = Brush::Solid(self.selection_color.get());
            editor.selection.geometry_with(&editor.view.layout, |r, _| {
                let [x0, y0, x1, y1] = [r.x0, r.y0, r.x1, r.y1].map(|v| v as f32);
                scene.fill_rect(Rect::new(x0, y0, x1, y1).translate(at), &brush);
            });
        }
        let brush = Brush::Solid(self.color.get());
        text::paint(&editor.view.layout, self.lines(), scene, at, &brush);

        let mut next = None;
        let has_caret = focused && can_type && !self.read_only && !editor.hide_caret;
        if has_caret && editor.selection.is_collapsed() {
            if std::mem::take(&mut editor.touched) {
                editor.blink_start = now;
            }
            let phase = (now - editor.blink_start) / BLINK;
            if (phase.max(0.0) as u64).is_multiple_of(2) {
                let mut caret = self.caret(editor);
                caret.x0 = caret.x0.clamp(0.0, (size.width - CARET_WIDTH).max(0.0));
                caret.x1 = caret.x0 + CARET_WIDTH;
                scene.fill_rect(caret, &Brush::Solid(self.caret_color.get()));
            }
            next = Some(editor.blink_start + (phase.max(0.0).floor() + 1.0) * BLINK);
        }
        scene.restore();
        next
    }

    pub(crate) fn caret_rect(&self) -> Rect {
        self.caret(&self.editor().borrow())
    }

    fn edit<R>(&self, fonts: &mut Fonts, f: impl FnOnce(&mut Fonts, &mut Editor) -> R) -> R {
        let editor = self.editor();
        let result = {
            let editor = &mut *editor.borrow_mut();
            untracked(|| self.refresh(fonts, editor, None));
            self.apply_selection(editor);
            editor.touched = true;
            f(fonts, editor)
        };
        self.state.touch();
        result
    }

    fn replace(
        &self,
        fonts: &mut Fonts,
        editor: &mut Editor,
        range: Range<usize>,
        with: &str,
    ) -> bool {
        let before = self.state.text.peek();
        let inserted = range.start..range.start + with.len();
        let mut after = Edit { text: before.clone(), inserted };
        after.text.replace_range(range.clone(), with);
        let mut as_asked = true;
        if let Some(revise) = &self.revise {
            let asked = after.clone();
            revise(&mut after);
            as_asked = after == asked;
        }
        if self.accept.as_ref().is_some_and(|accept| !accept(&after.text)) {
            return false;
        }
        let one_char = range.is_empty() && with.chars().count() == 1;
        let typing = one_char && !with.chars().all(char::is_whitespace);
        if editor.compose.is_none() && !(typing && editor.typing) {
            if editor.undo.len() == UNDO_LIMIT {
                editor.undo.remove(0);
            }
            editor.undo.push((before, range.end));
        }
        editor.typing = typing;
        editor.redo.clear();
        self.state.mask_all();
        let caret = after.text.floor_char_boundary(after.inserted.end);
        self.apply(fonts, editor, after.text, caret);
        as_asked
    }

    fn apply(&self, fonts: &mut Fonts, editor: &mut Editor, text: String, caret: usize) {
        let caret = self.place_in(&text, caret);
        self.state.text.set(text);
        untracked(|| self.refresh(fonts, editor, None));
        self.place(editor, caret, caret);
    }

    fn place(&self, editor: &mut Editor, anchor: usize, focus: usize) {
        editor.selection = self.between(editor, anchor, focus);
    }

    fn between(&self, editor: &Editor, anchor: usize, focus: usize) -> Selection {
        let at = |i: usize| {
            let ends_line = editor.shown[..i].ends_with('\n');
            let affinity = if ends_line { Affinity::Downstream } else { Affinity::Upstream };
            Cursor::from_byte_index(&editor.view.layout, i, affinity)
        };
        Selection::new(at(anchor), at(focus))
    }

    fn leave_additions(&self, editor: &mut Editor, from: Option<usize>) {
        let [anchor, focus] =
            [editor.selection.anchor(), editor.selection.focus()].map(|cursor| cursor.index());
        let new_anchor = editor.shown.beside_additions(anchor, from);
        let new_focus = editor.shown.beside_additions(focus, from);
        if (new_anchor, new_focus) != (anchor, focus) {
            self.place(editor, new_anchor, new_focus);
        }
    }

    fn next_word(&self, editor: &Editor, right: bool, extend: bool) -> Selection {
        let (layout, s) = (&editor.view.layout, editor.selection);
        match words::step(&editor.shown, s.focus().index(), right) {
            Some(at) => self.between(editor, if extend { s.anchor().index() } else { at }, at),
            None if right => s.next_visual_word(layout, extend),
            None => s.previous_visual_word(layout, extend),
        }
    }

    fn selected(&self, editor: &Editor) -> Range<usize> {
        let range = editor.selection.text_range();
        let side = if range.is_empty() { Beside::Before } else { Beside::After };
        let start = editor.shown.own_place(range.start, side);
        start..editor.shown.own_place(range.end, Beside::Before).max(start)
    }

    pub(crate) fn enter(&self, fonts: &mut Fonts, text: &str) {
        self.edit(fonts, |fonts, editor| {
            let all = 0..self.state.text.peek_with(String::len);
            self.replace(fonts, editor, all, &self.clean(text));
        });
    }

    fn clean(&self, text: &str) -> String {
        let line_break = |c: char| c == '\n' || c == '\r';
        let clean: String = if self.single_line {
            text.chars().map(|c| if line_break(c) { ' ' } else { c }).collect()
        } else {
            text.replace("\r\n", "\n")
        };
        clean.chars().filter(|&c| c == '\n' || !c.is_control()).collect()
    }

    fn insert(&self, fonts: &mut Fonts, editor: &mut Editor, text: &str) {
        let clean = self.clean(text);
        if !clean.is_empty() {
            let range = self.selected(editor);
            self.replace(fonts, editor, range, &clean);
        }
    }

    fn delete(
        &self,
        fonts: &mut Fonts,
        editor: &mut Editor,
        reach: impl FnOnce(&Editor, &str, &dyn Fn(usize) -> usize) -> Range<usize>,
    ) {
        let range = if editor.selection.is_collapsed() {
            let own = |shown| editor.shown.own_place(shown, Beside::Before);
            reach(editor, &self.state.text.peek(), &own)
        } else {
            self.selected(editor)
        };
        if !range.is_empty() {
            self.replace(fonts, editor, range, "");
        }
    }

    pub(crate) fn key(&self, fonts: &mut Fonts, event: &KeyEvent) -> bool {
        let used = self.use_key(fonts, event);
        if used {
            self.state.tools.set(Tools::default());
        }
        used
    }

    fn use_key(&self, fonts: &mut Fonts, event: &KeyEvent) -> bool {
        let m = event.modifiers;
        let editable = !self.read_only;
        let copies = m.command() && matches!(event.key, Key::Char('a' | 'c'));
        if self.is_label && !m.shift && !copies {
            return false;
        }
        if m.command() && !m.alt {
            return self.shortcut(fonts, event, editable);
        }
        self.edit(fonts, |fonts, editor| {
            let layout = &editor.view.layout;
            let s = editor.selection;
            let extend = m.shift;
            let step = |right: bool| match right {
                _ if m.word() => self.next_word(editor, right, extend),
                true => s.next_visual(layout, extend),
                false => s.previous_visual(layout, extend),
            };
            let moved = match event.key {
                Key::Left => Some(step(false)),
                Key::Right => Some(step(true)),
                Key::Up if !self.single_line => Some(s.previous_line(layout, extend)),
                Key::Down if !self.single_line => Some(s.next_line(layout, extend)),
                Key::Home => Some(s.line_start(layout, extend)),
                Key::End => Some(s.line_end(layout, extend)),
                _ => None,
            };
            if let Some(selection) = moved {
                let from = s.focus().index();
                editor.selection = selection;
                self.leave_additions(editor, Some(from));
                editor.typing = false;
                return true;
            }
            match event.key {
                Key::Backspace if editable => self.backspace(fonts, editor, m.word()),
                Key::Delete if editable => self.delete_forward(fonts, editor, m.word()),
                Key::Enter if self.single_line => match (&self.on_submit, self.enter_key) {
                    (Some(on_submit), _) => on_submit(),
                    (None, EnterKey::Next) => move_focus(FocusMove::Next),
                    (None, _) => return false,
                },
                Key::Enter if editable => self.insert(fonts, editor, "\n"),
                Key::Tab | Key::Escape => return false,
                _ => match &event.text {
                    Some(text) if editable && !m.meta && !m.ctrl => {
                        self.insert(fonts, editor, text);
                    }
                    _ => return false,
                },
            }
            true
        })
    }

    fn backspace(&self, fonts: &mut Fonts, editor: &mut Editor, word: bool) {
        self.delete(fonts, editor, |editor, text, at| {
            let focus = editor.selection.focus();
            let end = at(focus.index());
            let reach = match focus.logical_clusters(&editor.view.layout)[0] {
                _ if word => at(words::step(&editor.shown, focus.index(), false)
                    .unwrap_or_else(|| focus.previous_logical_word(&editor.view.layout).index())),
                Some(c) if c.is_hard_line_break() || c.is_emoji() => at(c.text_range().start),
                _ => end,
            };
            let last = text[..end].char_indices().next_back().map_or(end, |(i, _)| i);
            reach.min(last)..end
        });
    }

    fn delete_forward(&self, fonts: &mut Fonts, editor: &mut Editor, word: bool) {
        self.delete(fonts, editor, |editor, text, at| {
            let focus = editor.selection.focus();
            let start = at(focus.index());
            let reach = match focus.logical_clusters(&editor.view.layout)[1] {
                _ if word => at(words::step(&editor.shown, focus.index(), true)
                    .unwrap_or_else(|| focus.next_logical_word(&editor.view.layout).index())),
                Some(cluster) => at(cluster.text_range().end),
                None => start,
            };
            let next = text[start..].chars().next().map_or(start, |c| start + c.len_utf8());
            start..reach.max(next)
        });
    }

    fn shortcut(&self, fonts: &mut Fonts, event: &KeyEvent, editable: bool) -> bool {
        self.edit(fonts, |fonts, editor| {
            let layout = &editor.view.layout;
            let extend = event.modifiers.shift;
            let s = editor.selection;
            match event.key {
                Key::Char('a') => self.place(editor, 0, editor.shown.len()),
                Key::Char('c') => self.copy(editor),
                Key::Char('x') => self.cut(fonts, editor),
                Key::Char('v') => self.paste(fonts, editor),
                Key::Char('z') if editable => self.history(fonts, editor, extend),
                Key::Char('y') if editable => self.history(fonts, editor, true),
                Key::Left if cfg!(target_vendor = "apple") => {
                    editor.selection = s.line_start(layout, extend);
                }
                Key::Right if cfg!(target_vendor = "apple") => {
                    editor.selection = s.line_end(layout, extend);
                }
                Key::Left => editor.selection = self.next_word(editor, false, extend),
                Key::Right => editor.selection = self.next_word(editor, true, extend),
                Key::Home | Key::Up => {
                    let anchor = if extend { s.anchor().index() } else { 0 };
                    self.place(editor, anchor, 0);
                }
                Key::End | Key::Down => {
                    let end = editor.shown.len();
                    let anchor = if extend { s.anchor().index() } else { end };
                    self.place(editor, anchor, end);
                }
                Key::Backspace if editable => self.backspace(fonts, editor, true),
                Key::Delete if editable => self.delete_forward(fonts, editor, true),
                _ => return false,
            }
            self.leave_additions(editor, Some(s.focus().index()));
            true
        })
    }

    fn copy(&self, editor: &Editor) {
        let range = editor.selection.text_range();
        if !range.is_empty() && self.mask.is_none() {
            copy_text(&editor.shown[range].replace(OBJECT, ""));
        }
    }

    fn cut(&self, fonts: &mut Fonts, editor: &mut Editor) {
        self.copy(editor);
        let range = self.selected(editor);
        if !range.is_empty() && self.mask.is_none() && !self.read_only {
            self.replace(fonts, editor, range, "");
        }
    }

    fn paste(&self, fonts: &mut Fonts, editor: &mut Editor) {
        if !self.read_only
            && let Some(text) = paste_text()
        {
            self.insert(fonts, editor, &text);
        }
    }

    fn history(&self, fonts: &mut Fonts, editor: &mut Editor, forward: bool) {
        let step = if forward { editor.redo.pop() } else { editor.undo.pop() };
        let Some((text, caret)) = step else { return };
        let caret_now = editor.shown.own_place(editor.selection.focus().index(), Beside::Before);
        let current = (self.state.text.peek(), caret_now);
        if forward {
            editor.undo.push(current);
        } else {
            editor.redo.push(current);
        }
        editor.typing = false;
        editor.compose = None;
        self.apply(fonts, editor, text, caret);
    }

    pub(crate) fn editing(&self) -> Editing {
        let editor = self.state.editor();
        let editor = editor.borrow();
        let text = self.state.text.peek();
        let at = |cursor: Cursor| {
            text.floor_char_boundary(editor.shown.own_place(cursor.index(), Beside::Before))
        };
        let content = TextContent {
            selection: (at(editor.selection.anchor()), at(editor.selection.focus())),
            compose: editor.composed().map(|range| (range.start, range.end)),
            text: text.clone(),
        };
        let Self { keyboard, enter_key, single_line, mask, .. } = *self;
        Editing { content, keyboard, enter_key, single_line, secret: mask.is_some() }
    }

    pub(crate) fn ime(&self, fonts: &mut Fonts, event: ImeEvent) {
        if self.read_only {
            return;
        }
        let compose = |range: Option<Range<usize>>| {
            range.map(|range| Composition { range, text: self.state.text.peek() })
        };
        self.edit(fonts, |fonts, editor| match event {
            ImeEvent::Edit(content) => {
                let at = |i| content.text.floor_char_boundary(i);
                let composed = content.compose.map(|(from, to)| at(from)..at(to));
                let composed = composed.filter(|range| !range.is_empty());
                let old = self.state.text.peek();
                if let Some((range, new)) = difference(&old, &content.text) {
                    if editor.compose.is_some() {
                        editor.compose = compose(composed.clone());
                    }
                    let is_typed = range.is_empty() && new.chars().count() == 1;
                    let at = range.start;
                    if !self.replace(fonts, editor, range, new) {
                        editor.compose = None;
                        return;
                    }
                    let reveals = untracked(Preferences::current).reveals_typing;
                    if self.mask.is_some() && is_typed && reveals {
                        self.state.unmasked.set(Some(at));
                    }
                }
                editor.compose = compose(composed);
                editor.hide_caret = false;
                untracked(|| self.refresh(fonts, editor, None));
                let shown = |i| editor.shown.place_of(content.text.floor_char_boundary(i));
                let (anchor, focus) = content.selection;
                self.place(editor, shown(anchor), shown(focus));
            }
            ImeEvent::Commit(text) => {
                if let Some(range) = editor.composed() {
                    self.replace(fonts, editor, range.clone(), "");
                    editor.compose = None;
                    self.place_text(editor, range.start);
                }
                editor.hide_caret = false;
                self.insert(fonts, editor, &text);
            }
            ImeEvent::Preedit(text, cursor) => {
                let range = match editor.composed() {
                    Some(range) => range,
                    None if text.is_empty() => return,
                    None => {
                        let range = self.selected(editor);
                        if !range.is_empty() && !self.replace(fonts, editor, range.clone(), "") {
                            return;
                        }
                        range.start..range.start
                    }
                };
                let start = range.start;
                editor.compose = compose(Some(range.clone()));
                if !self.replace(fonts, editor, range, &text) {
                    editor.compose = None;
                    return;
                }
                editor.compose = compose((!text.is_empty()).then(|| start..start + text.len()));
                editor.hide_caret = !text.is_empty() && cursor.is_none();
                untracked(|| self.refresh(fonts, editor, None));
                if let Some((from, to)) = cursor {
                    let at = |i: usize| editor.shown.place_of(start + i);
                    let (from, to) = (at(from), at(to));
                    self.place(editor, from, to);
                }
            }
        });
    }

    fn place_text(&self, editor: &mut Editor, index: usize) {
        let at = editor.shown.place_of(index);
        self.place(editor, at, at);
    }

    pub(crate) fn pointer_down(&self, fonts: &mut Fonts, p: Point, clicks: u32, extend: bool) {
        self.edit(fonts, |_, editor| {
            let (p, layout) = (p - self.origin(editor), &editor.view.layout);
            editor.typing = false;
            editor.first_word = None;
            editor.selection = match clicks {
                _ if extend => editor.selection.shift_click_extension(layout, p.x, p.y),
                1 => Selection::from_point(layout, p.x, p.y),
                2 => {
                    let word = word_at(editor, p);
                    editor.first_word = Some(word.clone());
                    self.between(editor, word.start, word.end)
                }
                _ => Selection::line_from_point(layout, p.x, p.y),
            };
            self.leave_additions(editor, None);
        });
    }

    pub(crate) fn pointer_drag(&self, fonts: &mut Fonts, p: Point) {
        self.edit(fonts, |_, editor| {
            let p = p - self.origin(editor);
            editor.selection = match &editor.first_word {
                Some(first) => match word_at(editor, p) {
                    word if word.start < first.start => self.between(editor, first.end, word.start),
                    word => self.between(editor, first.start, word.end.max(first.end)),
                },
                None => editor.selection.extend_to_point(&editor.view.layout, p.x, p.y),
            };
            self.leave_additions(editor, None);
        });
    }

    fn change_tools(&self, f: impl FnOnce(&mut Tools)) {
        let mut tools = self.state.tools.peek();
        f(&mut tools);
        self.state.tools.set(tools);
    }

    fn put_tools_away(&self) {
        self.change_tools(|tools| (tools.caret, tools.menu) = (false, None));
    }

    pub(crate) fn lose_focus(&self) {
        self.state.tools.set(Tools::default());
        self.state.mask_all();
    }

    pub(crate) fn has_selection(&self) -> bool {
        self.state.revision.get();
        let editor = self.state.editor();
        let editor = editor.borrow();
        match &editor.select {
            Some(range) => !range.is_empty(),
            None => !editor.selection.is_collapsed(),
        }
    }

    pub(crate) fn is_all_selected(&self) -> bool {
        self.state.revision.get();
        let editor = self.state.editor();
        let editor = editor.borrow();
        editor.selection.text_range() == (0..editor.shown.len())
    }

    pub(crate) fn selection_bounds(&self) -> Rect {
        let editor = self.editor();
        let editor = editor.borrow();
        let mut bounds: Option<Rect> = None;
        editor.selection.geometry_with(&editor.view.layout, |r, _| {
            let [x0, y0, x1, y1] = [r.x0, r.y0, r.x1, r.y1].map(|v| v as f32);
            let line = Rect::new(x0, y0, x1, y1);
            bounds = Some(bounds.map_or(line, |bounds| bounds.union(&line)));
        });
        match bounds {
            Some(bounds) => bounds.translate(self.origin(&editor)),
            None => self.caret(&editor),
        }
    }

    pub(crate) fn tip(&self, end: End) -> (Point, Side) {
        self.tip_in(&self.editor().borrow(), end)
    }

    fn tip_in(&self, editor: &Editor, end: End) -> (Point, Side) {
        let range = editor.selection.text_range();
        let cursor = match end {
            End::Caret => {
                let caret = self.caret(editor);
                return (Point::new(caret.center().x, caret.y1), Side::Middle);
            }
            End::Anchor => editor.selection.anchor(),
            End::Focus => editor.selection.focus(),
        };
        let first = cursor.index() == range.start;
        let affinity = if first { Affinity::Downstream } else { Affinity::Upstream };
        let cursor = Cursor::from_byte_index(&editor.view.layout, cursor.index(), affinity);
        let [before, after] = cursor.logical_clusters(&editor.view.layout);
        let rtl = if first { after } else { before }.is_some_and(|cluster| cluster.is_rtl());
        let line = cursor.geometry(&editor.view.layout, 0.0);
        let tip = Point::new(line.x0 as f32, line.y1 as f32) + self.origin(editor);
        (tip, if first == rtl { Side::Right } else { Side::Left })
    }

    pub(crate) fn touch(&self, fonts: &mut Fonts, p: Point, clicks: u32) {
        let on_text = {
            let editor = self.editor();
            let editor = editor.borrow();
            let p = p - self.origin(&editor);
            Cluster::from_point_exact(&editor.view.layout, p.x, p.y).is_some()
        };
        let clicks = if on_text { clicks } else { 1 };
        self.pointer_down(fonts, p, clicks, false);
        let caret = !self.state.is_empty();
        self.change_tools(|tools| *tools = Tools { touch: true, caret, busy: None, menu: None });
    }

    pub(crate) fn hold(&self) {
        self.change_tools(|tools| tools.busy = Some(Busy::Text));
    }

    pub(crate) fn release(&self) {
        let menu =
            if untracked(|| self.has_selection()) { MenuAt::Selection } else { MenuAt::Caret };
        self.change_tools(|tools| {
            if tools.busy.take().is_some() {
                tools.menu = Some(menu);
            }
        });
    }

    pub(crate) fn mouse_down(&self, fonts: &mut Fonts, p: Point, clicks: u32, extend: bool) {
        self.pointer_down(fonts, p, clicks, extend);
        self.state.tools.set(Tools::default());
    }

    pub(crate) fn open_menu(&self, fonts: &mut Fonts, p: Point) {
        let mut hit = false;
        {
            let editor = self.editor();
            let editor = editor.borrow();
            let p = p - self.origin(&editor);
            editor.selection.geometry_with(&editor.view.layout, |r, _| {
                let [x0, y0, x1, y1] = [r.x0, r.y0, r.x1, r.y1].map(|v| v as f32);
                hit |= Rect::new(x0, y0, x1, y1).contains(p);
            });
        }
        if !hit {
            self.pointer_down(fonts, p, 1, false);
        }
        self.state.tools.set(Tools { menu: Some(MenuAt::Pointer(p)), ..Tools::default() });
    }

    pub(crate) fn run(&self, fonts: &mut Fonts, command: Command) {
        match command {
            Command::Cut => self.edit(fonts, |fonts, editor| self.cut(fonts, editor)),
            Command::Copy => {
                self.copy(&self.state.editor().borrow());
                if self.state.tools.peek().touch {
                    self.edit(fonts, |_, editor| {
                        let end = editor.selection.text_range().end;
                        self.place(editor, end, end);
                    });
                }
            }
            Command::Paste => self.edit(fonts, |fonts, editor| self.paste(fonts, editor)),
            Command::SelectAll => {
                self.edit(fonts, |_, editor| self.place(editor, 0, editor.shown.len()));
                self.change_tools(|tools| {
                    tools.menu = tools.touch.then_some(MenuAt::Selection);
                });
                return;
            }
            Command::ToggleMenu => {
                self.change_tools(|tools| {
                    tools.menu = if tools.menu.is_none() { Some(MenuAt::Caret) } else { None };
                });
                return;
            }
            Command::Grab(end) => return self.grab(fonts, end),
            Command::Pull(by) => return self.pull(fonts, by),
            Command::Release => {
                self.state.editor().borrow_mut().grip = None;
                self.change_tools(|tools| tools.busy = None);
                return;
            }
        }
        self.close_menu();
    }

    pub(crate) fn close_menu(&self) {
        self.change_tools(|tools| tools.menu = None);
    }

    fn grab(&self, fonts: &mut Fonts, end: End) {
        self.edit(fonts, |_, editor| {
            let (tip, _) = self.tip_in(editor, end);
            if end == End::Anchor {
                let selection = editor.selection;
                editor.selection = Selection::new(selection.focus(), selection.anchor());
            }
            let at = tip - Point::new(0.0, 1.0);
            editor.grip = Some(Grip { at, index: editor.selection.focus().index() });
        });
        self.change_tools(|tools| tools.busy = Some(Busy::Handle));
    }

    fn pull(&self, fonts: &mut Fonts, by: Point) {
        self.edit(fonts, |_, editor| {
            let Some(mut grip) = editor.grip else { return };
            grip.at += by;
            let p = grip.at - self.origin(editor);
            let cursor = Cursor::from_point(&editor.view.layout, p.x, p.y);
            if editor.selection.is_collapsed() {
                editor.selection = cursor.into();
            } else {
                let anchor = editor.selection.anchor().index();
                let focus = reach(editor, grip.index, cursor.index());
                if focus != anchor {
                    self.place(editor, anchor, focus);
                }
            }
            self.leave_additions(editor, None);
            editor.grip = Some(Grip { index: cursor.index(), ..grip });
        });
    }
}

fn reach(editor: &Editor, from: usize, to: usize) -> usize {
    let layout = &editor.view.layout;
    let (anchor, focus) = (editor.selection.anchor().index(), editor.selection.focus().index());
    if from == to {
        return focus;
    }
    let line =
        |i| Cursor::from_byte_index(layout, i, Affinity::Downstream).geometry(layout, 0.0).y0;
    if line(from) == line(to) {
        let grows = if to < anchor { to < from } else { to > from };
        let (start, end) = word(editor, focus);
        if !grows || (focus != start && focus != end) {
            return to;
        }
    }
    let (start, end) = word(editor, to);
    if editor.shown[start..end].trim().is_empty() {
        return to;
    }
    if end == anchor || (to < anchor && start != anchor) { start } else { end }
}

fn word_at(editor: &Editor, p: Point) -> Range<usize> {
    let word = Selection::word_from_point(&editor.view.layout, p.x, p.y).text_range();
    words::around(&editor.shown, word.start).unwrap_or(word)
}

fn word(editor: &Editor, index: usize) -> (usize, usize) {
    if let Some(word) = words::around(&editor.shown, index) {
        return (word.start, word.end);
    }
    let cursor = Cursor::from_byte_index(&editor.view.layout, index, Affinity::Downstream);
    let [before, after] = cursor.logical_clusters(&editor.view.layout);
    let Some(mut cluster) = after.or(before) else { return (index, index) };
    if !cluster.is_word_boundary()
        && let Some(start) = cluster.previous_logical_word()
    {
        cluster = start;
    }
    let end =
        cluster.next_logical_word().map_or(editor.shown.len(), |next| next.text_range().start);
    (cluster.text_range().start, end)
}

fn difference<'a>(old: &str, new: &'a str) -> Option<(Range<usize>, &'a str)> {
    if old == new {
        return None;
    }
    let same = |a: &mut dyn Iterator<Item = char>, b: &mut dyn Iterator<Item = char>| {
        a.zip(b).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum::<usize>()
    };
    let start = same(&mut old.chars(), &mut new.chars());
    let end = same(&mut old[start..].chars().rev(), &mut new[start..].chars().rev());
    Some((start..old.len() - end, &new[start..new.len() - end]))
}
