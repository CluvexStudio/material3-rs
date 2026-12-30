use std::ops::Range;

use material3::prelude::*;
use material3::{Family, copy_text};

use crate::style::Style;

const GROUND: Color = Color::rgb(0x1b1628);
const KEYWORDS: [&str; 16] = [
    "as", "async", "await", "const", "else", "false", "fn", "for", "if", "in",
    "let", "match", "move", "mut", "return", "true",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Keyword,
    Text,
    Number,
    Type,
    Call,
}

pub fn body(source: &str, name: &str) -> String {
    let start = format!("pub fn {name}(");
    let function = source.find(&start).map(|at| &source[at..]);
    let lines = function.unwrap_or_default().lines().skip(1);
    let lines = lines.take_while(|line| *line != "}");
    let lines: Vec<_> =
        lines.map(|line| line.strip_prefix("    ").unwrap_or(line)).collect();
    lines.join("\n")
}

fn kinds(code: &str) -> Vec<(Range<usize>, Kind)> {
    let bytes = code.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let (mut kinds, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        let start = at;
        match bytes[at] {
            b'"' => {
                at += 1;
                while bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
                kinds.push((start..at, Kind::Text));
            }
            b if is_word(b) => {
                let is_number = b.is_ascii_digit();
                let is_part = |at: usize| {
                    let next = bytes.get(at + 1);
                    let has_digit = next.is_some_and(u8::is_ascii_digit);
                    is_word(bytes[at])
                        || is_number && bytes[at] == b'.' && has_digit
                };
                while at < bytes.len() && is_part(at) {
                    at += 1;
                }
                let kind = if is_number {
                    Kind::Number
                } else if KEYWORDS.contains(&&code[start..at]) {
                    Kind::Keyword
                } else if b.is_ascii_uppercase() {
                    Kind::Type
                } else if matches!(bytes.get(at), Some(b'(' | b'!')) {
                    Kind::Call
                } else {
                    continue;
                };
                kinds.push((start..at, kind));
            }
            _ => at += 1,
        }
    }
    kinds
}

#[track_caller]
pub fn show(ui: &mut Ui<'_>, code: &str) {
    ui.component(|ui| {
        let style = Style::of(ui);
        let ink = Color::rgb(0xece8f4);
        let color = |kind| match kind {
            Kind::Keyword => Color::rgb(0xff9ecb),
            Kind::Text => Color::rgb(0xc6f24d),
            Kind::Number => Color::rgb(0xffbe8c),
            Kind::Type => Color::rgb(0x9adcff),
            Kind::Call => Color::rgb(0xc9b9ff),
        };
        let font = TextStyle {
            family: Family::Monospace,
            size: 12.5,
            line_height: Some(19.0),
            tracking: 0.0,
            ..TextStyle::default()
        };
        let mut text = Text::new(code).style(font).color(ink).no_wrap();
        for (range, kind) in kinds(code) {
            let color = Some(color(kind));
            text =
                text.span(range, SpanStyle { color, ..SpanStyle::default() });
        }
        let scroll = ui.scroll_state();
        let copied = code.to_owned();
        let messages = ui.snackbars();
        let copy = move || {
            copy_text(&copied);
            messages.show("Copied");
        };
        let surface = Surface::new().color(GROUND).content_color(ink);
        let surface = surface.modifier(Modifier::new().fill_width());
        surface.shape(style.row(0, 1)).show(ui, |ui| {
            Column::new().show(ui, |ui| {
                let edges = Insets::new(18.0, 4.0, 6.0, 0.0);
                let head = Row::new().fill_width().padding(edges);
                head.align(Cross::CENTER).show(ui, |ui| {
                    Text::new("Rust")
                        .style(TypeKey::LabelMedium)
                        .color(ink.fade(0.6))
                        .modifier(Modifier::new().weight(1.0))
                        .show(ui);
                    IconButton::standard(icons::CONTENT_COPY, "Copy the code")
                        .size(ButtonSize::ExtraSmall)
                        .on_click(copy)
                        .show(ui);
                });
                let place = Modifier::new().horizontal_scroll(scroll);
                let place = place.padding(Insets::new(18.0, 0.0, 18.0, 16.0));
                ui.direction(false, |ui| {
                    ui.stack(place, |ui| text.selectable().show(ui));
                });
            });
        });
    });
}
