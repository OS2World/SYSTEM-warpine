// SPDX-License-Identifier: GPL-3.0-or-later
//! Inline preedit (ADR-0197): the text an input method is composing (SDL's
//! `TextEditing`), shown at the focused text control's caret until it is
//! committed (`TextInput`, which becomes `WM_CHAR` as before) or given up.
//! Programs see nothing of it: it is drawn over the window, as the GUI
//! thread's overlay.
//!
//! The state is pure (the clearing rules are unit-tested); the picture is
//! drawn on a [`Canvas`], in pels or at the display scale.

use super::canvas::Canvas;
use super::font::{self, FontSpec};

/// The longest composition kept, in characters (an input method's
/// composition is a word or a phrase; Warpine's own bound).
pub const MAX_COMPOSITION_CHARS: usize = 256;

/// The composition's colours when the control gives none: the text and its
/// underlines on the background an entry field has (Warpine's own,
/// unverified). A text control's own colours are used when it has a caret
/// (round six); a VIO window's are [`VIO_COLORS`].
pub const TEXT_COLOR: u32 = 0x0000_0000;
pub const BACKGROUND_COLOR: u32 = 0x00FF_FFFF;
/// A VIO window's composition: the default cell attribute 0x07, light grey
/// on black (Warpine's own, unverified).
pub const VIO_COLORS: (u32, u32) = (0x00AA_AAAA, 0x0000_0000);
/// Room around the text: below for the underline, beside for the cursor.
const UNDERLINE_GAP: i32 = 1;
const SELECTED_UNDERLINE: i32 = 2;
const CURSOR_WIDTH: i32 = 1;

/// The text being composed for window `hwnd` (the focus window when it
/// began), its cursor and its selected part, in characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composition {
    pub hwnd: u32,
    pub text: String,
    /// The composing cursor, a character index (0 to the text's length).
    pub cursor: usize,
    /// How many characters from the cursor are selected (the input
    /// method's current segment); 0 for none.
    pub selected: usize,
}

impl Composition {
    /// SDL's `TextEditing(text, start, length)` for window `hwnd`: `None`
    /// for an empty text (the composition given up). `start` and `length`
    /// are clamped to the text; a text past [`MAX_COMPOSITION_CHARS`] is cut.
    pub fn from_editing(hwnd: u32, text: &str, start: i32, length: i32) -> Option<Composition> {
        let text: String = text.chars().filter(|c| !c.is_control()).take(MAX_COMPOSITION_CHARS).collect();
        if text.is_empty() { return None; }
        let n = text.chars().count();
        // SDL gives -1 for "no cursor": at the end.
        let cursor = usize::try_from(start).map_or(n, |s| s.min(n));
        let selected = usize::try_from(length).map_or(0, |l| l.min(n - cursor));
        Some(Composition { hwnd, text, cursor, selected })
    }

    /// The picture in `face`, at `dp` host pixels a pel: `(width, height)`
    /// in pels and the pixels (`round(w·dp)` × `round(h·dp)`, rows from the
    /// top). The text with a one-pel underline, the selected part's two
    /// pels thick, and the composing cursor as a one-pel bar.
    pub fn render(&self, face: FontSpec, dp: f64) -> ((i32, i32), Vec<u32>) {
        self.render_in(face, (TEXT_COLOR, BACKGROUND_COLOR), dp)
    }

    /// [`Self::render`] in colours `(text, background)`: a text control's
    /// own, or a VIO window's.
    pub fn render_in(&self, face: FontSpec, (fg, bg): (u32, u32), dp: f64) -> ((i32, i32), Vec<u32>) {
        let m = font::metrics(face);
        let (w, h) = self.size(face);
        let probe = Canvas::new(&mut [], 1, dp);
        let (pw, ph) = (probe.g(w).max(1) as usize, probe.g(h).max(1) as usize);
        let mut px = vec![bg; pw * ph];
        let cv = &mut Canvas::new(&mut px, pw, dp);
        cv.text(0, 0, &self.text, fg, face);
        let x_at = |chars: usize| font::text_width(&self.text.chars().take(chars).collect::<String>(), face);
        let line = m.line_height + UNDERLINE_GAP;
        cv.fill_rect(0, line, x_at(self.text.chars().count()), line + 1, fg);
        if self.selected > 0 {
            cv.fill_rect(x_at(self.cursor), line, x_at(self.cursor + self.selected), line + SELECTED_UNDERLINE, fg);
        }
        let cx = x_at(self.cursor);
        cv.fill_rect(cx, 0, cx + CURSOR_WIDTH, m.line_height, fg);
        ((w, h), px)
    }

    /// The picture's size in pels.
    pub fn size(&self, face: FontSpec) -> (i32, i32) {
        let m = font::metrics(face);
        (font::text_width(&self.text, face) + CURSOR_WIDTH, m.line_height + UNDERLINE_GAP + SELECTED_UNDERLINE)
    }
}

/// What a new focus window `focus` does to composition `c`: one begun for
/// another window is given up (the input method's text was meant for it).
pub fn keep_for_focus(c: Option<Composition>, focus: u32) -> Option<Composition> {
    c.filter(|c| c.hwnd == focus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editing_event_gives_a_clamped_composition_or_none() {
        assert_eq!(Composition::from_editing(7, "", 0, 0), None, "an empty text gives it up");
        let c = Composition::from_editing(7, "にほん", 1, 2).unwrap();
        assert_eq!((c.cursor, c.selected), (1, 2));
        let c = Composition::from_editing(7, "にほん", 9, 9).unwrap();
        assert_eq!((c.cursor, c.selected), (3, 0), "clamped to the text");
        let c = Composition::from_editing(7, "ab", -1, -1).unwrap();
        assert_eq!((c.cursor, c.selected), (2, 0), "no cursor: at the end");
        let long = "あ".repeat(MAX_COMPOSITION_CHARS + 10);
        assert_eq!(Composition::from_editing(7, &long, 0, 0).unwrap().text.chars().count(), MAX_COMPOSITION_CHARS);
        assert_eq!(Composition::from_editing(7, "a\nb", 0, 0).unwrap().text, "ab", "no control characters");
    }

    #[test]
    fn a_focus_change_gives_the_composition_up() {
        let c = Composition::from_editing(7, "ka", 2, 0);
        assert_eq!(keep_for_focus(c.clone(), 7), c);
        assert_eq!(keep_for_focus(c, 8), None);
    }

    /// Round six: the composition takes the control's own colours (its
    /// presentation parameters) or a VIO window's.
    #[test]
    fn the_picture_takes_the_colours_it_is_given() {
        let c = Composition::from_editing(1, "ka", 1, 0).unwrap();
        let face = FontSpec::system();
        let (fg, bg) = (0x0012_3456, 0x0000_FFFF);
        let ((w, _), px) = c.render_in(face, (fg, bg), 1.0);
        assert_eq!(px[0], bg, "its background");
        let line = font::metrics(face).line_height + UNDERLINE_GAP;
        assert_eq!(px[(line * w) as usize], fg, "its underline in the text colour");
        assert!(!px.contains(&TEXT_COLOR) && !px.contains(&BACKGROUND_COLOR), "no default colour left");
        let ((_, _), vio) = c.render_in(face, VIO_COLORS, 1.0);
        assert_eq!(vio[0], VIO_COLORS.1);
    }

    #[test]
    fn the_picture_is_underlined_with_a_cursor() {
        let face = FontSpec::system();
        let c = Composition::from_editing(1, "kana", 2, 1).unwrap();
        let ((w, h), px) = c.render(face, 1.0);
        assert_eq!(px.len(), (w * h) as usize);
        let m = font::metrics(face);
        let row = |y: i32| &px[(y * w) as usize..((y + 1) * w) as usize];
        let line = m.line_height + UNDERLINE_GAP;
        assert!(row(line)[..(w - 1) as usize].iter().all(|&p| p == TEXT_COLOR), "underlined under the whole text");
        let (s0, s1) = (font::text_width("ka", face), font::text_width("kan", face));
        assert!(row(line + 1)[s0 as usize..s1 as usize].iter().all(|&p| p == TEXT_COLOR), "the selected part thicker");
        assert_eq!(row(line + 1)[0], BACKGROUND_COLOR, "the rest one pel");
        assert_eq!(px[(w + s0) as usize], TEXT_COLOR, "the cursor bar at the cursor (row 1)");
        let ((w2, h2), px2) = c.render(face, 2.0);
        assert_eq!((w2, h2), (w, h), "the same size in pels");
        assert_eq!(px2.len(), (2 * w * 2 * h) as usize, "drawn in host pixels at 2");
    }
}
