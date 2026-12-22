use pgrx::prelude::*;
use pgrx::{InOutFuncs, StringInfo};
use serde::{Deserialize, Serialize};
use std::ffi::CStr;

::pgrx::pg_module_magic!(name, version);

/// inspired from https://docs.rs/pgrx-pg-sys/0.11.4/src/pgrx_pg_sys/submodules/elog.rs.html#243-256
macro_rules! error_code {
    ($errcode:expr, $message:expr $(, $detail:expr)? $(,)?) => {{
        ereport!(PgLogLevel::ERROR, $errcode, $message $(, $detail)?);
        // ereport with ERROR level will trigger a panic anyway. this
        // just helps us with type-coercion since ereport returns `()`
        // but we want `!`.
        unreachable!()
    }};
}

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
struct Uri {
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

        fluent_uri::UriRef::parse(value).unwrap_or_else(|e| {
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
    let parsed = fluent_uri::UriRef::parse(uri.value.as_str()).unwrap_or_else(|e| {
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

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
