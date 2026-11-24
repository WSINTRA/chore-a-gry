//! A small JSON writer for what the game tells the page and the harness: strings, lists of
//! strings, and objects written a field at a time. A leaf: it depends on nothing else in the
//! crate.
use std::fmt::Write as _;

/// A JSON object written a field at a time: `Obj::default()`, the fields, `done()`.
#[derive(Default)]
pub(crate) struct Obj {
    /// The fields so far, without the braces.
    s: String,
}

impl Obj {
    fn key(&mut self, k: &str) -> &mut String {
        if !self.s.is_empty() {
            self.s.push(',');
        }
        push_str(&mut self.s, k);
        self.s.push(':');
        &mut self.s
    }

    /// A string, escaped.
    pub(crate) fn str(&mut self, k: &str, v: &str) -> &mut Self {
        push_str(self.key(k), v);
        self
    }

    /// A value that is JSON already (an object, a list, `null`).
    pub(crate) fn raw(&mut self, k: &str, json: &str) -> &mut Self {
        self.key(k).push_str(json);
        self
    }

    /// Fields that are JSON already (`"a":1,"b":2`, with or without a leading comma), as the
    /// `*_snapshot` and `*_json` functions write them.
    pub(crate) fn fields(&mut self, json: &str) -> &mut Self {
        let f = json.strip_prefix(',').unwrap_or(json);
        if !f.is_empty() {
            if !self.s.is_empty() {
                self.s.push(',');
            }
            self.s.push_str(f);
        }
        self
    }

    /// The object.
    pub(crate) fn done(&self) -> String {
        format!("{{{}}}", self.s)
    }
}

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
    fn an_object_is_written_a_field_at_a_time() {
        let mut o = Obj::default();
        o.fields("\"a\":1").str("s", "q\"").raw("l", "[1,2]").fields(",\"m\":0").fields("");
        assert_eq!(o.done(), r#"{"a":1,"s":"q\"","l":[1,2],"m":0}"#);
        assert_eq!(Obj::default().fields(",\"a\":1").done(), r#"{"a":1}"#);
        assert_eq!(Obj::default().done(), "{}");
    }

    #[test]
    fn strings_are_quoted_and_escaped() {
        assert_eq!(string("a \"b\"\\\n"), r#""a \"b\"\\\u000a""#);
        assert_eq!(strings(["a", "b\"c"]), r#"["a","b\"c"]"#);
        assert_eq!(strings([]), "[]");
    }
}
