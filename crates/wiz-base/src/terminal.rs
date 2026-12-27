//! Text from outside, made safe to show on a terminal.
//!
//! File names, file contents and error messages can hold characters that move
//! the cursor, change the window title, add lines or turn the reading order
//! around. For JSON, see [`crate::json_text`].

use std::borrow::Cow;

/// Whether a character can do more than show: a control, among them DEL and
/// C1, a line or paragraph separator, or a mark of the reading direction.
pub fn misleading(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

/// Writes every [`misleading`] character as an escape, such as `\n` or
/// `\u{1b}`. Line breaks and tabs stay when `keep` names them; nothing else
/// can be kept.
pub fn escape<'a>(text: &'a str, keep: &[char]) -> Cow<'a, str> {
    let hidden = |c| misleading(c) && !(matches!(c, '\n' | '\t') && keep.contains(&c));
    if !text.contains(hidden) {
        return Cow::Borrowed(text);
    }
    let mut escaped = String::with_capacity(text.len() + 16);
    for c in text.chars() {
        if hidden(c) {
            escaped.extend(c.escape_default());
        } else {
            escaped.push(c);
        }
    }
    Cow::Owned(escaped)
}

/// A name or path as it is, or in quotes with escapes when it holds a
/// [`misleading`] character, so that nobody takes the escapes for the name.
pub fn quoted(text: &str) -> Cow<'_, str> {
    if text.contains(misleading) {
        Cow::Owned(format!("{text:?}"))
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character that either way of writing must hide.
    fn all() -> impl Iterator<Item = char> {
        (0..=0x2100)
            .filter_map(char::from_u32)
            .filter(|&c| misleading(c))
    }

    #[test]
    fn nothing_misleading_gets_through() {
        assert_eq!(all().count(), 65 + 3 + 7 + 4);
        for c in all() {
            let text = format!("a{c}b");
            assert!(!escape(&text, &[]).contains(misleading), "{c:?}");
            assert!(!quoted(&text).contains(misleading), "{c:?}");
        }
    }

    #[test]
    fn only_line_breaks_and_tabs_can_be_kept() {
        let text = "a\n\tb\u{1b}[2J\r\u{9b}\u{202e}c";
        assert_eq!(escape(text, &[]), r"a\n\tb\u{1b}[2J\r\u{9b}\u{202e}c");
        assert_eq!(
            escape(text, &['\t']),
            "a\\n\tb\\u{1b}[2J\\r\\u{9b}\\u{202e}c"
        );
        assert_eq!(
            escape(text, &['\n', '\t', '\u{1b}', '\r', '\u{202e}']),
            "a\n\tb\\u{1b}[2J\\r\\u{9b}\\u{202e}c"
        );
    }

    #[test]
    fn ordinary_text_is_left_alone() {
        for text in ["", "C:\\Users\\a b", "é 雪 🎮 \"quoted\"", "a\u{a0}b"] {
            assert!(matches!(escape(text, &[]), Cow::Borrowed(same) if same == text));
            assert!(matches!(quoted(text), Cow::Borrowed(same) if same == text));
        }
        assert_eq!(quoted("a\u{1b}\"b"), r#""a\u{1b}\"b""#);
    }
}
