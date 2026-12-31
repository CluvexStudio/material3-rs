use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlineGlyph, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

const MIRRORED: &str = include_str!("../data/mirrored-icons.txt");
const STYLES: [&str; 3] = ["Rounded", "Outlined", "Sharp"];
const PICTURES: &str = "https://fonts.gstatic.com/s/i/short-term/release/materialsymbols";
const DRAWINGS: [(f32, f32); 6] =
    [(0.0, 400.0), (1.0, 400.0), (0.0, 100.0), (0.0, 700.0), (1.0, 100.0), (1.0, 700.0)];

pub fn generate(fonts: &Path, output: &Path) -> Result<(), String> {
    for style in STYLES {
        let font = find(fonts, style)?;
        let (count, code) =
            style_of(&font, style).map_err(|e| format!("{}: {e}", font.display()))?;
        let file = output.join(style.to_lowercase()).with_extension("rs");
        std::fs::write(&file, code).map_err(|e| format!("{}: {e}", file.display()))?;
        println!("{count} icons -> {}", file.display());
    }
    Ok(())
}

fn find(directory: &Path, style: &str) -> Result<PathBuf, String> {
    let entries = directory.read_dir().map_err(|e| format!("{}: {e}", directory.display()))?;
    let start = format!("MaterialSymbols{style}");
    let is_it = |path: &PathBuf| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with(&start) && name.ends_with(".ttf")
    };
    let mut paths = entries.filter_map(Result::ok).map(|entry| entry.path());
    paths.find(is_it).ok_or(format!("{start}[...].ttf is not in {}", directory.display()))
}

fn style_of(path: &Path, style: &str) -> Result<(usize, String), String> {
    let read = |path: &Path| std::fs::read(path).map_err(|e| e.to_string());
    let data = read(path)?;
    let names =
        String::from_utf8(read(&path.with_extension("codepoints"))?).map_err(|e| e.to_string())?;
    let font = FontRef::new(&data).map_err(|e| e.to_string())?;
    let mirrored: HashSet<&str> = MIRRORED.lines().collect();

    let mut icons = BTreeMap::new();
    for line in names.lines() {
        let (name, code) = line.split_once(' ').ok_or("malformed list of code points")?;
        let code = u32::from_str_radix(code, 16).map_err(|e| format!("{line}: {e}"))?;
        icons.insert(name, char::from_u32(code).ok_or("invalid code point")?);
    }

    let outlines = font.outline_glyphs();
    let mut known: HashMap<(char, bool), String> = HashMap::new();
    let mut out = String::from("use crate::IconData;\n\n");
    for (&name, &code) in &icons {
        let constant = constant(name);
        let is_mirrored = mirrored.contains(name);
        let value = match known.get(&(code, is_mirrored)) {
            Some(first) => first.clone(),
            None => {
                let glyph = font.charmap().map(code).ok_or(format!("{name} is not in the font"))?;
                let outline = outlines.get(glyph).ok_or(format!("{name} has no outline"))?;
                let drawings = DRAWINGS.map(|drawing| draw(&font, &outline, drawing));
                let icon = encode(&drawings).ok_or(format!("the drawings of {name} differ"))?;
                known.insert((code, is_mirrored), constant.clone());
                let suffix = if is_mirrored { ".mirrored()" } else { "" };
                format!("IconData::symbol(\"{icon}\"){suffix}")
            }
        };
        let side = if is_mirrored { ", mirrored in right-to-left layouts" } else { "" };
        let picture = format!("{PICTURES}{}/{name}/default/48px.svg", style.to_lowercase());
        writeln!(
            out,
            "/// `{name}`{side}\n///\n\
             /// <img alt=\"\" style=\"background: white\" src=\"{picture}\">\n\
             pub const {constant}: IconData = {value};"
        )
        .unwrap();
    }
    out += &format!(
        "\n/// All icons of this style with their names, in alphabetical order.\n\
         pub static ALL: [(&str, IconData); {}] = [\n",
        icons.len()
    );
    for name in icons.keys() {
        out += &format!("    ({name:?}, {}),\n", constant(name));
    }
    out += "];\n";
    Ok((icons.len(), out))
}

fn constant(name: &str) -> String {
    let upper = name.to_uppercase();
    if upper.starts_with(|c: char| c.is_ascii_digit()) { format!("_{upper}") } else { upper }
}

type Point = [f32; 2];
type Curve = (Option<Point>, Point);

#[derive(Default)]
struct Drawing {
    contours: Vec<Vec<Curve>>,
}

fn draw(font: &FontRef<'_>, outline: &OutlineGlyph<'_>, (fill, weight): (f32, f32)) -> Drawing {
    let axes = [("FILL", fill), ("GRAD", 0.0), ("opsz", 24.0), ("wght", weight)];
    let location = font.axes().location(axes);
    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::from(&location));
    let mut drawing = Drawing::default();
    outline.draw(settings, &mut drawing).expect("outlines of the font are valid");
    drawing
}

impl Drawing {
    fn add(&mut self, control: Option<Point>, end: Point) {
        self.contours.last_mut().expect("contours start with a move").push((control, end));
    }
}

impl OutlinePen for Drawing {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contours.push(vec![(None, [x, -y])]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.add(None, [x, -y]);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.add(Some([cx, -cy]), [x, -y]);
    }

    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        unreachable!("the font only has quadratic curves");
    }

    fn close(&mut self) {}
}

fn encode(drawings: &[Drawing; 6]) -> Option<String> {
    let [first, ..] = drawings;
    let shape = |drawing: &Drawing| {
        let curves = |contour: &Vec<Curve>| contour.iter().map(|c| c.0.is_some()).collect();
        drawing.contours.iter().map(curves).collect::<Vec<Vec<_>>>()
    };
    if drawings.iter().any(|drawing| shape(drawing) != shape(first)) {
        return None;
    }

    let (mut lengths, mut flags) = (Vec::new(), Vec::new());
    let mut places = [const { Vec::new() }; 6];
    for i in 0..first.contours.len() {
        let points = points(drawings.each_ref().map(|drawing| &drawing.contours[i][..]));
        lengths.push(points.len() as i32);
        for (is_on_curve, own) in points {
            flags.push(is_on_curve);
            for (all, point) in places.iter_mut().zip(own) {
                all.extend(point.map(|v| v.round() as i32));
            }
        }
    }

    let [plain, filled, light, bold, light_filled, bold_filled] = places;
    let less = |a: &[i32], b: &[i32]| a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>();
    let (fill, thin, thick) = (less(&filled, &plain), less(&light, &plain), less(&bold, &plain));
    let both = |corner: &[i32], shift: &[i32]| less(&less(&less(corner, &plain), &fill), shift);
    let (thin_fill, thick_fill) = (both(&light_filled, &thin), both(&bold_filled, &thick));

    let mut out = String::new();
    let count = lengths.len() as i32;
    numbers(&mut out, [count].into_iter().chain(lengths));
    for flags in flags.chunks(6) {
        let bits = flags.iter().enumerate().map(|(i, on)| (*on as usize) << i);
        out.push(letter(bits.sum()));
    }
    for shifts in [&plain, &fill, &thin, &thick, &thin_fill, &thick_fill] {
        let step = |i: usize| shifts[i] - if i < 2 { 0 } else { shifts[i - 2] };
        numbers(&mut out, (0..shifts.len()).map(step));
    }
    Some(out)
}

fn points(contours: [&[Curve]; 6]) -> Vec<(bool, [Point; 6])> {
    let controls = |i: usize| {
        let controls = contours.map(|own| own.get(i).and_then(|curve| curve.0));
        controls[0].map(|_| controls.map(|control| control.expect("all are of the same kind")))
    };
    let ends = |i: usize| contours.map(|own| own[i].1);
    let is_middle =
        |[a, b, middle]: [Point; 3]| (0..2).all(|k| ((a[k] + b[k]) / 2.0 - middle[k]).abs() < 0.01);
    let is_implied = |i: usize| {
        let (Some(a), Some(b)) = (controls(i), controls(i + 1)) else { return false };
        (0..6).all(|k| is_middle([a[k], b[k], ends(i)[k]]))
    };

    let mut count = contours[0].len();
    while count > 1 && controls(count - 1).is_none() && ends(count - 1) == ends(0) {
        count -= 1;
    }
    let mut points = vec![(true, ends(0))];
    for i in 1..count {
        points.extend(controls(i).map(|control| (false, control)));
        let closes = i == count - 1 && ends(i) == ends(0);
        if !closes && !is_implied(i) {
            points.push((true, ends(i)));
        }
    }
    points
}

const ZEROS: usize = 14;
const SHORT: usize = 78;
const LONG: usize = 92;
const LETTERS: usize = 93;

fn letter(code: usize) -> char {
    let mut letters = (b' '..=b'~').filter(|b| !br#""\"#.contains(b));
    letters.nth(code).expect("there are 93 letters").into()
}

fn numbers(out: &mut String, numbers: impl Iterator<Item = i32>) {
    let mut numbers = numbers.peekable();
    while let Some(number) = numbers.next() {
        if number == 0 {
            let more = std::iter::from_fn(|| numbers.next_if_eq(&0)).take(ZEROS - 1);
            out.push(letter(more.count()));
            continue;
        }
        let code = ZEROS + 2 * number.unsigned_abs() as usize - 1 - (number < 0) as usize;
        if code < SHORT {
            out.push(letter(code));
            continue;
        }
        let rest = code - SHORT;
        let (first, last) = (SHORT + rest / LETTERS, rest % LETTERS);
        if first < LONG {
            out.extend([first, last].map(letter));
        } else {
            let rest = rest - (LONG - SHORT) * LETTERS;
            out.extend([LONG, rest / LETTERS, last].map(letter));
        }
    }
}
