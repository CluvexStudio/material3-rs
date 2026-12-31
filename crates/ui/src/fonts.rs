use std::borrow::Cow;
use std::collections::HashSet;
use std::iter::once;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use material3_render::Blob;
use parley::FontContext;
use parley::fontique::{
    CharmapIndex, Collection, CollectionOptions, FamilyId, FontInfoOverride, GenericFamily,
    SourceCache, SourceId, SourceInfo, SourceKind,
};
use parley_data::Properties;

use crate::text::{Family, TextSpec};

pub(crate) const ROBOTO: &str = "Roboto";

/// A text for which the system should name a font, see
/// [`Fonts::find_with`](crate::Fonts::find_with).
#[derive(Clone, Copy, Debug)]
pub struct FontWish<'a> {
    /// The text, beginning with the first character that needs a font.
    pub text: &'a str,
    /// The family that the text should have.
    pub family: &'a Family,
    /// The weight, where normal text has 400 and bold text 700.
    pub weight: f32,
    /// Whether the letters should be slanted.
    pub italic: bool,
}

/// A font of the system that can show a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemFont {
    /// The file of the font.
    pub file: PathBuf,
    /// The index of the font in the file, which is `0` unless the file contains several fonts.
    pub index: u32,
    /// The number of bytes at the beginning of the text that the font can show.
    pub len: usize,
}

/// A function that names a font for a text, or returns `None` if there is none.
pub type FindFont = fn(&FontWish<'_>) -> Option<SystemFont>;

static FIND: OnceLock<FindFont> = OnceLock::new();

pub(crate) fn find_with(find: FindFont) {
    _ = FIND.set(find);
}

pub(crate) fn prepare() {
    if FIND.get().is_none() {
        all_fonts();
    }
}

fn all_fonts() -> Collection {
    static FONTS: OnceLock<Mutex<Collection>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| Mutex::new(Collection::new(CollectionOptions::default())));
    fonts.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn empty() -> Collection {
    Collection::new(CollectionOptions { system_fonts: false, ..Default::default() })
}

fn collect(own: &[Blob<u8>], mut collection: Collection) -> FontContext {
    for data in own {
        collection.register_fonts(data.clone(), None);
    }
    let system: Vec<_> = collection.generic_families(GenericFamily::SansSerif).collect();
    let families = collection.family_id(ROBOTO).into_iter().chain(system);
    collection.set_generic_families(GenericFamily::SansSerif, families);
    FontContext { collection, source_cache: SourceCache::default() }
}

pub(crate) struct Library {
    pub context: FontContext,
    own: Vec<Blob<u8>>,
    names: Vec<String>,
    is_complete: bool,
    asked: HashSet<(char, Style)>,
    files: Vec<(PathBuf, u32, FamilyId)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Style {
    generic: GenericFamily,
    is_bold: bool,
    is_italic: bool,
}

impl Library {
    pub fn new() -> Self {
        let roboto: &'static [u8] = include_bytes!("../fonts/Roboto.ttf");
        let own = vec![Blob::new(Arc::new(roboto))];
        Self {
            context: collect(&own, empty()),
            own,
            names: vec![ROBOTO.into()],
            is_complete: false,
            asked: HashSet::new(),
            files: Vec::new(),
        }
    }

    pub fn register(&mut self, data: Cow<'static, [u8]>) -> Vec<String> {
        let data = Blob::new(Arc::new(data));
        self.own.push(data.clone());
        let collection = &mut self.context.collection;
        let families = collection.register_fonts(data, None);
        let name = |(id, _)| collection.family_name(id).map(str::to_owned);
        let names: Vec<_> = families.into_iter().filter_map(name).collect();
        self.names.extend_from_slice(&names);
        names
    }

    pub fn covers(&mut self, text: &str) -> bool {
        let names = self.names.clone();
        let own: Vec<_> = names.iter().filter_map(|name| self.font(name)).collect();
        text.chars().all(|c| c.is_ascii() || has(&own, c))
    }

    pub fn complete(&mut self, spec: &TextSpec, text: &str, emoji: &[Range<usize>]) {
        if self.is_complete || self.has_everything(spec, text) {
            return;
        }
        let collection = &mut self.context.collection;
        let mut is_known = |family: &Family| match family {
            Family::Named(name) => collection.family_id(name).is_some(),
            _ => true,
        };
        match FIND.get() {
            Some(find) if families(spec).all(&mut is_known) => self.ask(*find, spec, text, emoji),
            _ => {
                self.is_complete = true;
                self.context = collect(&self.own, all_fonts());
            }
        }
    }

    fn has_everything(&mut self, spec: &TextSpec, text: &str) -> bool {
        let mut names = vec![ROBOTO];
        for family in families(spec) {
            match family {
                Family::Default => {}
                Family::Serif | Family::Monospace => return false,
                Family::Named(name) => names.push(name),
            }
        }
        if names.len() == 1 && text.is_ascii() {
            return true;
        }
        let Some(own) = names.into_iter().map(|name| self.font(name)).collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        text.chars().all(|c| c.is_ascii() || has(&own, c))
    }

    fn font(&mut self, family: &str) -> Option<(Blob<u8>, CharmapIndex)> {
        let family = self.context.collection.family_by_name(family)?;
        let font = family.default_font()?;
        Some((font.load(Some(&mut self.context.source_cache))?, font.charmap_index()))
    }

    fn ask(&mut self, find: FindFont, spec: &TextSpec, text: &str, emoji: &[Range<usize>]) {
        let names = families(spec).filter_map(|family| match family {
            Family::Named(name) => Some(&**name),
            _ => None,
        });
        let own = once(ROBOTO).chain(names).filter_map(|name| self.font(name)).collect::<Vec<_>>();
        let mut at = 0;
        while let Some(letter) = text[at..].chars().next() {
            let mut end = at + letter.len_utf8();
            let part = emoji.iter().find(|part| part.contains(&at));
            let (family, weight, italic) = style_at(spec, at);
            let generic = match family {
                _ if part.is_some() => GenericFamily::Emoji,
                Family::Serif => GenericFamily::Serif,
                Family::Monospace => GenericFamily::Monospace,
                _ => GenericFamily::SansSerif,
            };
            let style = Style { generic, is_bold: weight >= 600.0, is_italic: italic };
            let is_known = letter.is_whitespace()
                || letter.is_control()
                || generic == GenericFamily::SansSerif && (letter.is_ascii() || has(&own, letter))
                || self.asked.contains(&(letter, style));
            if !is_known {
                let rest = part.map_or(at..text.len(), |part| at..part.end);
                let wish = FontWish { text: &text[rest.clone()], family, weight, italic };
                if let Some(font) = find(&wish) {
                    end = text.floor_char_boundary(at + font.len).clamp(end, rest.end);
                    self.add(font, generic);
                }
                self.asked.extend(text[at..end].chars().map(|c| (c, style)));
            }
            at = end;
        }
    }

    fn add(&mut self, font: SystemFont, generic: GenericFamily) {
        let is_same = |(file, index, _): &&_| (file, index) == (&font.file, &font.index);
        let family = match self.files.iter().find(is_same) {
            Some(&(_, _, family)) => family,
            None => {
                let Some(family) = self.load(&font) else { return };
                self.files.push((font.file, font.index, family));
                family
            }
        };
        let collection = &mut self.context.collection;
        if !collection.generic_families(generic).any(|other| other == family) {
            collection.append_generic_families(generic, once(family));
        }
    }

    fn load(&mut self, font: &SystemFont) -> Option<FamilyId> {
        let place = SourceKind::Path(font.file.as_path().into());
        let source = SourceInfo::new(SourceId::new(), place);
        let data = self.context.source_cache.get(&source)?;
        let family = |collection: &mut Collection, name: Option<&str>| {
            let name = FontInfoOverride { family_name: name, ..Default::default() };
            let families = collection.register_fonts(data.clone(), Some(name));
            let is_wanted = |(_, fonts): &(_, Vec<parley::fontique::FontInfo>)| {
                fonts.iter().any(|other| other.index() == font.index)
            };
            families.into_iter().find(is_wanted).map(|(id, _)| id)
        };
        let mut alone = empty();
        let id = family(&mut alone, None)?;
        let name = alone.family_name(id)?;
        let collection = &mut self.context.collection;
        let known = collection.family_id(name);
        let is_own = known.is_some_and(|known| self.files.iter().all(|(_, _, id)| *id != known));
        let other_name = is_own.then(|| format!("{name} of the system"));
        family(collection, other_name.as_deref())
    }
}

fn has(fonts: &[(Blob<u8>, CharmapIndex)], letter: char) -> bool {
    let glyph =
        |(data, index): &(Blob<u8>, CharmapIndex)| index.charmap(data.as_ref())?.map(letter);
    fonts.iter().any(|font| glyph(font).is_some_and(|glyph| glyph != 0))
}

fn families(spec: &TextSpec) -> impl Iterator<Item = &Family> {
    once(&spec.style.family).chain(spec.spans.iter().filter_map(|(_, span)| span.family.as_ref()))
}

fn style_at(spec: &TextSpec, at: usize) -> (&Family, f32, bool) {
    let base = (&spec.style.family, spec.style.weight, spec.style.italic);
    let spans = spec.spans.iter().filter(|(range, _)| range.contains(&at));
    spans.fold(base, |(family, weight, italic), (_, span)| {
        (
            span.family.as_ref().unwrap_or(family),
            span.weight.unwrap_or(weight),
            italic || span.italic,
        )
    })
}

pub(crate) fn emoji(text: &str) -> Vec<Range<usize>> {
    const JOINER: char = '\u{200d}';
    const WITH_COLORS: char = '\u{fe0f}';
    const WITHOUT_COLORS: char = '\u{fe0e}';
    let mut found: Vec<Range<usize>> = Vec::new();
    if text.is_ascii() {
        return found;
    }
    let mut letters = text.char_indices().peekable();
    while let Some((start, letter)) = letters.next() {
        let properties = Properties::get(letter);
        let is_emoji = match letters.peek() {
            Some((_, WITH_COLORS)) => properties.is_emoji(),
            Some((_, WITHOUT_COLORS)) => false,
            _ => properties.is_emoji_presentation() || properties.is_regional_indicator(),
        };
        if !is_emoji {
            continue;
        }
        let mut end = start + letter.len_utf8();
        while let Some((at, letter)) = letters.next_if(|(at, letter)| {
            matches!(letter, &JOINER | &WITH_COLORS | '\u{20e3}' | '\u{e0020}'..='\u{e007f}')
                || Properties::get(*letter).is_emoji_modifier()
                || text[..*at].ends_with(JOINER)
        }) {
            end = at + letter.len_utf8();
        }
        match found.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => found.push(start..end),
        }
    }
    found
}
