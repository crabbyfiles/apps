//! Everything a key can do in Rivet Bookmarks, each declared once: the menus, the Keyboard page,
//! Quick Actions and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.add_link=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const ADD_LINK: Action = Action::new("add_link", "Add Link", "Bookmarks", "Ctrl+N");
pub const ADD_GROUP: Action = Action::new("add_group", "Add Group", "Bookmarks", "");
pub const EDIT_LINK: Action = Action::new("edit_link", "Edit Link…", "Bookmarks", "F2").browse();
pub const REMOVE_LINK: Action = Action::new("remove_link", "Remove Link", "Bookmarks", "Delete").browse();
pub const IMPORT: Action = Action::new("import", "Import Bookmarks File…", "Bookmarks", "");
pub const EXPORT: Action = Action::new("export", "Export for a Browser…", "Bookmarks", "");
pub const OPEN_START_PAGE: Action = Action::new("open_start_page", "Open the Start Page", "Bookmarks", "");
pub const PREFERENCES: Action = standard::PREFERENCES.group("Bookmarks");
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W").group("Bookmarks");
pub const QUIT: Action = standard::QUIT.group("Bookmarks");

pub const QUICK_OPEN: Action = standard::QUICK_OPEN.titled("Find a Bookmark…").group("View");
pub const FIND: Action = standard::FIND.titled("Search").group("View");
pub const MENU_BAR: Action = standard::MENU_BAR.group("View");

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Bookmarks", "Help", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[ADD_LINK, ADD_GROUP, EDIT_LINK, REMOVE_LINK, IMPORT, EXPORT, OPEN_START_PAGE, PREFERENCES, CLOSE_WINDOW, QUIT, QUICK_OPEN, FIND, MENU_BAR, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Bookmarks", label: "Open the selected bookmark", keys: "Enter" }, Fixed { group: "Bookmarks", label: "Move between bookmarks", keys: "Arrow keys" }, Fixed { group: "View", label: "Clear the search", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_w_and_ctrl_q_are_new_and_ctrl_p_stays_quick_open() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&CLOSE_WINDOW), "Ctrl+W");
        assert_eq!(map.text(&QUIT), "Ctrl+Q");
        assert_eq!(map.text(&QUICK_OPEN), "Ctrl+P");
        assert_eq!(map.text(&QUICK_ACTIONS), "Ctrl+Shift+P");
    }
}
