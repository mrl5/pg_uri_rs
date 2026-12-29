use crate::errors::error_code;
use percent_encoding::{percent_decode, utf8_percent_encode, NON_ALPHANUMERIC};
use pgrx::prelude::*;

/// Applies percent encoding, which replaces reserved characters with the `%`` escape character
/// followed by a byte value as two hexadecimal digits.
#[pg_extern(parallel_safe, immutable)]
fn uri_escape(
    original: &str,
    space_to_plus: default!(bool, false),
    normalize_breaks: default!(bool, false),
) -> String {
    let normalized;
    let input = if normalize_breaks {
        normalized = normalize_line_breaks(original);
        normalized.as_str()
    } else {
        original
    };
    let encoded = utf8_percent_encode(input, NON_ALPHANUMERIC).to_string();
    if space_to_plus {
        encoded.replace("%20", "+")
    } else {
        encoded
    }
}

/// Decodes all percent-encodings in the text.
#[pg_extern(parallel_safe, immutable)]
fn uri_unescape(
    original: &str,
    plus_to_space: default!(bool, false),
    break_conversion: default!(bool, false),
) -> String {
    let decoded = decode_with_break_conversion(original, break_conversion);

    let decoded = if plus_to_space {
        decoded
            .into_iter()
            .map(|b| if b == b'+' { b' ' } else { b })
            .collect::<Vec<u8>>()
    } else {
        decoded
    };

    String::from_utf8(decoded).unwrap_or_else(|e| {
        error_code!(
            PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE,
            "decoded bytes aren't valid UTF-8",
            e.to_string()
        )
    })
}

fn decode_with_break_conversion(input: &str, to_crlf: bool) -> Vec<u8> {
    let mut remaining = input.as_bytes();
    let mut normalized = Vec::with_capacity(remaining.len());

    // Rewrite encoded breaks before decoding so literal CR/LF stay untouched.
    while !remaining.is_empty() {
        let is_cr = remaining
            .get(..3)
            .is_some_and(|token| token.eq_ignore_ascii_case(b"%0D"));
        let is_lf = remaining
            .get(..3)
            .is_some_and(|token| token.eq_ignore_ascii_case(b"%0A"));

        if is_cr || is_lf {
            normalized.extend_from_slice(if to_crlf { b"%0D%0A" } else { b"%0A" });
            remaining = &remaining[3..];
            // Collapse only an adjacent encoded CRLF pair, never literal LF.
            if is_cr
                && remaining
                    .get(..3)
                    .is_some_and(|token| token.eq_ignore_ascii_case(b"%0A"))
            {
                remaining = &remaining[3..];
            }
        } else {
            normalized.push(remaining[0]);
            remaining = &remaining[1..];
        }
    }

    percent_decode(&normalized).collect()
}

fn normalize_line_breaks(input: &str) -> String {
    // Convert CRLF, lone CR, and lone LF to CRLF.
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str("\r\n");
            }
            '\n' => out.push_str("\r\n"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    use super::uri_unescape;

    #[pg_test]
    fn uri_unescape_converts_encoded_breaks_to_lf() {
        for (input, expected) in [
            ("a%0Ab", "a\nb"),
            ("a%0Db", "a\nb"),
            ("a%0D%0Ab", "a\nb"),
            ("a%0d%0ab", "a\nb"),
            ("%0D%0D%0A", "\n\n"),
            ("%0D%41%0A", "\nA\n"),
        ] {
            assert_eq!(
                uri_unescape(input, false, false),
                expected,
                "input: {input:?}"
            );
        }
    }

    #[pg_test]
    fn uri_unescape_converts_encoded_breaks_to_crlf() {
        for (input, expected) in [
            ("a%0Ab", "a\r\nb"),
            ("a%0Db", "a\r\nb"),
            ("a%0D%0Ab", "a\r\nb"),
            ("a%0d%0ab", "a\r\nb"),
            ("%0D%0D%0A", "\r\n\r\n"),
            ("%0D%41%0A", "\r\nA\r\n"),
        ] {
            assert_eq!(
                uri_unescape(input, false, true),
                expected,
                "input: {input:?}"
            );
        }
    }

    #[pg_test]
    fn uri_unescape_preserves_literal_breaks() {
        for break_conversion in [false, true] {
            for input in ["a\rb", "a\nb", "a\r\nb"] {
                assert_eq!(
                    uri_unescape(input, false, break_conversion),
                    input,
                    "input: {input:?}, break_conversion: {break_conversion}"
                );
            }
        }
    }

    #[pg_test]
    fn uri_unescape_converts_only_encoded_breaks() {
        for (input, expected_lf, expected_crlf) in [
            ("\r%0A", "\r\n", "\r\r\n"),
            ("%0D\n", "\n\n", "\r\n\n"),
            ("%0D\r%0A", "\n\r\n", "\r\n\r\r\n"),
            ("%0D%0A\r\n", "\n\r\n", "\r\n\r\n"),
            ("%250D%250A", "%0D%0A", "%0D%0A"),
            ("%0D%250A", "\n%0A", "\r\n%0A"),
            ("%0D+%0A", "\n+\n", "\r\n+\r\n"),
            ("%0D%Q0%0A", "\n%Q0\n", "\r\n%Q0\r\n"),
        ] {
            assert_eq!(
                uri_unescape(input, false, false),
                expected_lf,
                "input: {input:?}, break_conversion: false"
            );
            assert_eq!(
                uri_unescape(input, false, true),
                expected_crlf,
                "input: {input:?}, break_conversion: true"
            );
        }
    }

    #[pg_test]
    fn uri_escape_and_unescape() {
        let v = Spi::get_one::<String>("SELECT uri_escape('foo bar')")
            .expect("query should return a value");
        assert_eq!(v, Some("foo%20bar".to_string()));

        let v = Spi::get_one::<String>("SELECT uri_unescape('foo%20bar')")
            .expect("query should return a value");
        assert_eq!(v, Some("foo bar".to_string()));
    }
}
