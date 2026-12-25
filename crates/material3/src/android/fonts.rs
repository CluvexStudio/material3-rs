use std::ffi::{CStr, CString, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::sync::{Mutex, OnceLock};

use material3_ui::{Family, FontWish, Fonts, SystemFont};

use super::lock;

type Pointer = *mut c_void;

unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> Pointer;
    fn dlsym(library: Pointer, name: *const c_char) -> Pointer;
}

struct System {
    create: unsafe extern "C" fn() -> Pointer,
    destroy: unsafe extern "C" fn(Pointer),
    set_style: unsafe extern "C" fn(Pointer, u16, bool),
    set_locales: unsafe extern "C" fn(Pointer, *const c_char),
    find: unsafe extern "C" fn(Pointer, *const c_char, *const u16, u32, *mut u32) -> Pointer,
    file: unsafe extern "C" fn(Pointer) -> *const c_char,
    index: unsafe extern "C" fn(Pointer) -> usize,
    close: unsafe extern "C" fn(Pointer),
}

static SYSTEM: OnceLock<System> = OnceLock::new();

static LANGUAGE: Mutex<Option<CString>> = Mutex::new(None);

pub fn start() {
    if let Some(system) = System::new() {
        _ = SYSTEM.set(system);
        Fonts::find_with(find);
    }
}

pub fn set_language(tag: &str) {
    *lock(&LANGUAGE) = CString::new(tag).ok();
}

fn find(wish: &FontWish<'_>) -> Option<SystemFont> {
    let family = match wish.family {
        Family::Serif => c"serif",
        Family::Monospace => c"monospace",
        _ => c"sans-serif",
    };
    let language = lock(&LANGUAGE).clone().unwrap_or_default();
    SYSTEM.get()?.find(wish, family, &language)
}

impl System {
    fn new() -> Option<Self> {
        const RTLD_NOW: c_int = 2;
        let library = unsafe { dlopen(c"libandroid.so".as_ptr(), RTLD_NOW) };
        if library.is_null() {
            return None;
        }
        unsafe {
            Some(Self {
                create: function(library, c"AFontMatcher_create")?,
                destroy: function(library, c"AFontMatcher_destroy")?,
                set_style: function(library, c"AFontMatcher_setStyle")?,
                set_locales: function(library, c"AFontMatcher_setLocales")?,
                find: function(library, c"AFontMatcher_match")?,
                file: function(library, c"AFont_getFontFilePath")?,
                index: function(library, c"AFont_getCollectionIndex")?,
                close: function(library, c"AFont_close")?,
            })
        }
    }

    fn find(&self, wish: &FontWish<'_>, family: &CStr, language: &CStr) -> Option<SystemFont> {
        let units: Vec<u16> = wish.text.encode_utf16().collect();
        if units.is_empty() {
            return None;
        }
        let mut len = 0;
        let (file, index) = unsafe {
            let matcher = (self.create)();
            (self.set_style)(matcher, wish.weight.clamp(1.0, 1000.0) as u16, wish.italic);
            (self.set_locales)(matcher, language.as_ptr());
            let text = units.as_ptr();
            let font = (self.find)(matcher, family.as_ptr(), text, units.len() as u32, &mut len);
            let file = CStr::from_ptr((self.file)(font)).to_owned();
            let index = (self.index)(font);
            (self.close)(font);
            (self.destroy)(matcher);
            (file, index)
        };
        let mut rest = len as usize;
        let covered = wish.text.chars().take_while(|c| {
            let fits = rest >= c.len_utf16();
            rest = rest.saturating_sub(c.len_utf16());
            fits
        });
        Some(SystemFont {
            len: covered.map(char::len_utf8).sum(),
            file: OsStr::from_bytes(file.to_bytes()).into(),
            index: index as u32,
        })
    }
}

unsafe fn function<T: Copy>(library: Pointer, name: &CStr) -> Option<T> {
    unsafe {
        let address = dlsym(library, name.as_ptr());
        (!address.is_null()).then(|| std::mem::transmute_copy(&address))
    }
}
