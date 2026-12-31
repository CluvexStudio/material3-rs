use std::cmp::Ordering;
use std::ops::{Deref, Range};

use crate::text::SpanStyle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    at: usize,
    old: usize,
    new: usize,
    side: Side,
}

impl Change {
    fn forth(&self, place: usize, side: Side) -> usize {
        moved(place, self.at, self.old, self.new, side)
    }

    fn back(&self, place: usize, side: Side) -> usize {
        moved(place, self.at, self.new, self.old, side)
    }
}

fn moved(place: usize, at: usize, from: usize, to: usize, side: Side) -> usize {
    if place < at || place == at && from > 0 {
        place
    } else if place > at && place >= at + from {
        place - from + to
    } else {
        at + if side == Side::After { to } else { 0 }
    }
}

/// A text while it is prepared for being shown, for
/// [`TextInput::display`](crate::TextInput::display).
///
/// It can be read like a `str`. Changes affect only what is visible, and the cursor skips what has
/// been added. All indices are in bytes and refer to the text as changed so far.
#[doc(alias = "TextFieldBuffer")]
#[doc(alias = "TransformedText")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownText {
    text: String,
    changes: Vec<Change>,
    spans: Vec<(Range<usize>, SpanStyle)>,
}

impl ShownText {
    pub(crate) fn new(text: &str) -> Self {
        Self { text: text.to_owned(), ..Self::default() }
    }

    pub(crate) fn masked(text: &str, mask: char, unmasked: Option<usize>) -> Self {
        let mut shown = Self::new(text);
        for (at, c) in text.char_indices().rev().filter(|(at, _)| Some(*at) != unmasked) {
            shown.replace(at..at + c.len_utf8(), mask.encode_utf8(&mut [0; 4]));
        }
        shown
    }

    pub(crate) fn patterned(text: &str, pattern: &str) -> Self {
        let mut shown = Self::new(text);
        let mut at = 0;
        for c in pattern.chars().filter(|_| !text.is_empty()) {
            if c != '#' {
                shown.change(at..at, c.encode_utf8(&mut [0; 4]), Side::After);
                at += c.len_utf8();
            } else if let Some(own) = shown.text[at..].chars().next() {
                at += own.len_utf8();
            } else {
                break;
            }
        }
        shown
    }

    /// Adds a text at an index.
    pub fn insert(&mut self, at: usize, text: &str) {
        self.replace(at..at, text);
    }

    /// Adds a text at the end.
    pub fn push_str(&mut self, text: &str) {
        let end = self.text.len();
        self.change(end..end, text, Side::Before);
    }

    /// Replaces a range with another text.
    pub fn replace(&mut self, range: Range<usize>, with: &str) {
        let place = |at: usize| self.text.floor_char_boundary(at);
        let range = place(range.start)..place(range.end.max(range.start));
        let side = if range == (0..0) { Side::After } else { Side::Before };
        self.change(range, with, side);
    }

    /// Sets the style of a range.
    #[doc(alias = "addStyle")]
    pub fn style(&mut self, range: Range<usize>, style: SpanStyle) {
        self.spans.push((range, style));
    }

    fn change(&mut self, range: Range<usize>, with: &str, side: Side) {
        let change = Change { at: range.start, old: range.len(), new: with.len(), side };
        for (span, _) in &mut self.spans {
            let ends = [(span.start, Side::After), (span.end, Side::Before)];
            let [start, end] = ends.map(|(place, side)| change.forth(place, side));
            *span = start..end.max(start);
        }
        self.text.replace_range(range, with);
        if change.old != change.new || change.old > 1 {
            self.changes.push(change);
        }
    }

    pub(crate) fn spans(&self) -> &[(Range<usize>, SpanStyle)] {
        &self.spans
    }

    pub(crate) fn place_of(&self, own: usize) -> usize {
        let place = self.changes.iter().fold(own, |place, c| c.forth(place, c.side));
        self.text.floor_char_boundary(place)
    }

    pub(crate) fn own_place(&self, shown: usize, side: Side) -> usize {
        self.changes.iter().rev().fold(shown, |place, change| change.back(place, side))
    }

    pub(crate) fn beside_additions(&self, place: usize, from: Option<usize>) -> usize {
        let [low, high] = [Side::Before, Side::After].map(|side| {
            let own = self.own_place(place, side);
            self.changes.iter().fold(own, |place, change| change.forth(place, side))
        });
        if place <= low || place >= high {
            return place;
        }
        match from.map_or(Ordering::Equal, |from| place.cmp(&from)) {
            Ordering::Less => low,
            Ordering::Greater => high,
            Ordering::Equal if place - low < high - place => low,
            Ordering::Equal => high,
        }
    }
}

impl Deref for ShownText {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}
