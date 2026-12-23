use crate::errors::error_code;
use fluent_uri::component::Host;
use fluent_uri::UriRef;
use pgrx::prelude::*;
use pgrx::Inet;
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
fn uri_normalize(uri: Uri) -> Uri {
    Uri {
        value: uri.value.normalize(),
    }
}

#[pg_extern]
fn uri_scheme(uri: Uri) -> Option<String> {
    uri.value.scheme().map(|x| x.as_str().to_owned())
}

#[pg_extern]
fn uri_userinfo(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .and_then(|authority| authority.userinfo().map(|z| z.to_string()))
}

#[pg_extern]
fn uri_host(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .map(|authority| authority.host().to_owned())
}

#[pg_extern]
fn uri_host_inet(uri: Uri) -> Option<Inet> {
    uri.value
        .authority()
        .and_then(|authority| match authority.host_parsed() {
            Host::Ipv4(x) => Some(Inet(x.to_string())),
            Host::Ipv6(x) => Some(Inet(x.to_string())),
            _ => None,
        })
}

#[pg_extern]
fn uri_port(uri: Uri) -> Option<i32> {
    uri.value.authority().and_then(|authority| {
        if let Some(x) = authority.port() {
            if let Ok(port) = x.as_str().parse::<i32>() {
                return Some(port);
            }
            return None;
        }
        None
    })
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use fluent_uri::UriRef;
    use pgrx::prelude::*;
    use pgrx::Inet;

    use crate::uri::Uri;

    #[pg_test]
    fn uri_type_parses() {
        let uri = Spi::get_one::<Uri>("SELECT 'https://example.com/a?x=1'::uri")
            .expect("query should return a value");

        let value = UriRef::parse("https://example.com/a?x=1".to_string()).unwrap();
        assert_eq!(uri.unwrap(), Uri { value });
    }

    #[pg_test]
    fn uri_type_port_integer_overflow_pguri_backwards_compatible() {
        let i32_overflow: i64 = (i32::MAX as i64) + 1;
        let uri = Spi::get_one::<Uri>(
            format!("SELECT 'https://example.com:{}/a?x=1'::uri", i32_overflow).as_str(),
        )
        .expect("query should return a value");

        let value = UriRef::parse("https://example.com:2147483648/a?x=1".to_string()).unwrap();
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
    fn uri_normalize_passes() {
        let v =
            Spi::get_one::<Uri>("SELECT uri_normalize('eXAMPLE://a/./b/../b/%63/%7bfoo%7d'::uri)")
                .expect("query should return a value");

        let value = UriRef::parse("example://a/b/c/%7Bfoo%7D").unwrap();
        assert_eq!(
            v.unwrap(),
            Uri {
                value: value.to_owned()
            }
        );
    }

    #[pg_test]
    fn uri_scheme_passes() {
        let v = Spi::get_one::<String>(
            "SELECT uri_scheme('https://user:password@example.com:443/a?b=1#c'::uri)",
        )
        .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("https"));
    }

    #[pg_test]
    fn uri_userinfo_passes() {
        let v = Spi::get_one::<String>(
            "SELECT uri_userinfo('https://user:password@example.com:443/a?b=1#c'::uri)",
        )
        .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("user:password"));
    }

    #[pg_test]
    fn uri_host_passes() {
        let v = Spi::get_one::<String>(
            "SELECT uri_host('https://user:password@example.com:443/a?b=1#c'::uri)",
        )
        .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("example.com"));
    }

    #[pg_test]
    fn uri_host_inet_passes() {
        let v = Spi::get_one::<Inet>("SELECT uri_host_inet('https://example.com'::uri)")
            .expect("query should return a value");
        assert_eq!(v.as_deref(), None, "registered hostname returns null");

        let v = Spi::get_one::<Inet>("SELECT uri_host_inet('https://localhost'::uri)")
            .expect("query should return a value");
        assert_eq!(v.as_deref(), None, "localhost returns null");

        let v = Spi::get_one::<Inet>("SELECT uri_host_inet('https://127.0.0.1'::uri)")
            .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("127.0.0.1"), "IPv4 is returned");

        let v = Spi::get_one::<Inet>("SELECT uri_host_inet('https://[::1]'::uri)")
            .expect("query should return a value");
        assert_eq!(v.as_deref(), Some("::1"), "IPv6 is returned");
    }

    #[pg_test]
    fn uri_port_passes() {
        let v = Spi::get_one::<i32>("SELECT uri_port('http://example.com'::uri)")
            .expect("query should return a value");
        assert_eq!(v, None, "empty port returns null");

        let v = Spi::get_one::<i32>("SELECT uri_port('http://example.com:65535'::uri)")
            .expect("query should return a value");
        assert_eq!(
            v,
            Some(u16::MAX.into()),
            "ports within unsigned 16 bit integers are supported"
        );

        let v = Spi::get_one::<i32>("SELECT uri_port('http://example.com:2147483647'::uri)")
            .expect("query should return a value");
        assert_eq!(
            v,
            Some(i32::MAX.into()),
            "ports within 32 bit integers are supported"
        );

        let v = Spi::get_one::<i32>("SELECT uri_port('http://example.com:2147483648'::uri)")
            .expect("query should return a value");
        assert_eq!(v, None, "ports overflowing 32 bit integers return null");
    }
}
