//! Keyboard shortcuts matched by their exact modifiers.
//!
//! egui's `consume_key` and `consume_shortcut` ignore an extra Shift or Alt, so a Ctrl+P check
//! also takes Ctrl+Shift+P unless it runs after it. [`take`] takes a key only with exactly the
//! modifiers asked for, so the order of the checks no longer decides which shortcut wins.

use eframe::egui::{self, Key, Modifiers};

/// Takes a press of `key` with exactly `mods` held (Ctrl and Command count as one), so it isn't
/// seen again this frame. Keys most layouts type with Shift (+, ?, :, !, |, { and }) are also taken
/// with Shift held when `mods` has no Shift.
pub fn take(i: &mut egui::InputState, mods: Modifiers, key: Key) -> bool {
    let at = i.events.iter().position(|e| matches!(e, egui::Event::Key { key: k, pressed: true, modifiers, .. } if *k == key && matches(*modifiers, mods, key)));
    at.map(|at| i.events.remove(at)).is_some()
}

/// Whether `held` is `mods` exactly, for `key`.
pub fn matches(held: Modifiers, mods: Modifiers, key: Key) -> bool {
    let held = if !mods.shift && typed_with_shift(key) { Modifiers { shift: false, ..held } } else { held };
    held.matches_exact(mods)
}

fn typed_with_shift(key: Key) -> bool {
    matches!(key, Key::Plus | Key::Questionmark | Key::Colon | Key::Exclamationmark | Key::Pipe | Key::OpenCurlyBracket | Key::CloseCurlyBracket)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: Key, modifiers: Modifiers) -> egui::InputState {
        let mut i = egui::InputState::default();
        i.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
        i
    }

    const CTRL: Modifiers = Modifiers::COMMAND;
    const CTRL_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::COMMAND };

    #[test]
    fn a_plain_shortcut_leaves_the_shifted_one() {
        let mut i = press(Key::P, CTRL_SHIFT);
        assert!(!take(&mut i, CTRL, Key::P));
        assert!(take(&mut i, CTRL_SHIFT, Key::P));
        assert!(!take(&mut i, CTRL_SHIFT, Key::P), "taken once");
        let mut i = press(Key::R, Modifiers::SHIFT);
        assert!(!take(&mut i, Modifiers::NONE, Key::R));
        assert!(take(&mut i, Modifiers::SHIFT, Key::R));
        let mut i = press(Key::Tab, CTRL_SHIFT);
        assert!(!take(&mut i, CTRL, Key::Tab));
    }

    #[test]
    fn a_shifted_shortcut_leaves_the_plain_one() {
        let mut i = press(Key::P, CTRL);
        assert!(!take(&mut i, CTRL_SHIFT, Key::P));
        assert!(!take(&mut i, Modifiers::NONE, Key::P));
        assert!(take(&mut i, CTRL, Key::P));
    }

    #[test]
    fn alt_counts_too() {
        let mut i = press(Key::N, Modifiers { alt: true, ..CTRL });
        assert!(!take(&mut i, CTRL, Key::N));
        assert!(take(&mut i, Modifiers { alt: true, ..CTRL }, Key::N));
    }

    #[test]
    fn plus_is_typed_with_shift_on_many_layouts() {
        let mut i = press(Key::Plus, CTRL_SHIFT);
        assert!(take(&mut i, CTRL, Key::Plus));
        let mut i = press(Key::Equals, CTRL_SHIFT);
        assert!(!take(&mut i, CTRL, Key::Equals));
    }
}
