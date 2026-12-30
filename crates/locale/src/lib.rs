#![doc = include_str!("../README.md")]

#[allow(clippy::invisible_characters)]
mod generated;

use std::fmt::Display;
use std::sync::{Mutex, PoisonError};

pub use generated::*;

const ZEROS: [u32; 19] = [
    0x30, 0x660, 0x6f0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xe50,
    0xed0, 0xf20, 0x1040, 0x17e0, 0x1810, 0xff10,
];

#[derive(Debug)]
pub struct Locale {
    pub tag: &'static str,
    pub rtl: bool,
    pub digits: [char; 10],
    pub first_weekday: u8,
    pub hour_24: bool,
    pub months: [&'static str; 12],
    pub months_in_date: [&'static str; 12],
    pub months_short: [&'static str; 12],
    pub weekdays: [&'static str; 7],
    pub weekdays_short: [&'static str; 7],
    pub weekdays_narrow: [&'static str; 7],
    pub day_periods: [&'static str; 2],
    pub capital_titles: bool,
    pub patterns: Patterns,
    labels: [&'static str; LABELS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patterns {
    pub month: &'static str,
    pub date: &'static str,
    pub date_in_year: &'static str,
    pub full: &'static str,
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

    pub fn all() -> impl Iterator<Item = &'static Self> {
        LANGUAGES.iter().filter_map(|(tag, _)| Self::get(tag))
    }

    pub const fn with_digits(&self, digits: [char; 10]) -> Self {
        Self { digits, ..*self }
    }

    pub const fn label(&self, label: Label) -> &'static str {
        self.labels[label as usize]
    }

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

    pub fn number(&self, number: impl Display) -> String {
        let digit = |c: char| Self::digit(c).map_or(c, |digit| self.digits[digit as usize]);
        number.to_string().chars().map(digit).collect()
    }

    pub fn digit(c: char) -> Option<u32> {
        let after = |zero: u32| (c as u32).checked_sub(zero).filter(|digit| *digit < 10);
        ZEROS.into_iter().find_map(after)
    }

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
