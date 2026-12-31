#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

#[allow(clippy::invisible_characters)]
mod generated;

use std::fmt::Display;
use std::sync::{Mutex, PoisonError};

pub use generated::*;

const ZEROS: [u32; 19] = [
    0x30, 0x660, 0x6f0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xe50,
    0xed0, 0xf20, 0x1040, 0x17e0, 0x1810, 0xff10,
];

/// A language with its texts, dates and digits.
///
/// Every language is a constant, such as [`FA`]. Only those that a program mentions become a part
/// of it, unless it calls [`find`](Self::find), [`system`](Self::system) or [`all`](Self::all).
///
/// # Examples
///
/// ```
/// use material3_locale::{EN, FA, Label, Locale};
///
/// assert_eq!(EN.label(Label::Cancel), "Cancel");
/// assert_eq!(FA.number(2026), "۲۰۲۶");
/// assert_eq!(Locale::find("fr_BE.UTF-8").map(|locale| locale.tag), Some("fr"));
/// ```
#[derive(Debug)]
pub struct Locale {
    /// The tag of the language as defined in BCP 47, such as `pt-PT`.
    pub tag: &'static str,
    /// Whether the language is written from right to left.
    pub rtl: bool,
    /// The digits from 0 to 9.
    pub digits: [char; 10],
    /// The day on which a week begins. Sunday is 0.
    pub first_weekday: u8,
    /// Whether a day has 24 hours, instead of twice 12.
    pub hour_24: bool,
    /// The names of the months as they stand alone.
    pub months: [&'static str; 12],
    /// The names of the months as a part of a date.
    pub months_in_date: [&'static str; 12],
    /// The short names of the months as a part of a date.
    pub months_short: [&'static str; 12],
    /// The names of the days, beginning with Sunday.
    pub weekdays: [&'static str; 7],
    /// The short names of the days, beginning with Sunday.
    pub weekdays_short: [&'static str; 7],
    /// The names of the days in one letter, beginning with Sunday.
    pub weekdays_narrow: [&'static str; 7],
    /// The words for the hours before and after noon.
    pub day_periods: [&'static str; 2],
    /// Whether a month begins with a capital letter if it is a title.
    pub capital_titles: bool,
    /// The formats of dates.
    pub patterns: Patterns,
    labels: [&'static str; LABELS],
}

/// The formats of dates, in the pattern language of Unicode.
///
/// `y` is the year, `M` the month, `d` the day, and `E` the day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patterns {
    /// A month and its year.
    pub month: &'static str,
    /// A date with a short month and the year.
    pub date: &'static str,
    /// A date with a short month, but without the year.
    pub date_in_year: &'static str,
    /// A date with the day of the week.
    pub full: &'static str,
    /// A date of numbers, with 2 digits for the day and the month.
    pub numeric: &'static str,
}

struct Lines(&'static str);

impl Lines {
    const fn next(&mut self) -> &'static str {
        let mut end = 0;
        while self.0.as_bytes()[end] != b'\n' {
            end += 1;
        }
        let (line, rest) = self.0.split_at(end);
        self.0 = rest.split_at(1).1;
        line
    }

    const fn several<const N: usize>(&mut self) -> [&'static str; N] {
        let mut lines = [""; N];
        let mut i = 0;
        while i < N {
            lines[i] = self.next();
            i += 1;
        }
        lines
    }

    const fn number(&mut self) -> u32 {
        let (digits, mut number, mut i) = (self.next().as_bytes(), 0, 0);
        while i < digits.len() {
            number = number * 10 + (digits[i] - b'0') as u32;
            i += 1;
        }
        number
    }

    const fn digits(&mut self) -> [char; 10] {
        let (zero, mut digits, mut i) = (self.number(), ['0'; 10], 0);
        while i < 10 {
            digits[i] = char::from_u32(zero + i as u32).expect("a digit");
            i += 1;
        }
        digits
    }
}

impl Locale {
    const fn read(texts: &'static str) -> Self {
        let mut lines = Lines(texts);
        Self {
            tag: lines.next(),
            rtl: lines.number() == 1,
            digits: lines.digits(),
            first_weekday: lines.number() as u8,
            hour_24: lines.number() == 1,
            months: lines.several(),
            months_in_date: lines.several(),
            months_short: lines.several(),
            weekdays: lines.several(),
            weekdays_short: lines.several(),
            weekdays_narrow: lines.several(),
            day_periods: lines.several(),
            capital_titles: lines.number() == 1,
            patterns: Patterns {
                month: lines.next(),
                date: lines.next(),
                date_in_year: lines.next(),
                full: lines.next(),
                numeric: lines.next(),
            },
            labels: lines.several(),
        }
    }

    fn get(tag: &str) -> Option<&'static Self> {
        static KNOWN: Mutex<Vec<&Locale>> = Mutex::new(Vec::new());
        if tag.eq_ignore_ascii_case(EN.tag) {
            return Some(&EN);
        }
        let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = known.iter().find(|locale| locale.tag.eq_ignore_ascii_case(tag)) {
            return Some(found);
        }
        let (_, texts) = LANGUAGES.iter().find(|(known, _)| known.eq_ignore_ascii_case(tag))?;
        let new = Box::leak(Box::new(Self::read(texts)));
        known.push(new);
        Some(new)
    }

    /// Returns all languages.
    pub fn all() -> impl Iterator<Item = &'static Self> {
        LANGUAGES.iter().filter_map(|(tag, _)| Self::get(tag))
    }

    /// Returns the language with other digits, for example Persian with those of English.
    pub const fn with_digits(&self, digits: [char; 10]) -> Self {
        Self { digits, ..*self }
    }

    /// Returns a text of a component.
    pub const fn label(&self, label: Label) -> &'static str {
        self.labels[label as usize]
    }

    /// Returns a text of a component with `values` in the places `%1$s`, `%2$d` and so on.
    pub fn format(&self, label: Label, values: &[&dyn Display]) -> String {
        let mut text = self.label(label).to_owned();
        for (i, value) in values.iter().enumerate() {
            for kind in ['s', 'd'] {
                let gap = format!("%{}${kind}", i + 1);
                if text.contains(&gap) {
                    text = text.replace(&gap, &value.to_string());
                }
            }
        }
        text.replace("%%", "%")
    }

    /// Writes a number with the digits of the language.
    pub fn number(&self, number: impl Display) -> String {
        let digit = |c: char| Self::digit(c).map_or(c, |digit| self.digits[digit as usize]);
        number.to_string().chars().map(digit).collect()
    }

    /// Returns the value of a digit in any of the known writing systems, or `None` if `c` is not a
    /// digit.
    pub fn digit(c: char) -> Option<u32> {
        let after = |zero: u32| (c as u32).checked_sub(zero).filter(|digit| *digit < 10);
        ZEROS.into_iter().find_map(after)
    }

    /// Finds the language for a tag such as `pt-BR` or a name such as `pt_BR.UTF-8`.
    ///
    /// Without an exact match, the same language of another region counts. Returns `None` if the
    /// language is not known.
    pub fn find(tag: &str) -> Option<&'static Self> {
        let plain = tag.split(['.', '@']).next().unwrap_or("").replace('_', "-");
        let mut parts: Vec<String> = plain.split('-').map(str::to_lowercase).collect();
        let is = |part: &str| parts.iter().skip(1).any(|p| p == part);
        let known = match parts[0].as_str() {
            "zh" if is("hk") || is("mo") => "zh-hant-hk",
            "zh" if is("tw") || is("hant") => "zh-hant",
            "zh" => "zh",
            "sr" if is("latn") || tag.ends_with("@latin") => "sr-latn",
            "es" if parts.len() > 1 && !is("es") => "es-us",
            "nb" | "nn" => "no",
            "iw" => "he",
            "in" => "id",
            "tl" => "fil",
            _ => "",
        };
        if !known.is_empty() {
            parts = known.split('-').map(str::to_owned).collect();
        }
        while !parts.is_empty() {
            if let Some(found) = Self::get(&parts.join("-")) {
                return Some(found);
            }
            parts.pop();
        }
        None
    }

    /// Returns the language of the system, or English if it is not known.
    ///
    /// On Android this is always English, since programs cannot read the language in this way there.
    pub fn system() -> &'static Self {
        #[cfg(any(windows, target_vendor = "apple"))]
        if let Some(found) = sys_locale::get_locales().find_map(|tag| Self::find(&tag)) {
            return found;
        }
        let variables = ["LC_ALL", "LC_MESSAGES", "LANG"];
        let set = |name: &&str| std::env::var(name).ok().filter(|value| !value.is_empty());
        variables.iter().find_map(set).and_then(|tag| Self::find(&tag)).unwrap_or(&EN)
    }
}

impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        self.tag == other.tag
    }
}

impl Eq for Locale {}
