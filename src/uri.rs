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
    value: String,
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

        UriRef::parse(value).unwrap_or_else(|e| {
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
        buffer.push_str(&self.value);
    }
}

#[pg_extern]
fn uri_host(uri: Uri) -> String {
    let parsed = UriRef::parse(uri.value.as_str()).unwrap_or_else(|e| {
        error_code!(
            PgSqlErrorCode::ERRCODE_DATATYPE_MISMATCH,
            format!(r###"invalid URI: "{}""###, uri.value),
            e.to_string()
        )
    });

    parsed
        .authority()
        .map(|authority| authority.host().to_owned())
        .unwrap_or_default()
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn uri_type_round_trips_and_parses() {
        let host = Spi::get_one::<String>("SELECT uri_host('https://example.com/a?x=1'::uri)")
            .expect("query should return a value");

        assert_eq!(host.as_deref(), Some("example.com"));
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
}
