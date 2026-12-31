use std::ops::Range;
use std::sync::OnceLock;

use parley_data::Properties;

/// A function that returns the indices in bytes at which the words of a text begin.
pub type FindWords = fn(&str) -> Vec<usize>;

static FIND: OnceLock<FindWords> = OnceLock::new();

pub(crate) fn split_with(find: FindWords) {
    _ = FIND.set(find);
}

pub(crate) fn line_starts(text: &str) -> Vec<Range<usize>> {
    FIND.get().map_or_else(Vec::new, |find| line_starts_with(*find, text))
}

pub(crate) fn around(text: &str, index: usize) -> Option<Range<usize>> {
    around_with(*FIND.get()?, text, index)
}

pub(crate) fn step(text: &str, index: usize, forward: bool) -> Option<usize> {
    let word = if forward {
        around(text, index)?
    } else {
        around(text, text[..index].char_indices().next_back()?.0)?
    };
    Some(if forward { word.end } else { word.start })
}

fn line_starts_with(find: FindWords, text: &str) -> Vec<Range<usize>> {
    if !text.chars().any(joins_lines) {
        return Vec::new();
    }
    let starts = find(text).into_iter().filter_map(|at| {
        let next = text.get(at..)?.chars().next().filter(|c| joins_lines(*c))?;
        let last = text[..at].chars().next_back().filter(|c| joins_lines(*c));
        last.map(|_| at..at + next.len_utf8())
    });
    starts.collect()
}

fn around_with(find: FindWords, text: &str, index: usize) -> Option<Range<usize>> {
    text.get(index..)?.chars().next().filter(|c| has_no_spaces(*c))?;
    let before = text[..index].char_indices().rev().take_while(|(_, c)| has_no_spaces(*c));
    let start = before.last().map_or(index, |(i, _)| i);
    let rest = text[index..].find(|c| !has_no_spaces(c));
    let end = rest.map_or(text.len(), |len| index + len);
    let places = find(&text[start..end]);
    let last = places.iter().map(|at| start + at).filter(|at| *at <= index).max();
    let next = places.iter().map(|at| start + at).find(|at| *at > index);
    Some(last.unwrap_or(start)..next.unwrap_or(end))
}

fn has_no_spaces(c: char) -> bool {
    c >= FIRST && Properties::get(c).needs_dictionary_word_break()
}

fn joins_lines(c: char) -> bool {
    matches!(c, FIRST..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}'
        | '\u{a9e0}'..='\u{a9ff}' | '\u{aa60}'..='\u{aa7f}')
        && has_no_spaces(c)
}

const FIRST: char = '\u{e00}';
