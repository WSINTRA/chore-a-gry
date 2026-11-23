//! A small JSON writer for what the game tells the page and the harness. A leaf: it depends on
//! nothing else in the crate.
use std::fmt::Write as _;

/// A string as a JSON string literal.
pub(crate) fn string(v: &str) -> String {
    let mut o = String::with_capacity(v.len() + 2);
    push_str(&mut o, v);
    o
}

/// A list of strings.
pub(crate) fn strings<'a>(v: impl IntoIterator<Item = &'a str>) -> String {
    let mut o = String::from("[");
    for (i, s) in v.into_iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        push_str(&mut o, s);
    }
    o.push(']');
    o
}

fn push_str(o: &mut String, v: &str) {
    o.push('"');
    for c in v.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_are_quoted_and_escaped() {
        assert_eq!(string("a \"b\"\\\n"), r#""a \"b\"\\\u000a""#);
        assert_eq!(strings(["a", "b\"c"]), r#"["a","b\"c"]"#);
        assert_eq!(strings([]), "[]");
    }
}
