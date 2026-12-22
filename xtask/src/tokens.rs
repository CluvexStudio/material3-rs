use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

const TOKENS_DIR: &str = "upstream/androidx/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens";

const KEYS: [(&str, &str); 4] = [
    ("ColorSchemeKeyTokens", "ColorKey"),
    ("ShapeKeyTokens", "ShapeKey"),
    ("TypographyKeyTokens", "TypeKey"),
    ("MotionSchemeKeyTokens", "MotionKey"),
];

const SKIPPED: [&str; 1] = ["TypographyTokens.kt"];

type Objects = BTreeMap<String, Vec<(String, String)>>;

pub fn generate(root: &Path) -> Result<(), String> {
    let dir = root.join(TOKENS_DIR);
    let mut objects = Objects::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e} (clone upstream first)", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    files.sort();
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        if name.ends_with(".kt") && !SKIPPED.contains(&name.as_ref()) {
            parse(&crate::read(path)?, &name, &mut objects)?;
        }
    }

    let mut out = String::new();
    for (object, name) in KEYS {
        let entries = objects.remove(object).ok_or(format!("missing {object}"))?;
        write_enum(&mut out, name, &entries);
    }
    let mut count = 0;
    for (object, entries) in &objects {
        let _ = writeln!(out, "pub mod {} {{", module(object));
        for (name, expr) in entries {
            let (ty, value) = translate(object, expr, &objects)
                .map_err(|e| format!("{object}.{name} = {expr}: {e}"))?;
            let _ = writeln!(out, "    pub const {}: {ty} = {value};", constant(name));
            count += 1;
        }
        out.push_str("}\n\n");
    }

    let target = root.join("crates/tokens/src/generated.rs");
    std::fs::write(&target, out.trim_end().to_owned() + "\n").map_err(|e| e.to_string())?;
    println!("{count} constants in {} modules -> {}", objects.len(), target.display());
    Ok(())
}

fn parse(source: &str, file: &str, objects: &mut Objects) -> Result<(), String> {
    let mut object: Option<String> = None;
    let mut pending: Option<String> = None;
    for line in source.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("internal object ") {
            let name = rest.trim_end_matches('{').trim().to_owned();
            objects.entry(name.clone()).or_default();
            object = Some(name);
            continue;
        }
        let Some(current) = &object else { continue };
        let mut push = |name: String, expr: &str| {
            objects.get_mut(current).unwrap().push((name, expr.trim().to_owned()));
        };
        if let Some(expr) = line.strip_prefix("get() =") {
            push(pending.take().ok_or(format!("{file}: getter without a property"))?, expr);
            continue;
        }
        let declaration = line.trim_start_matches("inline ").trim_start_matches("const ");
        if let Some(rest) = declaration.strip_prefix("val ") {
            if let Some(name) = pending.take() {
                return Err(format!("{file}: {name} has no value"));
            }
            let (head, expr) = match rest.split_once(" = ") {
                Some((head, expr)) => (head, Some(expr)),
                None => (rest, None),
            };
            let name = head.split(':').next().unwrap().trim().to_owned();
            match expr {
                Some(expr) => push(name, expr),
                None => pending = Some(name),
            }
        } else if !(line.is_empty() || line == "}" || line.starts_with("//")) {
            return Err(format!("{file}: unrecognised line `{line}`"));
        }
    }
    Ok(())
}

fn write_enum(out: &mut String, name: &str, entries: &[(String, String)]) {
    let _ = writeln!(
        out,
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(u8)]\npub enum {name} {{"
    );
    for (variant, _) in entries {
        let _ = writeln!(out, "    {variant},");
    }
    let _ =
        writeln!(out, "}}\n\nimpl {name} {{\n    pub const ALL: [{name}; {}] = [", entries.len());
    for (variant, _) in entries {
        let _ = writeln!(out, "        {name}::{variant},");
    }
    out.push_str("    ];\n}\n\n");
}

fn translate(
    object: &str,
    expr: &str,
    objects: &Objects,
) -> Result<(&'static str, String), String> {
    if let Some(number) = expr.strip_suffix(".dp").or(expr.strip_suffix(".sp")) {
        return Ok(("f32", float(number)?));
    }
    if let Some(args) = call(expr, "Color") {
        return Ok(("u32", args.to_owned()));
    }
    if let Some(args) = call(expr, "CornerSize") {
        return Ok(("f32", dp(args)?));
    }
    if let Some(args) = call(expr, "RoundedCornerShape") {
        let radii = args.split(',').map(dp).collect::<Result<Vec<_>, _>>()?;
        return match radii.len() {
            1 => Ok(("[f32; 4]", format!("[{}; 4]", radii[0]))),
            4 => Ok(("[f32; 4]", format!("[{}]", radii.join(", ")))),
            n => Err(format!("unexpected number of corners: {n}")),
        };
    }
    if let Some(args) = call(expr, "CubicBezierEasing") {
        let points = args.split(',').map(float).collect::<Result<Vec<_>, _>>()?;
        return Ok(("[f32; 4]", format!("[{}]", points.join(", "))));
    }
    if let Some(args) = call(expr, "FontWeight") {
        return Ok(("f32", float(args)?));
    }
    match expr {
        "CircleShape" => return Ok(("[f32; 4]", "[f32::INFINITY; 4]".into())),
        "RectangleShape" => return Ok(("[f32; 4]", "[0.0; 4]".into())),
        "FontFamily.SansSerif" => return Ok(("&str", "\"sans-serif\"".into())),
        "FontWeight.Normal" => return Ok(("f32", "400.0".into())),
        "FontWeight.Medium" => return Ok(("f32", "500.0".into())),
        "FontWeight.Bold" => return Ok(("f32", "700.0".into())),
        _ => {}
    }
    if expr.starts_with('"') {
        return Ok(("&str", expr.to_owned()));
    }
    if let Ok(number) = float(expr) {
        return Ok(("f32", number));
    }

    let (owner, name) = expr.split_once('.').unwrap_or((object, expr));
    if let Some((_, key)) = KEYS.iter().find(|(kotlin, _)| *kotlin == owner) {
        let ty = match *key {
            "ColorKey" => "super::ColorKey",
            "ShapeKey" => "super::ShapeKey",
            "TypeKey" => "super::TypeKey",
            _ => "super::MotionKey",
        };
        return Ok((ty, format!("super::{key}::{name}")));
    }
    let target = objects
        .get(owner)
        .and_then(|entries| entries.iter().find(|(n, _)| n == name))
        .ok_or("unresolved reference")?;
    let (ty, _) = translate(owner, &target.1, objects)?;
    let path = if owner == object {
        constant(name)
    } else {
        format!("super::{}::{}", module(owner), constant(name))
    };
    Ok((ty, path))
}

fn call<'a>(expr: &'a str, function: &str) -> Option<&'a str> {
    expr.strip_prefix(function)?.strip_prefix('(')?.strip_suffix(')')
}

fn dp(value: &str) -> Result<String, String> {
    float(value.trim().strip_suffix(".dp").ok_or("expected a dp value")?)
}

fn float(value: &str) -> Result<String, String> {
    let value = value.trim().trim_end_matches('f');
    let number: f32 = value.parse().map_err(|_| "unsupported expression".to_owned())?;
    Ok(format!("{number:?}"))
}

fn module(object: &str) -> String {
    snake(object.strip_suffix("Tokens").unwrap_or(object))
}

fn constant(name: &str) -> String {
    snake(name).to_uppercase()
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.char_indices() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}
