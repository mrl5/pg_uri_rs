use crate::errors::error_code;
use percent_encoding::{percent_decode, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use pgrx::prelude::*;

const URI_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Percent-encodes text while preserving RFC 3986 unreserved characters.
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
    let encoded = utf8_percent_encode(input, URI_ENCODE_SET).to_string();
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
    let replaced;
    let input = if plus_to_space {
        replaced = original.replace('+', " ");
        replaced.as_str()
    } else {
        original
    };
    let decoded = decode_with_break_conversion(input, break_conversion);

    if decoded.contains(&0) {
        error_code!(
            PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE,
            "decoded bytes contain NUL"
        );
    }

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

    use super::{uri_escape, uri_unescape};

    #[pg_test]
    fn uri_escape_preserves_unreserved_characters() {
        for input in [
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~",
            "my-file_v1.txt~",
        ] {
            for space_to_plus in [false, true] {
                for normalize_breaks in [false, true] {
                    assert_eq!(
                        uri_escape(input, space_to_plus, normalize_breaks),
                        input,
                        "space_to_plus: {space_to_plus}, normalize_breaks: {normalize_breaks}"
                    );
                }
            }
        }
    }

    #[pg_test]
    fn uri_escape_still_encodes_reserved_characters() {
        for space_to_plus in [false, true] {
            for normalize_breaks in [false, true] {
                assert_eq!(
                    uri_escape(":/?#[]@!$&'()*+,;=", space_to_plus, normalize_breaks),
                    "%3A%2F%3F%23%5B%5D%40%21%24%26%27%28%29%2A%2B%2C%3B%3D",
                    "space_to_plus: {space_to_plus}, normalize_breaks: {normalize_breaks}"
                );
            }
        }
    }

    #[pg_test]
    fn uri_escape_still_encodes_spaces_percent_and_utf8() {
        for normalize_breaks in [false, true] {
            assert_eq!(
                uri_escape("é ☃%+", false, normalize_breaks),
                "%C3%A9%20%E2%98%83%25%2B"
            );
            assert_eq!(
                uri_escape("é ☃%+", true, normalize_breaks),
                "%C3%A9+%E2%98%83%25%2B"
            );
        }
    }

    #[pg_test]
    fn uri_escape_handles_breaks_like_pguri() {
        for (input, encoded) in [("a\rb", "a%0Db"), ("a\nb", "a%0Ab"), ("a\r\nb", "a%0D%0Ab")] {
            for space_to_plus in [false, true] {
                assert_eq!(uri_escape(input, space_to_plus, false), encoded);
                assert_eq!(uri_escape(input, space_to_plus, true), "a%0D%0Ab");
            }
        }
    }

    #[pg_test]
    fn uri_unescape_converts_encoded_breaks_like_pguri() {
        for (input, expected_lf, expected_crlf) in [
            ("a%0Db", "a\nb", "a\r\nb"),
            ("a%0Ab", "a\nb", "a\r\nb"),
            ("a%0D%0Ab", "a\nb", "a\r\nb"),
            ("a%0d%0ab", "a\nb", "a\r\nb"),
            ("%0D%0D%0A", "\n\n", "\r\n\r\n"),
            ("%0D%41%0A", "\nA\n", "\r\nA\r\n"),
        ] {
            for plus_to_space in [false, true] {
                assert_eq!(
                    uri_unescape(input, plus_to_space, false),
                    expected_lf,
                    "input: {input:?}, break_conversion: false"
                );
                assert_eq!(
                    uri_unescape(input, plus_to_space, true),
                    expected_crlf,
                    "input: {input:?}, break_conversion: true"
                );
            }
        }
    }

    #[pg_test]
    fn uri_unescape_preserves_literal_breaks_like_pguri() {
        for input in ["a\rb", "a\nb", "a\r\nb"] {
            for plus_to_space in [false, true] {
                for break_conversion in [false, true] {
                    assert_eq!(
                        uri_unescape(input, plus_to_space, break_conversion),
                        input,
                        "literal input: {input:?}, break_conversion: {break_conversion}"
                    );
                }
            }
        }
    }

    #[pg_test]
    fn uri_unescape_handles_mixed_breaks_like_pguri() {
        for (input, expected_lf, expected_crlf) in [
            ("\r%0A", "\r\n", "\r\r\n"),
            ("%0D\n", "\n\n", "\r\n\n"),
            ("%0D\r%0A", "\n\r\n", "\r\n\r\r\n"),
            ("%0D%0A\r\n", "\n\r\n", "\r\n\r\n"),
            ("%250D%250A", "%0D%0A", "%0D%0A"),
            ("%0D%Q0%0A", "\n%Q0\n", "\r\n%Q0\r\n"),
        ] {
            assert_eq!(uri_unescape(input, false, false), expected_lf, "{input:?}");
            assert_eq!(uri_unescape(input, false, true), expected_crlf, "{input:?}");
        }
    }

    #[pg_test]
    fn uri_unescape_uses_pguri_break_modes_in_sql() {
        let default = Spi::get_one::<String>("SELECT uri_unescape('%0D%0A')")
            .expect("default decoding should succeed");
        assert_eq!(default.as_deref(), Some("\n"));

        let crlf = Spi::get_one::<String>(
            "SELECT uri_unescape(E'a\\rb%0D%0Ac', break_conversion => true)",
        )
        .expect("explicit break conversion should succeed");
        assert_eq!(crlf.as_deref(), Some("a\rb\r\nc"));
    }

    #[pg_test]
    fn uri_unescape_converts_only_literal_plus() {
        for (input, literal_plus, space_plus) in [
            ("a+b", "a+b", "a b"),
            ("a%2Bb", "a+b", "a+b"),
            ("a%2bb", "a+b", "a+b"),
            ("a+%2Bb", "a++b", "a +b"),
            ("+%2B%20", "++ ", " + "),
            ("%252B", "%2B", "%2B"),
        ] {
            for break_conversion in [false, true] {
                assert_eq!(
                    uri_unescape(input, false, break_conversion),
                    literal_plus,
                    "input: {input}, plus_to_space: false, break_conversion: {break_conversion}"
                );
                assert_eq!(
                    uri_unescape(input, true, break_conversion),
                    space_plus,
                    "input: {input}, plus_to_space: true, break_conversion: {break_conversion}"
                );
            }
        }
    }

    #[pg_test]
    fn uri_escape_round_trips_plus_and_space() {
        for input in ["", "a+b", "a b", "a+b c", "++ +", "%2B", "é+☃ "] {
            for convert_spaces in [false, true] {
                let encoded = uri_escape(input, convert_spaces, false);
                for break_conversion in [false, true] {
                    assert_eq!(
                        uri_unescape(&encoded, convert_spaces, break_conversion),
                        input,
                        "input: {input:?}, convert_spaces: {convert_spaces}, \
                         break_conversion: {break_conversion}"
                    );
                }
            }
        }
    }

    #[pg_test]
    fn uri_unescape_rejects_decoded_nul() {
        for input in ["%00", "%00a", "a%00", "a%00b"] {
            for plus_to_space in [false, true] {
                for break_conversion in [false, true] {
                    let rejected = PgTryBuilder::new(|| {
                        // Test decoder directly, without PostgreSQL text output
                        // or downstream conversions that might reject NUL.
                        let _ = uri_unescape(input, plus_to_space, break_conversion);
                        false
                    })
                    .catch_when(PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE, |_| {
                        true
                    })
                    .execute();

                    assert!(
                        rejected,
                        "decoder accepted NUL: input={input}, plus_to_space={plus_to_space}, \
                         break_conversion={break_conversion}"
                    );
                }
            }
        }
    }

    #[pg_test]
    fn uri_unescape_preserves_encoded_nul_after_single_decode() {
        for plus_to_space in [false, true] {
            for break_conversion in [false, true] {
                assert_eq!(
                    uri_unescape("a%2500b", plus_to_space, break_conversion),
                    "a%00b"
                );
            }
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
