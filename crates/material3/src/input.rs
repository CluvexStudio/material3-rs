use material3_ui::{CursorIcon, Key, KeyEvent, Modifiers, PointerButton};
use winit::event::{ElementState, MouseButton};
use winit::keyboard::{self, KeyCode, ModifiersState, NamedKey, PhysicalKey};

pub fn modifiers(state: ModifiersState) -> Modifiers {
    Modifiers {
        shift: state.shift_key(),
        ctrl: state.control_key(),
        alt: state.alt_key(),
        meta: state.super_key(),
    }
}

pub fn button(button: MouseButton) -> Option<PointerButton> {
    match button {
        MouseButton::Left => Some(PointerButton::Primary),
        MouseButton::Right => Some(PointerButton::Secondary),
        MouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

pub fn key(event: &winit::event::KeyEvent, modifiers: Modifiers) -> KeyEvent {
    let key = match &event.logical_key {
        keyboard::Key::Named(named) => match named {
            NamedKey::Enter => Key::Enter,
            NamedKey::Tab => Key::Tab,
            NamedKey::Space => Key::Space,
            NamedKey::Escape | NamedKey::BrowserBack | NamedKey::GoBack => Key::Escape,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::ArrowLeft => Key::Left,
            NamedKey::ArrowRight => Key::Right,
            NamedKey::ArrowUp => Key::Up,
            NamedKey::ArrowDown => Key::Down,
            NamedKey::Home => Key::Home,
            NamedKey::End => Key::End,
            NamedKey::PageUp => Key::PageUp,
            NamedKey::PageDown => Key::PageDown,
            _ => Key::Other,
        },
        keyboard::Key::Character(text) => {
            let typed = text.chars().next().and_then(|c| c.to_lowercase().next());
            let latin = match event.physical_key {
                PhysicalKey::Code(code) if modifiers.command() => latin(code),
                _ => None,
            };
            match (typed, latin) {
                (Some(c), Some(latin)) if !c.is_ascii() => Key::Char(latin),
                (Some(c), _) => Key::Char(c),
                _ => Key::Other,
            }
        }
        _ => Key::Other,
    };
    let is_text = |text: &&str| !text.chars().any(char::is_control);
    KeyEvent {
        key,
        pressed: event.state == ElementState::Pressed,
        repeat: event.repeat,
        modifiers,
        text: event.text.as_deref().filter(is_text).map(Into::into),
    }
}

fn latin(code: KeyCode) -> Option<char> {
    use KeyCode::*;
    const KEYS: [KeyCode; 36] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1, Digit2,
        Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    let index = KEYS.iter().position(|key| *key == code)?;
    Some(b"abcdefghijklmnopqrstuvwxyz0123456789"[index] as char)
}

pub fn cursor(icon: CursorIcon) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as C;
    match icon {
        CursorIcon::Default => C::Default,
        CursorIcon::Pointer => C::Pointer,
        CursorIcon::Text => C::Text,
        CursorIcon::Grab => C::Grab,
        CursorIcon::Grabbing => C::Grabbing,
        CursorIcon::ResizeHorizontal => C::EwResize,
        CursorIcon::ResizeVertical => C::NsResize,
        CursorIcon::NotAllowed => C::NotAllowed,
    }
}
