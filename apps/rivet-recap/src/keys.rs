//! Everything a key can do in Rivet Recap's window, each declared once: the menus, Quick
//! Actions, the Keyboard page and the keys themselves read these (rivet_look::keys). The ids are
//! written in the settings file (`keys.find_meeting=…`), so they never change.

use rivet_look::keys::{Action, Fixed, Scope};
use rivet_menu::standard;

const MEETING: &str = "Meeting";
const VIEW: &str = "View";
const WINDOW: &str = "Window";

pub const RECORD: Action = Action::new("record", "Record", MEETING, "");
pub const STOP: Action = Action::new("stop_recording", "Stop Recording", MEETING, "");
pub const FIND: Action = standard::QUICK_OPEN.titled("Find a Meeting…").group(MEETING);
pub const RENAME: Action = Action { scope: Scope::Window, ..standard::RENAME.group(MEETING) };
pub const OPEN_IN_NOTES: Action = Action::new("open_in_notes", "Open in Rivet Notes", MEETING, "");
pub const SHOW_IN_FILES: Action = Action::new("show_in_files", "Show in Files", MEETING, "");
pub const DELETE: Action = Action::new("delete_meeting", "Delete Meeting…", MEETING, "");

pub const SIDEBAR: Action = standard::SIDEBAR;
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Recap", WINDOW, "");
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W").group(WINDOW);
pub const QUIT: Action = standard::QUIT.group(WINDOW);

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[RECORD, STOP, FIND, RENAME, OPEN_IN_NOTES, SHOW_IN_FILES, DELETE, SIDEBAR, MENU_BAR, QUICK_ACTIONS, PREFERENCES, KEYBOARD_SHORTCUTS, ABOUT, CLOSE_WINDOW, QUIT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: WINDOW, label: "Close Preferences or a dialog", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::keys::{Keymap, Scope};

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_k_no_longer_finds_a_meeting() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&FIND), "Ctrl+P");
        let chord = rivet_look::keys::Chord::parse("Ctrl+K").unwrap();
        assert!(map.used_by(&chord, Scope::Window, "").is_none());
    }

    #[test]
    fn ctrl_w_closes_the_window_and_ctrl_q_quits() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&CLOSE_WINDOW), "Ctrl+W");
        assert_eq!(map.text(&QUIT), "Ctrl+Q");
        assert_eq!(RENAME.scope, Scope::Window, "F2 renames while the notes have the keyboard too");
    }
}
