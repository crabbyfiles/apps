//! The quick panel: every command (Ctrl+Shift+P), and the colour themes, shown in the terminal
//! as you move through them.

use eframe::egui;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score};
use rivet_look::theme::Mode;

use super::*;
use rivet_look::keys;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QuickKind {
    Commands,
    Themes,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    NewTab,
    NewPane,
    NewWindow,
    Detach,
    MoveTo(egui::ViewportId),
    ClosePane,
    CloseTab,
    NextTab,
    PrevTab,
    NextPane,
    PrevPane,
    PaneForward,
    PaneBack,
    NextLayout,
    Layout(Layout),
    Zoom,
    Copy,
    Paste,
    SelectAll,
    Find,
    Clear,
    Bigger,
    Smaller,
    UsualSize,
    Themes,
    Theme(Mode),
    MenuBar,
    CopyOnSelect,
    Preferences,
    Keyboard,
    Commands,
    CloseWindow,
    Quit,
    MoveTabRight,
    MoveTabLeft,
    ScrollLineUp,
    ScrollLineDown,
    ScrollPageUp,
    ScrollPageDown,
    ScrollTop,
    ScrollBottom,
    FullScreen,
}

/// The command each key's action runs: a key, the menus and All Commands all reach
/// [TermApp::act].
const BINDINGS: &[(keys::Action, Cmd)] = &[
    (crate::keys::NEW_TAB, Cmd::NewTab),
    (crate::keys::NEW_PANE, Cmd::NewPane),
    (crate::keys::NEW_WINDOW, Cmd::NewWindow),
    (crate::keys::CLOSE_PANE, Cmd::ClosePane),
    (crate::keys::CLOSE_TAB, Cmd::CloseTab),
    (crate::keys::CLOSE_WINDOW, Cmd::CloseWindow),
    (crate::keys::QUIT, Cmd::Quit),
    (crate::keys::NEXT_TAB, Cmd::NextTab),
    (crate::keys::PREVIOUS_TAB, Cmd::PrevTab),
    (crate::keys::MOVE_TAB_RIGHT, Cmd::MoveTabRight),
    (crate::keys::MOVE_TAB_LEFT, Cmd::MoveTabLeft),
    (crate::keys::NEXT_PANE, Cmd::NextPane),
    (crate::keys::PREVIOUS_PANE, Cmd::PrevPane),
    (crate::keys::MOVE_PANE_FORWARD, Cmd::PaneForward),
    (crate::keys::MOVE_PANE_BACK, Cmd::PaneBack),
    (crate::keys::NEXT_LAYOUT, Cmd::NextLayout),
    (crate::keys::ZOOM_PANE, Cmd::Zoom),
    (crate::keys::COPY, Cmd::Copy),
    (crate::keys::PASTE, Cmd::Paste),
    (crate::keys::SELECT_ALL, Cmd::SelectAll),
    (crate::keys::FIND, Cmd::Find),
    (crate::keys::CLEAR_SCROLLBACK, Cmd::Clear),
    (crate::keys::SCROLL_LINE_UP, Cmd::ScrollLineUp),
    (crate::keys::SCROLL_LINE_DOWN, Cmd::ScrollLineDown),
    (crate::keys::SCROLL_PAGE_UP, Cmd::ScrollPageUp),
    (crate::keys::SCROLL_PAGE_DOWN, Cmd::ScrollPageDown),
    (crate::keys::SCROLL_TOP, Cmd::ScrollTop),
    (crate::keys::SCROLL_BOTTOM, Cmd::ScrollBottom),
    (crate::keys::BIGGER, Cmd::Bigger),
    (crate::keys::SMALLER, Cmd::Smaller),
    (crate::keys::USUAL_SIZE, Cmd::UsualSize),
    (crate::keys::ALL_COMMANDS, Cmd::Commands),
    (crate::keys::PREFERENCES, Cmd::Preferences),
    (crate::keys::KEYBOARD_SHORTCUTS, Cmd::Keyboard),
    (crate::keys::MENU_BAR, Cmd::MenuBar),
    (crate::keys::FULL_SCREEN, Cmd::FullScreen),
    (crate::keys::COLOR_THEME, Cmd::Themes),
];

struct Action {
    group: &'static str,
    label: String,
    keys: String,
    state: Option<bool>,
    cmd: Cmd,
}

impl TermApp {
    pub(crate) fn open_quick(&mut self, kind: QuickKind) {
        self.w.quick = Some((kind, QuickPanel::new()));
    }

    fn actions(&self) -> Vec<Action> {
        let layout = self.w.tabs.get(self.w.active).map(|t| t.layout).unwrap_or_default();
        let mut out = Vec::new();
        let mut add = |group, label: &str, state, cmd| out.push(Action { group, label: label.to_string(), keys: self.key_of(cmd), state, cmd });
        add("File", "New Tab", None, Cmd::NewTab);
        add("File", "New Pane", None, Cmd::NewPane);
        add("File", "New Window", None, Cmd::NewWindow);
        if self.w.panes() > 1 {
            add("File", "Detach Pane", None, Cmd::Detach);
        }
        for (vp, name) in self.window_names() {
            add("File", &format!("Move Pane To {name}"), None, Cmd::MoveTo(vp));
        }
        add("File", "Close Pane", None, Cmd::ClosePane);
        add("File", "Close Tab", None, Cmd::CloseTab);
        add("File", "Close Window", None, Cmd::CloseWindow);
        add("Go", "Next Tab", None, Cmd::NextTab);
        add("Go", "Previous Tab", None, Cmd::PrevTab);
        add("Go", "Next Pane", None, Cmd::NextPane);
        add("Go", "Previous Pane", None, Cmd::PrevPane);
        if self.w.tabs.get(self.w.active).is_some_and(|t| t.panes.len() > 1) {
            add("Layout", "Move Pane Forward", None, Cmd::PaneForward);
            add("Layout", "Move Pane Back", None, Cmd::PaneBack);
        }
        add("Layout", "Next Layout", None, Cmd::NextLayout);
        for l in Layout::ALL {
            add("Layout", l.name(), Some(layout == l), Cmd::Layout(l));
        }
        add("Layout", "Zoom Pane", Some(layout == Layout::One), Cmd::Zoom);
        add("Edit", "Copy", None, Cmd::Copy);
        add("Edit", "Paste", None, Cmd::Paste);
        add("Edit", "Select All", None, Cmd::SelectAll);
        add("Edit", "Find in Scrollback", None, Cmd::Find);
        add("Edit", "Clear Scrollback", None, Cmd::Clear);
        add("Edit", "Copy on Select", Some(self.s.copy_on_select), Cmd::CopyOnSelect);
        add("View", "Bigger Text", None, Cmd::Bigger);
        add("View", "Smaller Text", None, Cmd::Smaller);
        add("View", "Usual Text Size", None, Cmd::UsualSize);
        add("View", "Color Theme…", None, Cmd::Themes);
        add("View", "Menu Bar", Some(self.s.show_menubar), Cmd::MenuBar);
        add("Theme", "Follow System", Some(self.s.look.mode == Mode::System && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::System));
        add("Theme", "Light", Some(self.s.look.mode == Mode::Light && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Light));
        add("Theme", "Dark", Some(self.s.look.mode == Mode::Dark && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Dark));
        add("Edit", "Preferences", None, Cmd::Preferences);
        add("App", "Keyboard Shortcuts", None, Cmd::Keyboard);
        out
    }

    /// The key a command has now, as the menus show it.
    fn key_of(&self, cmd: Cmd) -> String {
        BINDINGS.iter().find(|(_, c)| *c == cmd).map(|(a, _)| self.s.keys.shown(a)).unwrap_or_default()
    }

    /// The keys pressed this frame, each running its command. Settings a key changes (the menu
    /// bar, a theme) are saved.
    pub(crate) fn key_presses(&mut self, ctx: &egui::Context) {
        let hits = self.s.keys.take(ctx, |_| true);
        if hits.is_empty() {
            return;
        }
        let before = self.s.clone();
        for id in hits {
            if let Some((_, c)) = BINDINGS.iter().find(|(a, _)| a.id == id) {
                self.act(*c);
            }
        }
        if self.s != before {
            self.s.save();
        }
    }

    /// Run a command chosen in All Commands, and save what it changed.
    fn run(&mut self, cmd: Cmd) {
        self.act(cmd);
        self.s.save();
        self.w.refocus = true;
    }

    fn act(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::NewTab => {
                let h = self.here();
                self.new_tab(h);
            }
            Cmd::NewPane => self.split(),
            Cmd::NewWindow => self.new_window(),
            Cmd::Detach => self.send_pane(Dest::NewWindow),
            Cmd::MoveTo(vp) => self.send_pane(Dest::Window(vp)),
            Cmd::ClosePane => {
                let f = self.w.tabs.get(self.w.active).map(|t| t.focus).unwrap_or(0);
                self.close_pane(self.w.active, f, false);
            }
            Cmd::CloseTab => self.close_tab(self.w.active, false),
            Cmd::NextTab => self.go_tab(1),
            Cmd::PrevTab => self.go_tab(-1),
            Cmd::NextPane => self.focus_pane(1),
            Cmd::PrevPane => self.focus_pane(-1),
            Cmd::PaneForward => self.move_pane(1),
            Cmd::PaneBack => self.move_pane(-1),
            Cmd::NextLayout => self.next_layout(),
            Cmd::Layout(l) => self.set_layout(l),
            Cmd::Zoom => self.toggle_zoom(),
            Cmd::Copy => self.copy(),
            Cmd::Paste => self.paste(),
            Cmd::SelectAll => self.select_all(),
            Cmd::Find => self.open_find(),
            Cmd::Clear => self.clear_scrollback(),
            Cmd::Bigger => self.zoom = (self.zoom + 1.0).min(30.0),
            Cmd::Smaller => self.zoom = (self.zoom - 1.0).max(-10.0),
            Cmd::UsualSize => self.zoom = 0.0,
            Cmd::Themes => self.open_quick(QuickKind::Themes),
            Cmd::Theme(m) => {
                self.s.look.mode = m;
                self.s.look.follow_desktop_colors = false;
            }
            Cmd::MenuBar => self.s.show_menubar = !self.s.show_menubar,
            Cmd::CopyOnSelect => self.s.copy_on_select = !self.s.copy_on_select,
            Cmd::Preferences => self.w.prefs_open = true,
            Cmd::Keyboard => {
                self.w.prefs_page = super::prefs::Page::Keyboard;
                self.w.prefs_open = true;
            }
            Cmd::Commands => self.open_quick(QuickKind::Commands),
            Cmd::CloseWindow => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::Quit => self.quit(false),
            Cmd::MoveTabRight => self.move_tab(1),
            Cmd::MoveTabLeft => self.move_tab(-1),
            Cmd::ScrollLineUp => self.scroll(view::Scroll::Delta(1)),
            Cmd::ScrollLineDown => self.scroll(view::Scroll::Delta(-1)),
            Cmd::ScrollPageUp => self.scroll(view::Scroll::PageUp),
            Cmd::ScrollPageDown => self.scroll(view::Scroll::PageDown),
            Cmd::ScrollTop => self.scroll(view::Scroll::Top),
            Cmd::ScrollBottom => self.scroll(view::Scroll::Bottom),
            Cmd::FullScreen => {
                let full = self.ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
        }
    }

    /// Draw the open quick panel, if any, and act on what's chosen.
    pub(crate) fn quick_panel(&mut self, ctx: &egui::Context) {
        let Some((kind, mut panel)) = self.w.quick.take() else { return };
        let q = panel.query.trim().to_string();
        let search = self.icon(ctx, &["edit-find-symbolic", "system-search-symbolic"], 18.0);
        let mut keep = true;
        match kind {
            QuickKind::Commands => {
                let mut ranked: Vec<(i32, Action)> = self.actions().into_iter().filter_map(|a| fuzzy_score(&a.label, &q).max(fuzzy_score(&format!("{} {}", a.group, a.label), &q).map(|v| v - 200)).map(|v| (v, a))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, a)| QuickRow::Command { group: a.group.to_string(), label: a.label.clone(), keys: a.keys.clone(), state: a.state }).collect();
                let text = QuickText { hint: "Run a command…", empty: "No matching commands", legend: "Up/Down choose   ·   Enter run   ·   Esc close", none: "" };
                match panel.show(ctx, "term-quick-commands", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, a)) = ranked.into_iter().nth(i) {
                            self.run(a.cmd);
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Themes => {
                let mut names: Vec<(String, &'static str)> = vec![(String::new(), "Rivet")];
                names.extend(rivet_look::schemes::SCHEMES.iter().filter(|s| s.dark).map(|s| (s.name.to_string(), "Dark")));
                names.extend(rivet_look::schemes::SCHEMES.iter().filter(|s| !s.dark).map(|s| (s.name.to_string(), "Light")));
                let shown = |n: &str| if n.is_empty() { "Follow the App's Colors".to_string() } else { n.to_string() };
                let mut ranked: Vec<(i32, usize)> = names.iter().enumerate().filter_map(|(i, (n, g))| fuzzy_score(&shown(n), &q).max(fuzzy_score(&format!("{g} {}", shown(n)), &q).map(|v| v - 200)).map(|v| (v, i))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let current = self.s.scheme.clone();
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, i)| QuickRow::Command { group: names[*i].1.to_string(), label: shown(&names[*i].0), keys: String::new(), state: Some(names[*i].0 == current) }).collect();
                let text = QuickText { hint: "Choose a color theme for the terminal…", empty: "No matching themes", legend: "Up/Down preview   ·   Enter choose   ·   Esc keep the current one", none: "" };
                let ev = panel.show(ctx, "term-quick-themes", &rows, &text, search.as_ref());
                let hi = ranked.get(panel.sel).map(|(_, i)| names[*i].0.clone());
                if self.scheme_preview != hi {
                    self.scheme_preview = hi;
                    ctx.request_repaint();
                }
                match ev {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, k)) = ranked.get(i) {
                            self.s.scheme = names[*k].0.clone();
                            self.s.save();
                        }
                        self.scheme_preview = None;
                        keep = false;
                    }
                    Some(QuickEvent::Close) => {
                        self.scheme_preview = None;
                        keep = false;
                    }
                    None => {}
                }
            }
        }
        if keep && self.w.quick.is_none() {
            self.w.quick = Some((kind, panel));
        } else if !keep {
            self.w.refocus = true;
        }
    }
}
