use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

const MIRRORED: &str = include_str!("../data/mirrored-icons.txt");

pub fn generate(font: &Path, output: &Path) -> Result<(), String> {
    let read = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let data = read(font)?;
    let names =
        String::from_utf8(read(&font.with_extension("codepoints"))?).map_err(|e| e.to_string())?;
    let font = FontRef::new(&data).map_err(|e| e.to_string())?;
    let mirrored: HashSet<&str> = MIRRORED.lines().collect();

    let mut icons = BTreeMap::new();
    for line in names.lines() {
        let (name, code) = line.split_once(' ').ok_or("malformed list of code points")?;
        let code = u32::from_str_radix(code, 16).map_err(|e| format!("{line}: {e}"))?;
        icons.insert(name, char::from_u32(code).ok_or("invalid code point")?);
    }

    let mut out = String::from("use crate::IconData;\n\n");
    section(&font, &icons, &mirrored, 0.0, "", &mut out)?;
    out += "\npub mod filled {\n";
    out += "    use crate::IconData;\n\n";
    section(&font, &icons, &mirrored, 1.0, "    ", &mut out)?;
    out += "}\n";
    out += &format!("\npub static ALL: [(&str, IconData, IconData); {}] = [\n", icons.len());
    for name in icons.keys() {
        let constant = constant(name);
        out += &format!("    ({name:?}, {constant}, filled::{constant}),\n");
    }
    out += "];\n";
    std::fs::write(output, out).map_err(|e| e.to_string())?;
    println!("{} icons -> {}", icons.len(), output.display());
    Ok(())
}

fn section(
    font: &FontRef<'_>,
    icons: &BTreeMap<&str, char>,
    mirrored: &HashSet<&str>,
    fill: f32,
    indent: &str,
    out: &mut String,
) -> Result<(), String> {
    let axes = [("FILL", fill), ("GRAD", 0.0), ("opsz", 24.0), ("wght", 400.0)];
    let location = font.axes().location(axes);
    let outlines = font.outline_glyphs();
    let mut known: HashMap<(char, bool), String> = HashMap::new();
    for (&name, &code) in icons {
        let constant = constant(name);
        let mirrored = mirrored.contains(name);
        let value = match known.get(&(code, mirrored)) {
            Some(first) => first.clone(),
            None => {
                let glyph = font.charmap().map(code).ok_or(format!("{name} is not in the font"))?;
                let outline = outlines.get(glyph).ok_or(format!("{name} has no outline"))?;
                let mut pen = SvgPen::default();
                let settings =
                    DrawSettings::unhinted(Size::unscaled(), LocationRef::from(&location));
                outline.draw(settings, &mut pen).map_err(|e| format!("{name}: {e}"))?;
                known.insert((code, mirrored), constant.clone());
                let suffix = if mirrored { ".mirrored()" } else { "" };
                format!("IconData::symbol(\"{}\"){suffix}", pen.path)
            }
        };
        writeln!(out, "{indent}pub const {constant}: IconData = {value};").unwrap();
    }
    Ok(())
}

fn constant(name: &str) -> String {
    let upper = name.to_uppercase();
    if upper.starts_with(|c: char| c.is_ascii_digit()) { format!("_{upper}") } else { upper }
}

#[derive(Default)]
struct SvgPen {
    path: String,
    origin: Point,
    start: Point,
    segments: Vec<(char, Vec<Point>)>,
}

type Point = (i32, i32);

impl SvgPen {
    fn add(&mut self, letter: char, points: &[(f32, f32)]) {
        let round = |p: &(f32, f32)| (p.0.round() as i32, -p.1.round() as i32);
        self.segments.push((letter, points.iter().map(round).collect()));
    }

    fn write(&mut self) {
        let mut segments = std::mem::take(&mut self.segments);
        let mut at = self.start;
        segments.retain(|(_, points)| {
            let is_empty = points.iter().all(|&point| point == at);
            at = points[points.len() - 1];
            !is_empty
        });
        if segments.last().is_some_and(|(letter, to)| *letter == 'l' && to[0] == self.start) {
            segments.pop();
        }
        if !has_area(self.start, &segments) {
            return;
        }
        let (mut at, mut last) = (self.origin, ' ');
        self.origin = self.start;
        segments.insert(0, ('m', vec![self.start]));
        for (letter, points) in segments {
            let mut separate = last == letter;
            if !separate {
                self.path.push(letter);
            }
            last = letter;
            for &(x, y) in &points {
                for v in [x - at.0, y - at.1] {
                    if separate && v >= 0 {
                        self.path.push(' ');
                    }
                    write!(self.path, "{v}").unwrap();
                    separate = true;
                }
            }
            at = points[points.len() - 1];
        }
        self.path.push('z');
    }
}

fn has_area(start: Point, segments: &[(char, Vec<Point>)]) -> bool {
    let to = |p: Point| (i64::from(p.0 - start.0), i64::from(p.1 - start.1));
    let mut away = segments.iter().flat_map(|(_, points)| points).map(|&p| to(p));
    let Some(first) = away.find(|&p| p != (0, 0)) else { return false };
    away.any(|p| p.0 * first.1 != p.1 * first.0)
}

impl OutlinePen for SvgPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = (x.round() as i32, -y.round() as i32);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.add('l', &[(x, y)]);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.add('q', &[(cx, cy), (x, y)]);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.add('c', &[(ax, ay), (bx, by), (x, y)]);
    }

    fn close(&mut self) {
        self.write();
    }
}
