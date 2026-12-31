use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;

use serde_json::Value;

use crate::read;

const COMPONENTS: &str = "upstream/androidx/compose/material3/material3/src/androidMain/res";
const TOOLKIT: &str = "upstream/androidx/compose/ui/ui/src/androidMain/res";
const PANES: &str =
    "upstream/androidx/compose/material3/adaptive/adaptive-layout/src/androidMain/res";

const TOOLKIT_LABELS: [&str; 15] = [
    "close_drawer",
    "close_sheet",
    "default_error_message",
    "dropdown_menu",
    "in_progress",
    "indeterminate",
    "navigation_menu",
    "not_selected",
    "range_end",
    "range_start",
    "selected",
    "state_empty",
    "state_off",
    "state_on",
    "template_percent",
];

const SYSTEM_LABELS: [(&str, &str); 7] = [
    ("back_button_label", "back"),
    ("cancel", "cancel"),
    ("copy", "copy"),
    ("cut", "cut"),
    ("ok", "ok"),
    ("paste", "paste"),
    ("selectAll", "selectAll"),
];

const PANE_LABELS: [(&str, &str); 7] = [
    ("m3_adaptive_default_pane_expansion_drag_handle_content_description", "pane_drag_handle"),
    ("m3_adaptive_drag_to_resize_click_to_collapse_description", "pane_collapse"),
    ("m3_adaptive_drag_to_resize_click_to_expand_description", "pane_expand"),
    ("m3_adaptive_drag_to_resize_click_to_partially_expand_description", "pane_expand_partially"),
    ("m3_adaptive_drag_to_resize_collapsed_state_description", "pane_collapsed"),
    ("m3_adaptive_drag_to_resize_expanded_state_description", "pane_expanded"),
    ("m3_adaptive_drag_to_resize_partially_expanded_state_description", "pane_partially_expanded"),
];

const NAMES: [(&str, &str); 84] = [
    ("en", "English"),
    ("af", "Afrikaans"),
    ("am", "Amharic"),
    ("ar", "Arabic"),
    ("as", "Assamese"),
    ("az", "Azerbaijani"),
    ("sr-Latn", "Serbian (Latin)"),
    ("be", "Belarusian"),
    ("bg", "Bulgarian"),
    ("bn", "Bangla"),
    ("bs", "Bosnian"),
    ("ca", "Catalan"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("en-AU", "English (Australia)"),
    ("en-CA", "English (Canada)"),
    ("en-GB", "English (United Kingdom)"),
    ("en-IN", "English (India)"),
    ("es", "Spanish"),
    ("es-US", "Spanish (United States)"),
    ("et", "Estonian"),
    ("eu", "Basque"),
    ("fa", "Persian"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("fr-CA", "French (Canada)"),
    ("gl", "Galician"),
    ("gu", "Gujarati"),
    ("hi", "Hindi"),
    ("hr", "Croatian"),
    ("hu", "Hungarian"),
    ("hy", "Armenian"),
    ("id", "Indonesian"),
    ("is", "Icelandic"),
    ("it", "Italian"),
    ("he", "Hebrew"),
    ("ja", "Japanese"),
    ("ka", "Georgian"),
    ("kk", "Kazakh"),
    ("km", "Khmer"),
    ("kn", "Kannada"),
    ("ko", "Korean"),
    ("ky", "Kyrgyz"),
    ("lo", "Lao"),
    ("lt", "Lithuanian"),
    ("lv", "Latvian"),
    ("mk", "Macedonian"),
    ("ml", "Malayalam"),
    ("mn", "Mongolian"),
    ("mr", "Marathi"),
    ("ms", "Malay"),
    ("my", "Burmese"),
    ("no", "Norwegian"),
    ("ne", "Nepali"),
    ("nl", "Dutch"),
    ("or", "Odia"),
    ("pa", "Punjabi"),
    ("pl", "Polish"),
    ("pt", "Portuguese (Brazil)"),
    ("pt-PT", "Portuguese (Portugal)"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("si", "Sinhala"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("sq", "Albanian"),
    ("sr", "Serbian (Cyrillic)"),
    ("sv", "Swedish"),
    ("sw", "Swahili"),
    ("ta", "Tamil"),
    ("te", "Telugu"),
    ("th", "Thai"),
    ("fil", "Filipino"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("ur", "Urdu"),
    ("uz", "Uzbek"),
    ("vi", "Vietnamese"),
    ("zh", "Chinese (simplified)"),
    ("zh-Hant-HK", "Chinese (Hong Kong)"),
    ("zh-Hant", "Chinese (traditional)"),
    ("zu", "Zulu"),
];

const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

pub fn generate(root: &Path, cldr: &Path) -> Result<(), String> {
    let supplemental = |name: &str| -> Result<Value, String> {
        let file = json(&cldr.join(format!("cldr-core/supplemental/{name}.json")))?;
        Ok(file["supplemental"].clone())
    };
    let regions = supplemental("likelySubtags")?["likelySubtags"].clone();
    let weeks = supplemental("weekData")?["weekData"]["firstDay"].clone();
    let hours = supplemental("timeData")?["timeData"].clone();
    let digits = supplemental("numberingSystems")?["numberingSystems"].clone();

    let english = labels(root, "values")?;
    let mut constants = Vec::new();
    let languages = root.join("crates/locale/languages");
    std::fs::create_dir_all(&languages).map_err(|e| e.to_string())?;
    let mut folders: Vec<String> = std::fs::read_dir(root.join(COMPONENTS))
        .map_err(|e| e.to_string())?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("values"))
        .collect();
    folders.sort();
    for folder in folders {
        let Some(tag) = tag(&folder) else { continue };
        let translated: HashMap<_, _> = labels(root, &folder)?.into_iter().collect();
        let texts = english.iter().map(|(name, text)| translated.get(name).unwrap_or(text));

        let language = tag.split('-').next().unwrap_or(&tag);
        let likely = [tag.as_str(), language].into_iter().find_map(|t| regions[t].as_str());
        let mut parts = likely.unwrap_or("").split('-').skip(1);
        let script = parts.next().unwrap_or("Latn");
        let named = tag.split('-').skip(1).find(|part| part.len() == 2);
        let region = named.or(parts.next()).unwrap_or("001");
        let keys = [format!("{language}-{region}"), region.to_owned(), "001".to_owned()];
        let here = |table: &Value| keys.iter().find_map(|key| table.get(key)).cloned();
        let hours = here(&hours).ok_or("no hour cycle")?;
        let first_day = here(&weeks).ok_or("no first day of the week")?;

        let main = |package: &str, file: &str| -> Result<Value, String> {
            let path = cldr.join(format!("{package}/main/{tag}/{file}.json"));
            Ok(json(&path)?["main"][&tag].clone())
        };
        let numbers = main("cldr-numbers-full", "numbers")?["numbers"].clone();
        let system = text(&numbers["defaultNumberingSystem"])?;
        let dates = main("cldr-dates-full", "ca-gregorian")?["dates"].clone();
        let dates = &dates["calendars"]["gregorian"];
        let formats = &dates["dateTimeFormats"]["availableFormats"];
        let months = |context: &str, width: &str| {
            list(&dates["months"][context][width], (1..=12).map(|m| m.to_string()))
        };
        let days = |context: &str, width: &str| {
            list(&dates["days"][context][width], DAYS.map(str::to_owned))
        };
        let period = |name| text(&dates["dayPeriods"]["format"]["abbreviated"][name]);

        let mut lines = vec![tag.clone()];
        lines.push(u8::from(["Arab", "Hebr"].contains(&script)).to_string());
        let digits: Vec<char> = text(&digits[&system]["_digits"])?.chars().collect();
        if !digits.iter().zip(digits[0]..).all(|(digit, expected)| *digit == expected) {
            return Err(format!("the digits of {tag} do not follow each other"));
        }
        lines.push(u32::from(digits[0]).to_string());
        let first_day = text(&first_day)?;
        let first_day = DAYS.iter().position(|day| *day == first_day);
        lines.push(first_day.ok_or("unknown weekday")?.to_string());
        lines.push(u8::from(text(&hours["_preferred"])?.starts_with('H')).to_string());
        lines.extend(months("stand-alone", "wide")?);
        lines.extend(months("format", "wide")?);
        lines.extend(months("format", "abbreviated")?);
        lines.extend(days("stand-alone", "wide")?);
        lines.extend(days("format", "abbreviated")?);
        lines.extend(days("stand-alone", "narrow")?);
        lines.extend([period("am")?, period("pm")?]);
        let full = &dates["dateFormats"]["full"];
        let short = &dates["dateFormats"]["short"];
        let pattern = |value: &Value| text(value.get("_value").unwrap_or(value));
        let month = pattern(&formats["yMMMM"])?;
        let rules = cldr.join(format!("cldr-misc-full/main/{tag}/contextTransforms.json"));
        let rules = if rules.exists() { json(&rules)? } else { Value::Null };
        let usage = if month.starts_with('L') { "month-standalone" } else { "month-format" };
        let rule = &rules["main"][&tag]["contextTransforms"][format!("{usage}-except-narrow")];
        lines.push(u8::from(rule["stand-alone"] == "titlecase-firstword").to_string());
        lines.extend([month, pattern(&formats["yMMMd"])?, pattern(&formats["MMMd"])?]);
        lines.extend([pattern(full)?, numeric(&pattern(short)?)]);
        lines.extend(texts.cloned());
        if let Some(line) = lines.iter().find(|line| line.is_empty() || line.contains('\n')) {
            return Err(format!("{line:?} does not fit into a line"));
        }
        let output = languages.join(format!("{tag}.txt"));
        std::fs::write(output, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
        constants.push((tag.to_uppercase().replace('-', "_"), tag));
    }
    let out = source(&english, &constants)?;
    let output = root.join("crates/locale/src/generated.rs");
    std::fs::write(&output, out).map_err(|e| e.to_string())?;
    println!("{} languages, {} labels -> {}", constants.len(), english.len(), output.display());
    Ok(())
}

fn source(
    english: &BTreeMap<String, String>,
    constants: &[(String, String)],
) -> Result<String, String> {
    let mut out = String::from(
        "use crate::Locale;\n\n\
         /// A text of a component. Each one is described with its English version.\n\
         ///\n\
         /// `%1$s` and the like are places for values, which [`Locale::format`] fills in.\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n\
         #[rustfmt::skip]\npub enum Label {\n",
    );
    for (name, text) in english {
        writeln!(out, "    /// \"{text}\"\n    {},", camel(name)).unwrap();
    }
    out += "}\n";

    let file = |tag: &str| format!("include_str!(\"../languages/{tag}.txt\")");
    for (constant, tag) in constants {
        let (_, name) =
            NAMES.iter().find(|(known, _)| known == tag).ok_or(format!("{tag} has no name"))?;
        let value = format!("Locale::read({})", file(tag));
        writeln!(
            out,
            "\n/// {name}, `{tag}`.\n#[rustfmt::skip]\npub static {constant}: Locale = {value};"
        )
        .unwrap();
    }

    write!(
        out,
        "\npub(crate) const LABELS: usize = {};\n\n\
         #[rustfmt::skip]\npub(crate) static LANGUAGES: [(&str, &str); {}] = [\n",
        english.len(),
        constants.len()
    )
    .unwrap();
    for (_, tag) in constants {
        writeln!(out, "    ({tag:?}, {}),", file(tag)).unwrap();
    }
    out += "];\n";
    Ok(out)
}

fn json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

fn text(value: &Value) -> Result<String, String> {
    value.as_str().map(str::to_owned).ok_or_else(|| format!("expected text instead of {value}"))
}

fn list(value: &Value, keys: impl IntoIterator<Item = String>) -> Result<Vec<String>, String> {
    keys.into_iter().map(|key| text(&value[key])).collect()
}

fn tag(folder: &str) -> Option<String> {
    let name = folder.strip_prefix("values")?.trim_start_matches('-');
    Some(match name {
        "" => "en".into(),
        "en-rXC" | "v30" | "pt" => return None,
        "b+sr+Latn" => "sr-Latn".into(),
        "in" => "id".into(),
        "iw" => "he".into(),
        "nb" => "no".into(),
        "pt-rBR" => "pt".into(),
        "tl" => "fil".into(),
        "zh-rCN" => "zh".into(),
        "zh-rHK" => "zh-Hant-HK".into(),
        "zh-rTW" => "zh-Hant".into(),
        _ => name.replace("-r", "-"),
    })
}

fn labels(root: &Path, folder: &str) -> Result<BTreeMap<String, String>, String> {
    let mut labels = BTreeMap::new();
    let toolkit = read(&root.join(TOOLKIT).join(folder).join("strings.xml"))?;
    for (name, text) in resources(&toolkit) {
        if TOOLKIT_LABELS.contains(&name) {
            labels.insert(name.to_owned(), text);
        }
    }
    let system = crate::android_sdk().join("platforms/android-36/data/res");
    for (res, names) in [(system, &SYSTEM_LABELS[..]), (root.join(PANES), &PANE_LABELS[..])] {
        for (name, text) in resources(&read(&res.join(folder).join("strings.xml"))?) {
            if let Some((_, ours)) = names.iter().find(|(theirs, _)| *theirs == name) {
                labels.insert((*ours).to_owned(), text);
            }
        }
    }
    let components = read(&root.join(COMPONENTS).join(folder).join("strings.xml"))?;
    for (name, text) in resources(&components) {
        labels.insert(name.trim_start_matches("m3c_").to_owned(), text);
    }
    Ok(labels)
}

fn resources(xml: &str) -> Vec<(&str, String)> {
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        rest = &rest[start..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, rest)| rest);
        } else if let Some(string) = rest.strip_prefix("<string ") {
            let Some((tag, body)) = string.split_once('>') else { break };
            let Some((body, after)) = body.split_once("</string>") else { break };
            let name = tag.split_once("name=\"").and_then(|(_, name)| name.split_once('"'));
            if let Some((name, _)) = name {
                found.push((name, unescape(body)));
            }
            rest = after;
        } else {
            rest = &rest[1..];
        }
    }
    found
}

fn unescape(body: &str) -> String {
    let mut plain = String::new();
    let mut chars = body.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' => while chars.next().is_some_and(|c| c != '>') {},
            '"' => {}
            '\\' => match chars.next() {
                Some('n') => plain.push('\n'),
                Some('u') => {
                    let code: String = chars.by_ref().take(4).collect();
                    plain.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                }
                other => plain.extend(other),
            },
            c if c.is_whitespace() => {
                if !plain.ends_with(' ') {
                    plain.push(' ');
                }
            }
            c => plain.push(c),
        }
    }
    let entities =
        [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")];
    entities.iter().fold(plain, |text, (from, to)| text.replace(from, to)).trim().to_owned()
}

fn camel(name: &str) -> String {
    let word = |word: &str| word[..1].to_uppercase() + &word[1..];
    name.split('_').map(word).collect()
}

fn numeric(pattern: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for c in pattern.chars().filter(|c| "dMy/-.".contains(*c)) {
        if c != last || !c.is_alphabetic() {
            if last == 'M' && c == 'y' {
                out.push('/');
            }
            match c {
                'd' => out += "dd",
                'M' => out += "MM",
                'y' => out += "yyyy",
                separator => out.push(separator),
            }
        }
        last = c;
    }
    out.trim_end_matches('.').to_owned()
}
