// JSON text as the TypeScript CLI prints it with JSON.stringify(value, null, 2). The text is laid out as it came, never
// parsed into a map, so keys keep the site's order and numbers keep their digits. Both functions expect valid JSON;
// the client only hands them text serde_json has already read.

/// Lays out JSON text with two-space indents; an empty object or array stays `{}` or `[]`.
pub(crate) fn pretty(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() * 2);
    let mut depth = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                let end = string_end(bytes, i);
                out.push_str(&text[i..end]);
                i = end;
                continue;
            }
            open @ (b'{' | b'[') => {
                let close = if open == b'{' { b'}' } else { b']' };
                let next = skip_space(bytes, i + 1);
                out.push(open as char);
                if bytes.get(next) == Some(&close) {
                    out.push(close as char);
                    i = next + 1;
                    continue;
                }
                depth += 1;
                newline(&mut out, depth);
            }
            close @ (b'}' | b']') => {
                depth = usize::saturating_sub(depth, 1);
                newline(&mut out, depth);
                out.push(close as char);
            }
            b',' => {
                out.push(',');
                newline(&mut out, depth);
            }
            b':' => out.push_str(": "),
            b' ' | b'\t' | b'\n' | b'\r' => {}
            _ => {
                let end = scalar_end(bytes, i);
                out.push_str(&text[i..end]);
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// The text of one member of a JSON object, the last one of that name as JSON.parse keeps it.
pub(crate) fn member<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let bytes = text.as_bytes();
    let mut i = skip_space(bytes, 0);
    if bytes.get(i) != Some(&b'{') {
        return None;
    }
    let mut found = None;
    loop {
        i = skip_space(bytes, i + 1);
        if bytes.get(i) != Some(&b'"') {
            return found;
        }
        let name_end = string_end(bytes, i);
        let name = &text[i + 1..name_end - 1];
        let colon = skip_space(bytes, name_end);
        let start = skip_space(bytes, colon + 1);
        let end = value_end(bytes, start);
        if name == key {
            found = Some(&text[start..end]);
        }
        i = skip_space(bytes, end);
        if bytes.get(i) != Some(&b',') {
            return found;
        }
    }
}

fn newline(out: &mut String, depth: usize) {
    out.push('\n');
    out.push_str(&"  ".repeat(depth));
}

fn skip_space(bytes: &[u8], mut i: usize) -> usize {
    while matches!(bytes.get(i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        i += 1;
    }
    i
}

// The index just past the string that opens at `start`.
fn string_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

// The index just past a number, true, false or null.
fn scalar_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < bytes.len()
        && !matches!(
            bytes[i],
            b',' | b'}' | b']' | b':' | b' ' | b'\t' | b'\n' | b'\r'
        )
    {
        i += 1;
    }
    i
}

// The index just past the value that starts at `start`.
fn value_end(bytes: &[u8], start: usize) -> usize {
    match bytes.get(start) {
        Some(b'"') => string_end(bytes, start),
        Some(b'{' | b'[') => {
            let mut depth = 0;
            let mut i = start;
            while i < bytes.len() {
                match bytes[i] {
                    b'"' => {
                        i = string_end(bytes, i);
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return i + 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            bytes.len()
        }
        _ => scalar_end(bytes, start),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lays_out_like_json_stringify() {
        let text =
            r#" {"b":1,"a":[1, 2.5,{}],"s":"x, \"y\": [z]","e":[],"o":{"k":null,"t":true}} "#;
        let want = "{\n  \"b\": 1,\n  \"a\": [\n    1,\n    2.5,\n    {}\n  ],\n  \"s\": \"x, \\\"y\\\": [z]\",\n  \"e\": [],\n  \"o\": {\n    \"k\": null,\n    \"t\": true\n  }\n}";
        assert_eq!(pretty(text), want);
        assert_eq!(pretty("\"é\""), "\"é\"");
        assert_eq!(pretty("7"), "7");
    }

    #[test]
    fn finds_a_member() {
        let text = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"a,b}"}]},"x":"result"}"#;
        assert_eq!(
            member(text, "result"),
            Some(r#"{"tools":[{"name":"a,b}"}]}"#)
        );
        assert_eq!(
            member(member(text, "result").unwrap(), "tools"),
            Some(r#"[{"name":"a,b}"}]"#)
        );
        assert_eq!(member(text, "id"), Some("1"));
        assert_eq!(member(text, "nope"), None);
        assert_eq!(member(r#"{"k":1,"k":2}"#, "k"), Some("2"));
        assert_eq!(member("{}", "k"), None);
        assert_eq!(member("[1]", "k"), None);
    }
}
