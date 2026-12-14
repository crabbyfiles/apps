//! Colored headings (Preferences → Appearance): each level a color from the desktop's palette and
//! accent, so they change with the wallpaper as everything else does, made to read at WCAG AA
//! on the note's page.

use eframe::egui::Color32;
use rivet_look::builtin_icons::{derive_secondary, derive_tertiary};
use rivet_look::palette::{Palette, mix};
use rivet_look::theme::contrast;

/// WCAG AA for text.
pub(super) const AA: f32 = 4.5;

/// H1 to H6: the accent, the tertiary and the secondary color, then the same three a step toward
/// the text color. The secondary and tertiary are the palette's when it has them, else worked
/// out from the accent as Rivet's icons do. Each is moved toward the text color until it reads at
/// AA on every one of `pages`.
pub(super) fn colors(pal: Option<&Palette>, accent: Color32, text: Color32, pages: &[Color32]) -> [Color32; 6] {
    let secondary = pal.and_then(|p| p.secondary).unwrap_or_else(|| derive_secondary(accent));
    let tertiary = pal.and_then(|p| p.tertiary).unwrap_or_else(|| derive_tertiary(accent));
    let base = [accent, tertiary, secondary, mix(accent, text, 0.4), mix(tertiary, text, 0.45), mix(secondary, text, 0.5)];
    base.map(|c| readable(c, text, pages))
}

/// `c`, moved toward `text` a tenth at a time until it reads at AA on every page.
fn readable(c: Color32, text: Color32, pages: &[Color32]) -> Color32 {
    let reads = |c: Color32| pages.iter().all(|p| contrast(c, *p) >= AA);
    (0..=10).map(|k| mix(c, text, k as f32 / 10.0)).find(|c| reads(*c)).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: (Color32, [Color32; 2]) = (Color32::from_rgb(0xe8, 0xe0, 0xe6), [Color32::from_rgb(0x1d, 0x14, 0x1b), Color32::from_rgb(0x26, 0x1d, 0x24)]);
    const LIGHT: (Color32, [Color32; 2]) = (Color32::from_rgb(0x24, 0x1a, 0x21), [Color32::from_rgb(0xfb, 0xf3, 0xf6), Color32::from_rgb(0xf3, 0xe6, 0xec)]);

    #[test]
    fn every_level_reads_at_aa_in_dark_and_light_with_any_accent() {
        for accent in [Color32::from_rgb(0xd5, 0x3f, 0x8c), Color32::from_rgb(0x3b, 0x82, 0xf6), Color32::from_rgb(0xf5, 0xd0, 0x20), Color32::from_rgb(0x22, 0xc5, 0x5e), Color32::from_gray(128)] {
            for (text, pages) in [DARK, LIGHT] {
                for (i, c) in colors(None, accent, text, &pages).iter().enumerate() {
                    for p in pages {
                        assert!(contrast(*c, p) >= AA, "H{} {c:?} on {p:?} with accent {accent:?}: {}", i + 1, contrast(*c, p));
                    }
                }
            }
        }
    }

    #[test]
    fn the_colors_come_from_the_palette() {
        let (text, pages) = DARK;
        let pal = Palette { accent: Some(Color32::from_rgb(0xff, 0xb0, 0xcc)), secondary: Some(Color32::from_rgb(0xd8, 0xbd, 0xc6)), tertiary: Some(Color32::from_rgb(0xf0, 0xbc, 0x95)), ..Default::default() };
        let accent = pal.accent.unwrap();
        let h = colors(Some(&pal), accent, text, &pages);
        // Light enough on the dark page already, so each is the palette's own.
        assert_eq!(h[0], accent);
        assert_eq!(h[1], pal.tertiary.unwrap());
        assert_eq!(h[2], pal.secondary.unwrap());
        assert_eq!(h[3], mix(accent, text, 0.4));
        // Another wallpaper, other headings.
        let other = Palette { accent: Some(Color32::from_rgb(0x9c, 0xca, 0xff)), secondary: Some(Color32::from_rgb(0xbb, 0xc7, 0xdb)), tertiary: Some(Color32::from_rgb(0xd6, 0xbe, 0xe4)), ..Default::default() };
        let h2 = colors(Some(&other), other.accent.unwrap(), text, &pages);
        assert!(h.iter().zip(&h2).all(|(a, b)| a != b));
        // Without a palette's own secondary and tertiary, they're worked out from the accent.
        let bare = Palette { accent: Some(accent), ..Default::default() };
        let h3 = colors(Some(&bare), accent, text, &pages);
        assert_eq!(h3[1], readable(derive_tertiary(accent), text, &pages));
        assert_eq!(h3[2], readable(derive_secondary(accent), text, &pages));
    }

    #[test]
    fn a_color_too_faint_is_moved_toward_the_text_until_it_reads() {
        let (text, pages) = LIGHT;
        let pale = Color32::from_rgb(0xff, 0xe0, 0xf0);
        let c = readable(pale, text, &pages);
        assert_ne!(c, pale);
        assert!(pages.iter().all(|p| contrast(c, *p) >= AA));
        assert_ne!(c, text, "it keeps some of its color");
    }
}
