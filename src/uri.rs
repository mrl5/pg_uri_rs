use crate::errors::error_code;
use fluent_uri::UriRef;
use pgrx::prelude::*;
use pgrx::{InOutFuncs, StringInfo};
use serde::{Deserialize, Serialize};
use std::ffi::CStr;

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    PostgresType,
    PartialEq,
    Eq,
    PostgresEq,
    Hash,
    PostgresHash,
    PartialOrd,
    Ord,
    PostgresOrd,
)]
#[inoutfuncs]
pub(crate) struct Uri {
    value: UriRef<String>,
}

impl InOutFuncs for Uri {
    fn input(input: &CStr) -> Self {
        let value = input.to_str().unwrap_or_else(|e| {
            error_code!(
                PgSqlErrorCode::ERRCODE_DATATYPE_MISMATCH,
                "URI input must be valid UTF-8",
                e.to_string()
            )
        });

        let value = UriRef::parse(value).unwrap_or_else(|e| {
            error_code!(
                PgSqlErrorCode::ERRCODE_DATATYPE_MISMATCH,
                format!("invalid URI: {value}"),
                e.to_string()
            )
        });

        Self {
            value: value.to_owned(),
        }
    }

    fn output(&self, buffer: &mut StringInfo) {
        buffer.push_str(self.value.as_str());
    }
}

#[pg_extern]
fn uri_scheme(uri: Uri) -> Option<String> {
    uri.value.scheme().map(|x| x.as_str().to_owned())
}

#[pg_extern]
fn uri_host(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .map(|authority| authority.host().to_owned())
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use fluent_uri::UriRef;
    use pgrx::prelude::*;

    use crate::uri::Uri;

    #[pg_test]
    fn uri_type_parses() {
        let uri = Spi::get_one::<Uri>("SELECT 'https://example.com/a?x=1'::uri")
            .expect("query should return a value");

        let value = UriRef::parse("https://example.com/a?x=1".to_string()).unwrap();
        assert_eq!(uri.unwrap(), Uri { value });
    }

    #[pg_test]
    fn uri_type_rejects_invalid_input() {
        let rejected = PgTryBuilder::new(|| {
            Spi::run("SELECT 'not a URI'::uri").unwrap();
            false // Reached only if the cast unexpectedly succeeds
        })
        .catch_others(|_| true)
        .execute();

        assert!(rejected, "invalid URI should be rejected");
    }

    #[pg_test]
    fn uri_type_rejects_backslashes() {
        let rejected = PgTryBuilder::new(|| {
            Spi::run("SELECT 'https:\\\\example.com'::uri").unwrap();
            false // Reached only if the cast unexpectedly succeeds
        })
        .catch_others(|_| true)
        .execute();

        assert!(rejected, "URI with backslashes should be rejected");
    }

    #[pg_test]
    fn uri_scheme_passes() {
        let v = Spi::get_one::<String>(
            "SELECT uri_scheme('https://user:password@example.com:443/a?b=1#c'::uri)",
        )
        .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("https"))
    }

    #[pg_test]
    fn uri_host_passes() {
        let v = Spi::get_one::<String>(
            "SELECT uri_host('https://user:password@example.com:443/a?b=1#c'::uri)",
        )
        .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("example.com"))
    }
}
