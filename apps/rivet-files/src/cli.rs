//! Command-line help.

pub fn usage() -> String {
    format!(
        "\
Rivet Files {version}: the file manager your friends will want

Usage: rivet-files [OPTIONS] [FOLDER]
       rivet-files mcp

With no FOLDER, Rivet opens the last place you were. A path, ~, or a file:// URL opens that folder.
`rivet-files mcp` gives AI assistants tools to list, move, copy, trash and open files, over standard
input and output (MCP), with no window. To open a folder called mcp, use rivet-files ./mcp.

Options:
  -h, --help                  Show this help and exit
  -V, --version               Print the version and exit
      --home                  Open the home folder
      --view MODE             Start in icons, list, compact or columns view
      --tree                  Show the sidebar as a folder tree
      --hide-menubar          Start with the menu bar hidden
      --decorations           Use the desktop's title bar
      --no-decorations        Use Rivet's own title bar
      --csd                   Same as --no-decorations
      --screenshot FILE.png   Save a picture of the window and exit
                              (--screenshot=FILE.png also works)
      --measure SECS          Open a window and exit after SECS seconds (default 15)
      --bench [FOLDER...]     Time folder reads without a window, then exit
      --export-icons [DIR]    Write the logo icons and exit (default: data/icons)
      --install-desktop-entry Add Rivet to the app launcher and exit
      --file-picker on|off|status
                              Make Rivet the file picker other apps use, stop, or show which one is
      --portal                Run the file picker service (the session bus starts this)
      --pick                  Show one picker window for a request read from stdin
",
        version = env!("CARGO_PKG_VERSION"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_lists_every_option() {
        let help = usage();
        for flag in [
            "-h",
            "--help",
            "-V",
            "--version",
            "--home",
            "--view",
            "--tree",
            "--hide-menubar",
            "--decorations",
            "--no-decorations",
            "--csd",
            "--screenshot",
            "--measure",
            "--bench",
            "--export-icons",
            "--install-desktop-entry",
            "--file-picker",
            "--portal",
            "--pick",
            "rivet-files mcp",
        ] {
            assert!(help.contains(flag), "help omits {flag}");
        }
        assert!(help.contains("default 15"));
        assert!(help.contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn readme_stays_in_sync_with_help() {
        let readme = include_str!("../README.md");
        assert!(readme.contains("The file manager your friends will want."), "tagline has a double space or changed");
        assert!(!readme.contains("The  file"));
        for flag in [
            "--help",
            "--version",
            "--home",
            "--view",
            "--tree",
            "--hide-menubar",
            "--decorations",
            "--no-decorations",
            "--csd",
            "--screenshot",
            "--measure",
            "--bench",
            "--export-icons",
            "--install-desktop-entry",
            "--file-picker",
            "--portal",
            "--pick",
            "rivet-files mcp",
        ] {
            assert!(readme.contains(flag), "README omits {flag}");
        }
        assert!(readme.contains("libxkbcommon-x11-0"));
        assert!(readme.contains("libxcb-xkb1"));
        assert!(readme.contains("libxkbcommon0"));
        for word in ["Behaviour", "organise", "Customise", "Maximise", "colour", "cancelled", "maximise"] {
            assert!(!readme.contains(word), "README contains {word}");
        }
        let changes = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/changes")).into_iter().flatten().flatten().map(|e| std::fs::read_to_string(e.path()).unwrap_or_default());
        for (label, text) in [("CHANGELOG", include_str!("../CHANGELOG.md").to_string()), ("desktop entry", include_str!("../data/rivet-files.desktop").to_string())].into_iter().chain(changes.map(|t| ("changes/ fragment", t))) {
            for word in ["Behaviour", "organise", "Customise", "Maximise", "colour", "cancelled", "maximise", "recoloured", "Customisable"] {
                assert!(!text.contains(word), "{label} contains {word}");
            }
        }
    }
}
