//! Parser for the Java `.properties` format, so existing configuration files keep their meaning.

use anyhow::{Context, Result};

/// Parses key/value pairs in file order; a later duplicate should win.
pub fn parse(bytes: &[u8]) -> Result<Vec<(String, String)>> {
    // Java reads these files as Latin-1. Prefer UTF-8, which is what editors actually write.
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().map(|&byte| byte as char).collect(),
    };

    logical_lines(&text)
        .iter()
        .map(|line| {
            let (key, value) = split_key_value(line);
            Ok((unescape(key)?, unescape(value)?))
        })
        .collect()
}

fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\x0c')
}

/// Drops comments and blank lines, and joins lines that end in an unescaped backslash.
fn logical_lines(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut pending: Option<String> = None;

    // "\r\n" yields an extra empty line here; harmless unless continuing, so normalise it first.
    for raw in text.replace("\r\n", "\n").split(['\n', '\r']) {
        let line = raw.trim_start_matches(is_blank);
        if pending.is_none() && (line.is_empty() || line.starts_with(['#', '!'])) {
            continue;
        }

        let mut current = pending.take().unwrap_or_default();
        let trailing_backslashes = line.chars().rev().take_while(|&c| c == '\\').count();
        if trailing_backslashes % 2 == 1 {
            current.push_str(&line[..line.len() - 1]);
            pending = Some(current);
        } else {
            current.push_str(line);
            result.push(current);
        }
    }

    result.extend(pending);
    result
}

/// The key ends at the first unescaped `=`, `:` or blank.
fn split_key_value(line: &str) -> (&str, &str) {
    let mut escaped = false;
    let end = line
        .char_indices()
        .find(|&(_, c)| {
            let ends_key = !escaped && (matches!(c, '=' | ':') || is_blank(c));
            escaped = c == '\\' && !escaped;
            ends_key
        })
        .map_or(line.len(), |(index, _)| index);

    let (key, rest) = line.split_at(end);
    let rest = rest.trim_start_matches(is_blank);
    let rest = rest.strip_prefix(['=', ':']).unwrap_or(rest);
    (key, rest.trim_start_matches(is_blank))
}

fn unescape(text: &str) -> Result<String> {
    // UTF-16 because `\uXXXX` escapes may be halves of a surrogate pair.
    let mut units: Vec<u16> = Vec::with_capacity(text.len());
    let mut chars = text.chars();

    while let Some(c) = chars.next() {
        let resolved = if c != '\\' {
            c
        } else {
            match chars.next() {
                Some('t') => '\t',
                Some('n') => '\n',
                Some('r') => '\r',
                Some('f') => '\x0c',
                Some('u') => {
                    let digits: String = chars.by_ref().take(4).collect();
                    let valid = digits.len() == 4 && digits.chars().all(|d| d.is_ascii_hexdigit());
                    let unit = valid
                        .then(|| u16::from_str_radix(&digits, 16).ok())
                        .flatten()
                        .with_context(|| format!("Malformed \\uXXXX escape in: {text}"))?;
                    units.push(unit);
                    continue;
                }
                Some(other) => other,
                None => break,
            }
        };
        units.extend_from_slice(resolved.encode_utf16(&mut [0; 2]));
    }

    Ok(String::from_utf16_lossy(&units))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(text: &str) -> Vec<(String, String)> {
        parse(text.as_bytes()).unwrap()
    }

    fn pair(key: &str, value: &str) -> (String, String) {
        (key.into(), value.into())
    }

    #[test]
    fn supports_every_separator_and_skips_comments() {
        assert_eq!(
            pairs("# comment\n! comment\n\n a=1\nb : 2\r\nc 3\nd\ne=x = y\n"),
            [
                pair("a", "1"),
                pair("b", "2"),
                pair("c", "3"),
                pair("d", ""),
                pair("e", "x = y")
            ]
        );
    }

    #[test]
    fn keeps_trailing_blanks() {
        assert_eq!(
            pairs("skip.file.extensions=.a b "),
            [pair("skip.file.extensions", ".a b ")]
        );
    }

    #[test]
    fn joins_continued_lines() {
        assert_eq!(
            pairs("a=one,\\\r\n   two\nb=c\\\\\nd=e"),
            [pair("a", "one,two"), pair("b", "c\\"), pair("d", "e")]
        );
    }

    #[test]
    fn resolves_escapes() {
        assert_eq!(pairs(r"a\=b=\d\t\u00e9\uD83D\uDE00"), [pair("a=b", "d\té😀")]);
        assert!(parse(br"a=\u12").is_err());
    }

    #[test]
    fn falls_back_to_latin1() {
        assert_eq!(parse(b"a=caf\xe9").unwrap(), [pair("a", "café")]);
        assert_eq!(pairs("a=café"), [pair("a", "café")]);
    }

    #[test]
    fn resolves_control_escapes_and_drops_a_final_lone_backslash() {
        assert_eq!(pairs(r"a=\n\r\f"), [pair("a", "\n\r\x0c")]);
        assert_eq!(unescape("a\\").unwrap(), "a");
    }
}
