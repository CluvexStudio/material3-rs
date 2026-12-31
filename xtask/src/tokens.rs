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

const PURPOSES: [&str; 4] = [
    "The role of a color in a color scheme.",
    "The roundness of corners in the shape scale.",
    "A text style of the type scale.",
    "The kind of a movement in the motion scheme.",
];

const SKIPPED: [&str; 1] = ["TypographyTokens.kt"];

const ROLES: [(&str, &str); 54] = [
    ("Background", "The background of the whole screen."),
    ("Error", "Errors, such as the border of an invalid text field."),
    ("ErrorContainer", "Containers of error messages."),
    ("InverseOnSurface", "Text and icons on [`InverseSurface`](Self::InverseSurface)."),
    (
        "InversePrimary",
        "Actions on [`InverseSurface`](Self::InverseSurface), such as the button of a snackbar.",
    ),
    (
        "InverseSurface",
        "Containers that contrast with the surfaces around them, such as snackbars.",
    ),
    ("OnBackground", "Text and icons on [`Background`](Self::Background)."),
    ("OnError", "Text and icons on [`Error`](Self::Error)."),
    ("OnErrorContainer", "Text and icons on [`ErrorContainer`](Self::ErrorContainer)."),
    ("OnPrimary", "Text and icons on [`Primary`](Self::Primary)."),
    ("OnPrimaryContainer", "Text and icons on [`PrimaryContainer`](Self::PrimaryContainer)."),
    ("OnPrimaryFixed", "Text and icons on [`PrimaryFixed`](Self::PrimaryFixed)."),
    (
        "OnPrimaryFixedVariant",
        "Text and icons with less emphasis on [`PrimaryFixed`](Self::PrimaryFixed).",
    ),
    ("OnSecondary", "Text and icons on [`Secondary`](Self::Secondary)."),
    ("OnSecondaryContainer", "Text and icons on [`SecondaryContainer`](Self::SecondaryContainer)."),
    ("OnSecondaryFixed", "Text and icons on [`SecondaryFixed`](Self::SecondaryFixed)."),
    (
        "OnSecondaryFixedVariant",
        "Text and icons with less emphasis on [`SecondaryFixed`](Self::SecondaryFixed).",
    ),
    ("OnSurface", "Text and icons on every surface."),
    ("OnSurfaceVariant", "Text and icons with less emphasis on every surface."),
    ("OnTertiary", "Text and icons on [`Tertiary`](Self::Tertiary)."),
    ("OnTertiaryContainer", "Text and icons on [`TertiaryContainer`](Self::TertiaryContainer)."),
    ("OnTertiaryFixed", "Text and icons on [`TertiaryFixed`](Self::TertiaryFixed)."),
    (
        "OnTertiaryFixedVariant",
        "Text and icons with less emphasis on [`TertiaryFixed`](Self::TertiaryFixed).",
    ),
    ("Outline", "Borders that have to be seen, such as those of text fields."),
    ("OutlineVariant", "Decorative lines, such as dividers."),
    ("Primary", "The most noticeable components, such as filled buttons."),
    ("PrimaryContainer", "Noticeable containers, such as floating action buttons."),
    (
        "PrimaryFixed",
        "Like [`PrimaryContainer`](Self::PrimaryContainer), but for both light and dark schemes.",
    ),
    ("PrimaryFixedDim", "A stronger version of [`PrimaryFixed`](Self::PrimaryFixed)."),
    ("Scrim", "The cover of everything behind a modal component. It is black in every scheme."),
    ("Secondary", "Less noticeable components."),
    ("SecondaryContainer", "Containers with less emphasis, such as tonal buttons."),
    (
        "SecondaryFixed",
        "Like [`SecondaryContainer`](Self::SecondaryContainer), but for both light and dark schemes.",
    ),
    ("SecondaryFixedDim", "A stronger version of [`SecondaryFixed`](Self::SecondaryFixed)."),
    ("Surface", "The usual color of pages, bars and other large areas."),
    ("SurfaceBright", "The lightest surface."),
    ("SurfaceContainer", "Containers such as menus and navigation bars."),
    ("SurfaceContainerHigh", "Containers with more emphasis, such as dialogs."),
    ("SurfaceContainerHighest", "Containers with the most emphasis, such as filled cards."),
    ("SurfaceContainerLow", "Containers with little emphasis."),
    ("SurfaceContainerLowest", "Containers with the least emphasis."),
    ("SurfaceDim", "The darkest surface."),
    ("SurfaceTint", "The tint of raised surfaces."),
    ("SurfaceVariant", "A surface that stands out from [`Surface`](Self::Surface)."),
    ("Tertiary", "Components that contrast with the primary and secondary colors."),
    ("TertiaryContainer", "Containers that contrast with those of the other accents."),
    (
        "TertiaryFixed",
        "Like [`TertiaryContainer`](Self::TertiaryContainer), but for both light and dark schemes.",
    ),
    ("TertiaryFixedDim", "A stronger version of [`TertiaryFixed`](Self::TertiaryFixed)."),
    ("DefaultSpatial", "The usual movement of positions, sizes and shapes."),
    ("FastSpatial", "Movements of small components, such as switches."),
    ("SlowSpatial", "Movements that fill the screen."),
    ("DefaultEffects", "The usual change of colors and opacity. It never overshoots."),
    ("FastEffects", "Changes of colors and opacity in small components."),
    ("SlowEffects", "Changes of colors and opacity that fill the screen."),
];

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
    for ((object, name), purpose) in KEYS.into_iter().zip(PURPOSES) {
        let entries = objects.remove(object).ok_or(format!("missing {object}"))?;
        write_enum(&mut out, (name, purpose), &entries, &objects)?;
    }
    let mut count = 0;
    for (object, entries) in &objects {
        let _ = writeln!(out, "/// `{object}` in Compose.\npub mod {} {{", module(object));
        for (name, expr) in entries {
            let (ty, value) = translate(object, expr, &objects)
                .map_err(|e| format!("{object}.{name} = {expr}: {e}"))?;
            let meaning = describe(object, expr, &objects)?;
            let _ = writeln!(out, "    /// `{name}`: {meaning}.");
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
            return Err(format!("{file}: unrecognized line `{line}`"));
        }
    }
    Ok(())
}

fn write_enum(
    out: &mut String,
    (name, purpose): (&str, &str),
    entries: &[(String, String)],
    objects: &Objects,
) -> Result<(), String> {
    let _ = writeln!(
        out,
        "/// {purpose}\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(u8)]\npub enum {name} {{"
    );
    for (variant, _) in entries {
        let _ = writeln!(out, "    /// {}\n    {variant},", meaning(variant, objects)?);
    }
    let _ = writeln!(
        out,
        "}}\n\nimpl {name} {{\n    /// All variants in the order of their declaration.\n    \
         pub const ALL: [{name}; {}] = [",
        entries.len()
    );
    for (variant, _) in entries {
        let _ = writeln!(out, "        {name}::{variant},");
    }
    out.push_str("    ];\n}\n\n");
    Ok(())
}

fn meaning(variant: &str, objects: &Objects) -> Result<String, String> {
    if let Some((_, text)) = ROLES.iter().find(|(role, _)| *role == variant) {
        return Ok((*text).to_owned());
    }
    let value = |object: &str, name: &str| {
        let entries = objects.get(object)?;
        let (_, expr) = entries.iter().find(|(known, _)| known == name)?;
        describe(object, expr, objects).ok()
    };
    if let Some(corners) = value("ShapeTokens", variant) {
        return Ok(format!("{}{}.", corners[..1].to_uppercase(), &corners[1..]));
    }
    let part = |part: &str| {
        let name = format!("{variant}{part}");
        value("TypeScaleTokens", &name).ok_or(format!("{name} has no value"))
    };
    let (size, line, weight) = (part("Size")?, part("LineHeight")?, part("Weight")?);
    Ok(format!("{size} in lines of {line}, with the weight {weight}."))
}

fn describe(object: &str, expr: &str, objects: &Objects) -> Result<String, String> {
    let number = |text: &str| -> Result<String, String> {
        Ok(float(text)?.trim_end_matches(".0").to_owned())
    };
    for unit in ["dp", "sp"] {
        if let Some(value) = expr.strip_suffix(unit).and_then(|value| value.strip_suffix('.')) {
            return Ok(format!("{} {unit}", number(value)?));
        }
    }
    let lengths = |args: &str| -> Result<Vec<String>, String> {
        args.split(',').map(|length| number(length.trim().trim_end_matches(".dp"))).collect()
    };
    if let Some(args) = call(expr, "Color") {
        return Ok(format!("`{args}`"));
    }
    if let Some(args) = call(expr, "CornerSize") {
        return Ok(format!("{} dp", lengths(args)?.join(", ")));
    }
    if let Some(args) = call(expr, "RoundedCornerShape") {
        let radii = lengths(args)?;
        return Ok(match &radii[..] {
            [radius] => format!("corners of {radius} dp"),
            _ => format!("corners of {} dp", radii.join(", ")),
        });
    }
    if let Some(args) = call(expr, "CubicBezierEasing") {
        let points = args.split(',').map(number).collect::<Result<Vec<_>, _>>()?;
        return Ok(format!("a cubic Bézier curve with the control points {}", points.join(", ")));
    }
    if let Some(args) = call(expr, "FontWeight") {
        return number(args);
    }
    match expr {
        "CircleShape" => return Ok("round ends".into()),
        "RectangleShape" => return Ok("sharp corners".into()),
        "FontFamily.SansSerif" => return Ok("`sans-serif`".into()),
        "FontWeight.Normal" => return Ok("400".into()),
        "FontWeight.Medium" => return Ok("500".into()),
        "FontWeight.Bold" => return Ok("700".into()),
        _ => {}
    }
    if let Some(text) = expr.strip_prefix('"') {
        return Ok(format!("`{}`", text.trim_end_matches('"')));
    }
    if let Ok(number) = number(expr) {
        return Ok(number);
    }
    let (owner, name) = expr.split_once('.').unwrap_or((object, expr));
    if let Some((_, key)) = KEYS.iter().find(|(kotlin, _)| *kotlin == owner) {
        return Ok(format!("[`{key}::{name}`](super::{key}::{name})"));
    }
    let entries = objects.get(owner).ok_or("unresolved reference")?;
    let (_, expr) =
        entries.iter().find(|(known, _)| known == name).ok_or("unresolved reference")?;
    describe(owner, expr, objects)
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
