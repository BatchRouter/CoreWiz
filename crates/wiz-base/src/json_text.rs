//! JSON that is safe to print to a terminal.

/// JSON leaves DEL and the C1 controls as they are, and a terminal can act on
/// them. Takes JSON text and writes them as escapes, which decode to the same
/// text.
///
/// The lower controls stay: a JSON writer already escapes them inside strings,
/// and outside strings they are the line breaks and indents of pretty JSON.
pub fn escape_controls(json: String) -> String {
    let acts = |ch: char| matches!(ch, '\u{7f}'..='\u{9f}');
    if !json.contains(acts) {
        return json;
    }
    let mut escaped = String::with_capacity(json.len() + 16);
    for ch in json.chars() {
        if acts(ch) {
            escaped.push_str(&format!("\\u{:04x}", u32::from(ch)));
        } else {
            escaped.push(ch);
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_what_a_terminal_acts_on_and_nothing_else() {
        let json = "{\n\t\"name\": \"a\u{7f}b\u{80}c\u{9f}d é\u{a0}\\u001b\"\r\n}";
        assert_eq!(
            escape_controls(json.to_owned()),
            "{\n\t\"name\": \"a\\u007fb\\u0080c\\u009fd é\u{a0}\\u001b\"\r\n}"
        );
    }
}
