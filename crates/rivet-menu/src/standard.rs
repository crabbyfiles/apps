//! The actions most apps have, with their standard ids, words and keys, so
//! an app uses these instead of typing them again. An app whose kind has its own convention
//! changes one with [Action::keys], [Action::titled] or [Action::group]:
//!
//! ```ignore
//! const NEW_TAB: Action = standard::NEW_TAB.keys("Ctrl+Shift+T"); // Terminal
//! ```

use rivet_look::keys::Action;

pub const QUICK_OPEN: Action = Action::new("quick_open", "Quick Open", "Go", "Ctrl+P");
pub const QUICK_ACTIONS: Action = Action::new("quick_actions", "Quick Actions", "Window", "Ctrl+Shift+P");
pub const PREFERENCES: Action = Action::new("preferences", "Preferences", "Window", "Ctrl+,");
pub const KEYBOARD_SHORTCUTS: Action = Action::new("keyboard_shortcuts", "Keyboard Shortcuts", "Window", "F1, Ctrl+?");
pub const MENU_BAR: Action = Action::new("menu_bar", "Menu Bar", "Window", "Ctrl+M");
pub const SIDEBAR: Action = Action::new("sidebar", "Sidebar", "View", "F9");
pub const FULL_SCREEN: Action = Action::new("full_screen", "Full Screen", "View", "F11");
pub const ZEN: Action = Action::new("zen", "Zen Mode", "View", "F12");
pub const ZOOM_IN: Action = Action::new("zoom_in", "Zoom In", "View", "Ctrl+=, Ctrl++");
pub const ZOOM_OUT: Action = Action::new("zoom_out", "Zoom Out", "View", "Ctrl+-");
pub const ZOOM_RESET: Action = Action::new("zoom_reset", "Usual Size", "View", "Ctrl+0");
pub const RELOAD: Action = Action::new("reload", "Reload", "View", "F5");

pub const FIND: Action = Action::new("find", "Find", "Edit", "Ctrl+F");
pub const FIND_NEXT: Action = Action::new("find_next", "Find Next", "Edit", "F3");
pub const FIND_PREVIOUS: Action = Action::new("find_previous", "Find Previous", "Edit", "Shift+F3");
pub const REPLACE: Action = Action::new("replace", "Replace", "Edit", "Ctrl+H");
pub const UNDO: Action = Action::new("undo", "Undo", "Edit", "Ctrl+Z");
pub const REDO: Action = Action::new("redo", "Redo", "Edit", "Ctrl+Shift+Z, Ctrl+Y");
pub const SELECT_ALL: Action = Action::new("select_all", "Select All", "Edit", "Ctrl+A").browse();
pub const RENAME: Action = Action::new("rename", "Rename", "Edit", "F2").browse();
pub const TRASH: Action = Action::new("trash", "Move to Trash", "Edit", "Delete").browse();
pub const DELETE: Action = Action::new("delete", "Delete Permanently", "Edit", "Shift+Delete").browse();
pub const PROPERTIES: Action = Action::new("properties", "Properties", "File", "Alt+Enter");

pub const NEW_WINDOW: Action = Action::new("new_window", "New Window", "File", "Ctrl+Shift+N");
pub const NEW_FOLDER: Action = Action::new("new_folder", "New Folder", "File", "Ctrl+Shift+N");
pub const OPEN: Action = Action::new("open", "Open", "File", "Ctrl+O");
pub const OPEN_FOLDER: Action = Action::new("open_folder", "Open Folder", "File", "Ctrl+Shift+O");
pub const SAVE: Action = Action::new("save", "Save", "File", "Ctrl+S");
pub const SAVE_AS: Action = Action::new("save_as", "Save As", "File", "Ctrl+Shift+S");
pub const SAVE_ALL: Action = Action::new("save_all", "Save All", "File", "Ctrl+Alt+S");
pub const CLOSE_WINDOW: Action = Action::new("close_window", "Close Window", "File", "");
pub const QUIT: Action = Action::new("quit", "Quit", "File", "Ctrl+Q");

pub const NEW_TAB: Action = Action::new("new_tab", "New Tab", "Tabs", "Ctrl+T");
pub const CLOSE_TAB: Action = Action::new("close_tab", "Close Tab", "Tabs", "Ctrl+W");
pub const REOPEN_TAB: Action = Action::new("reopen_tab", "Reopen Closed Tab", "Tabs", "Ctrl+Shift+T");
pub const NEXT_TAB: Action = Action::new("next_tab", "Next Tab", "Tabs", "Ctrl+PgDn, Ctrl+Tab");
pub const PREVIOUS_TAB: Action = Action::new("previous_tab", "Previous Tab", "Tabs", "Ctrl+PgUp, Ctrl+Shift+Tab");
pub const MOVE_TAB_RIGHT: Action = Action::new("move_tab_right", "Move Tab Right", "Tabs", "Ctrl+Shift+PgDn");
pub const MOVE_TAB_LEFT: Action = Action::new("move_tab_left", "Move Tab Left", "Tabs", "Ctrl+Shift+PgUp");
pub const NEW_PANE: Action = Action::new("new_pane", "New Pane", "Panes", "Ctrl+Shift+Enter");
pub const NEXT_PANE: Action = Action::new("next_pane", "Next Pane", "Panes", "F6");
pub const PREVIOUS_PANE: Action = Action::new("previous_pane", "Previous Pane", "Panes", "Shift+F6");
pub const CLOSE_PANE: Action = Action::new("close_pane", "Close Pane", "Panes", "Ctrl+Shift+W");
pub const MOVE_PANE_FORWARD: Action = Action::new("move_pane_forward", "Move Pane Forward", "Panes", "Ctrl+Alt+Shift+.");
pub const MOVE_PANE_BACK: Action = Action::new("move_pane_back", "Move Pane Back", "Panes", "Ctrl+Alt+Shift+,");

pub const BACK: Action = Action::new("back", "Back", "Go", "Alt+Left");
pub const FORWARD: Action = Action::new("forward", "Forward", "Go", "Alt+Right");
pub const UP: Action = Action::new("up", "Open Parent", "Go", "Alt+Up");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_actions_read() {
        let all = [
            QUICK_OPEN,
            QUICK_ACTIONS,
            PREFERENCES,
            KEYBOARD_SHORTCUTS,
            MENU_BAR,
            SIDEBAR,
            FULL_SCREEN,
            ZEN,
            ZOOM_IN,
            ZOOM_OUT,
            ZOOM_RESET,
            RELOAD,
            FIND,
            FIND_NEXT,
            FIND_PREVIOUS,
            REPLACE,
            UNDO,
            REDO,
            SELECT_ALL,
            RENAME,
            TRASH,
            DELETE,
            PROPERTIES,
            NEW_WINDOW,
            OPEN,
            OPEN_FOLDER,
            SAVE,
            SAVE_AS,
            SAVE_ALL,
            CLOSE_WINDOW,
            QUIT,
            NEW_TAB,
            CLOSE_TAB,
            REOPEN_TAB,
            NEXT_TAB,
            PREVIOUS_TAB,
            MOVE_TAB_RIGHT,
            MOVE_TAB_LEFT,
            NEW_PANE,
            NEXT_PANE,
            PREVIOUS_PANE,
            CLOSE_PANE,
            MOVE_PANE_FORWARD,
            MOVE_PANE_BACK,
            BACK,
            FORWARD,
            UP,
        ];
        assert_eq!(rivet_look::keys::check(&all), Vec::<String>::new());
        assert!(rivet_look::keys::check(&[NEW_WINDOW, NEW_FOLDER]).len() == 1, "an app keeps one of the two on Ctrl+Shift+N");
    }
}
