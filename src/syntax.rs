//! The small part of the HTTP field grammar that RFC 7240 relies on.

/// Whether `b` may appear in an HTTP token (RFC 9110, section 5.6.2).
fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

/// Whether `s` is a non-empty HTTP token.
pub(crate) fn is_token(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(is_token_byte)
}

/// Splits `s` on `separator`, ignoring separators inside quoted strings.
pub(crate) fn split_unquoted(s: &str, separator: u8) -> impl Iterator<Item = &str> {
    let bytes = s.as_bytes();
    let mut start = Some(0);
    std::iter::from_fn(move || {
        let from = start?;
        let (mut quoted, mut i) = (false, from);
        while i < bytes.len() {
            match bytes[i] {
                b'\\' if quoted => i += 1,
                b'"' => quoted = !quoted,
                b if b == separator && !quoted => {
                    start = Some(i + 1);
                    return Some(&s[from..i]);
                }
                _ => {}
            }
            i += 1;
        }
        start = None;
        Some(&s[from..])
    })
}

/// Trims optional whitespace as HTTP defines it: spaces and tabs only.
pub(crate) fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}

/// Parses `token [ "=" word ]`. An empty value is the same as no value.
pub(crate) fn parse_pair(s: &str) -> Option<(String, Option<String>)> {
    let (name, value) = match s.split_once('=') {
        Some((name, value)) => (trim(name), Some(trim(value))),
        None => (trim(s), None),
    };
    if !is_token(name) {
        return None;
    }
    let value = match value {
        None | Some("") => None,
        Some(word) => Some(parse_word(word)?).filter(|v| !v.is_empty()),
    };
    Some((name.to_ascii_lowercase(), value))
}

/// Parses a token or a quoted string, returning its unescaped content.
fn parse_word(s: &str) -> Option<String> {
    let Some(rest) = s.strip_prefix('"') else {
        return is_token(s).then(|| s.to_owned());
    };
    let mut out = String::with_capacity(rest.len());
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '"' => return chars.as_str().is_empty().then_some(out),
            '\\' => out.push(chars.next().filter(|c| !is_forbidden(*c))?),
            c if is_forbidden(c) => return None,
            c => out.push(c),
        }
    }
}

/// Control characters are never allowed in a field value, except for tab.
pub(crate) fn is_forbidden(c: char) -> bool {
    c.is_control() && c != '\t'
}

/// Writes `value` as a token when possible and as a quoted string otherwise.
pub(crate) fn write_word(f: &mut std::fmt::Formatter<'_>, value: &str) -> std::fmt::Result {
    use std::fmt::Write;
    if is_token(value) {
        return f.write_str(value);
    }
    f.write_char('"')?;
    for c in value.chars() {
        if matches!(c, '"' | '\\') {
            f.write_char('\\')?;
        }
        f.write_char(c)?;
    }
    f.write_char('"')
}
