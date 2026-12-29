use crate::errors::error_code;
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use pgrx::prelude::*;

const URI_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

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
    let decoded = percent_decode_str(input).collect::<Vec<u8>>();

    if decoded.contains(&0) {
        error_code!(
            PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE,
            "invalid byte sequence for encoding \"UTF8\": 0x00"
        );
    }

    let text = String::from_utf8(decoded).unwrap_or_else(|e| {
        error_code!(
            PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE,
            "decoded bytes aren't valid UTF-8",
            e.to_string()
        )
    });

    if !break_conversion {
        convert_breaks_to_lf(&text)
    } else {
        text
    }
}

fn convert_breaks_to_lf(input: &str) -> String {
    input.replace("\r\n", "\n").replace('\r', "\n")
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
    fn uri_unescape_preserves_encoded_plus() {
        for (input, expected) in [("a%2Bb", "a+b"), ("a%2bb", "a+b"), ("a+b%2Bc", "a b+c")] {
            assert_eq!(uri_unescape(input, true, false), expected, "input: {input}");
        }
    }

    #[pg_test]
    fn uri_escape_round_trips_plus_and_space() {
        for convert_spaces in [false, true] {
            let encoded = uri_escape("a+b c", convert_spaces, false);
            assert_eq!(
                uri_unescape(&encoded, convert_spaces, false),
                "a+b c",
                "space conversion: {convert_spaces}"
            );
        }
    }

    #[pg_test]
    fn uri_unescape_rejects_decoded_nul() {
        for input in ["%00", "a%00b"] {
            let rejected = PgTryBuilder::new(|| {
                // Call Rust function directly so downstream text conversion
                // cannot supply the error this test expects from the decoder.
                let _ = uri_unescape(input, false, false);
                false
            })
            .catch_when(PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE, |_| {
                true
            })
            .execute();

            assert!(rejected, "decoder accepted NUL from {input}");
        }
    }

    #[pg_test]
    fn uri_escape_preserves_unreserved_characters() {
        for space_to_plus in [false, true] {
            assert_eq!(
                uri_escape("my-file_v1.txt~", space_to_plus, false),
                "my-file_v1.txt~",
                "space_to_plus: {space_to_plus}"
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
