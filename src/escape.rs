use crate::errors::error_code;
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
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

/// Decodes percent-encodings without normalizing line endings.
#[pg_extern(parallel_safe, immutable)]
fn uri_unescape(original: &str, plus_to_space: default!(bool, false)) -> String {
    let replaced;
    let input = if plus_to_space {
        replaced = original.replace('+', " ");
        replaced.as_str()
    } else {
        original
    };
    let decoded = percent_decode_str(input).collect::<Vec<u8>>();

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
    fn uri_unescape_preserves_line_breaks_by_default() {
        for (query, expected) in [
            ("SELECT uri_unescape('%0D')", "\r"),
            ("SELECT uri_unescape('%0A')", "\n"),
            ("SELECT uri_unescape('%0D%0A')", "\r\n"),
            ("SELECT uri_unescape('%0d%0a')", "\r\n"),
            ("SELECT uri_unescape(E'a\\rb')", "a\rb"),
            ("SELECT uri_unescape(E'a\\nb')", "a\nb"),
            ("SELECT uri_unescape(E'a\\r\\nb')", "a\r\nb"),
            ("SELECT uri_unescape(E'\\r%0A%0D\\n')", "\r\n\r\n"),
            ("SELECT uri_unescape('%250D%250A')", "%0D%0A"),
        ] {
            let actual = Spi::get_one::<String>(query).expect("decoding should succeed");
            assert_eq!(actual.as_deref(), Some(expected), "query: {query}");
        }
    }

    #[pg_test]
    fn uri_escape_round_trips_line_breaks_without_normalization() {
        for convert_spaces in [false, true] {
            let query = format!(
                "SELECT uri_unescape(
                    uri_escape(E'a+ b\\rc\\nd\\r\\ne', space_to_plus => {convert_spaces}),
                    plus_to_space => {convert_spaces}
                )"
            );
            let actual = Spi::get_one::<String>(&query).expect("round-trip should succeed");
            assert_eq!(
                actual.as_deref(),
                Some("a+ b\rc\nd\r\ne"),
                "space conversion: {convert_spaces}"
            );
        }
    }

    #[pg_test]
    fn uri_unescape_has_only_two_argument_signature() {
        let valid = Spi::get_one::<bool>(
            "SELECT to_regprocedure('uri_unescape(text,boolean)') IS NOT NULL
                AND to_regprocedure('uri_unescape(text,boolean,boolean)') IS NULL",
        )
        .expect("signature lookup should succeed");
        assert_eq!(
            valid,
            Some(true),
            "legacy three-argument overload must be removed"
        );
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
            assert_eq!(
                uri_unescape(input, false),
                literal_plus,
                "input: {input}, plus_to_space: false"
            );
            assert_eq!(
                uri_unescape(input, true),
                space_plus,
                "input: {input}, plus_to_space: true"
            );
        }
    }

    #[pg_test]
    fn uri_escape_round_trips_plus_and_space() {
        for input in ["", "a+b", "a b", "a+b c", "++ +", "%2B", "é+☃ "] {
            for convert_spaces in [false, true] {
                let encoded = uri_escape(input, convert_spaces, false);
                assert_eq!(
                    uri_unescape(&encoded, convert_spaces),
                    input,
                    "input: {input:?}, convert_spaces: {convert_spaces}"
                );
            }
        }
    }

    #[pg_test]
    fn uri_unescape_rejects_decoded_nul() {
        for input in ["%00", "%00a", "a%00", "a%00b"] {
            for plus_to_space in [false, true] {
                let rejected = PgTryBuilder::new(|| {
                    // Test decoder directly, without PostgreSQL text output
                    // or downstream conversions that might reject NUL.
                    let _ = uri_unescape(input, plus_to_space);
                    false
                })
                .catch_when(PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE, |_| {
                    true
                })
                .execute();

                assert!(
                    rejected,
                    "decoder accepted NUL: input={input}, plus_to_space={plus_to_space}"
                );
            }
        }
    }

    #[pg_test]
    fn uri_unescape_preserves_encoded_nul_after_single_decode() {
        for plus_to_space in [false, true] {
            assert_eq!(uri_unescape("a%2500b", plus_to_space), "a%00b");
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
