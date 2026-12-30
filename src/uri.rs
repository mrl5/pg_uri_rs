use crate::errors::error_code;
use fluent_uri::component::Host;
use fluent_uri::UriRef;
use percent_encoding::percent_decode_str;
use pgrx::prelude::*;
use pgrx::Inet;
use pgrx::{InOutFuncs, StringInfo};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::VecDeque;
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
    PostgresOrd,
)]
#[inoutfuncs]
pub(crate) struct Uri {
    value: UriRef<String>,
}

impl Ord for Uri {
    fn cmp(&self, other: &Self) -> Ordering {
        let a = &self.value;
        let b = &other.value;
        // Match pguri a9cf856 (the revision used by compat_pguri_test.sql):
        // case-sensitive scheme, host text, then the complete original URI.
        a.scheme()
            .map(|s| s.as_str())
            .cmp(&b.scheme().map(|s| s.as_str()))
            .then_with(|| host_sort_key(self).cmp(&host_sort_key(other)))
            // Preserve original-text equality and hashing.
            .then_with(|| a.as_str().cmp(b.as_str()))
    }
}

impl PartialOrd for Uri {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn host_sort_key(uri: &Uri) -> Option<&str> {
    uri.value.authority().map(|auth| {
        let host = auth.host();
        // uriparser's hostText excludes brackets around IPv6/IPvFuture literals.
        host.strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(host)
    })
}

extension_sql!(
    r#"
    CREATE CAST (uri AS text) WITH INOUT AS ASSIGNMENT;
    CREATE CAST (text AS uri) WITH INOUT AS ASSIGNMENT;
    "#,
    name = "uri_assignment_casts",
    requires = [Uri],
);

impl InOutFuncs for Uri {
    fn input(input: &CStr) -> Self {
        let value = input.to_str().unwrap_or_else(|e| {
            error_code!(
                PgSqlErrorCode::ERRCODE_INVALID_TEXT_REPRESENTATION,
                "URI input must be valid UTF-8",
                e.to_string()
            )
        });

        let value = UriRef::parse(value).unwrap_or_else(|e| {
            error_code!(
                PgSqlErrorCode::ERRCODE_INVALID_TEXT_REPRESENTATION,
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

/// Applies syntax-based normalization described in Section 6.2.2 of RFC 3986 and Section 5.3.2 of
/// RFC 3987, along with IPv6 address and default port normalization.
#[pg_extern(parallel_safe, immutable)]
fn uri_normalize(uri: Uri) -> Uri {
    Uri {
        value: uri.value.normalize(),
    }
}

/// Returns the optional scheme component.
#[pg_extern(parallel_safe, immutable)]
fn uri_scheme(uri: Uri) -> Option<String> {
    uri.value.scheme().map(|x| x.as_str().to_string())
}

/// Returns the optional userinfo subcomponent (username:password).
#[pg_extern(parallel_safe, immutable)]
fn uri_userinfo(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .and_then(|authority| authority.userinfo().map(|x| x.to_string()))
}

/// Returns the host subcomponent
#[pg_extern(parallel_safe, immutable)]
fn uri_host(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .map(|authority| authority.host().to_string())
}

/// Returns IP address from host (if present) as inet.
#[pg_extern(parallel_safe, immutable)]
fn uri_host_inet(uri: Uri) -> Option<Inet> {
    uri.value
        .authority()
        .and_then(|authority| match authority.host_parsed() {
            Host::Ipv4(x) => Some(Inet(x.to_string())),
            Host::Ipv6(x) => Some(Inet(x.to_string())),
            _ => None,
        })
}

/// Returns the optional port subcomponent.
#[pg_extern(parallel_safe, immutable)]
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

/// Returns the optional port as original text, without integer conversion.
#[pg_extern(parallel_safe, immutable)]
fn uri_port_text(uri: Uri) -> Option<String> {
    uri.value
        .authority()
        .and_then(|authority| authority.port().map(|port| port.as_str().to_string()))
}

/// Returns the path component.
#[pg_extern(parallel_safe, immutable)]
fn uri_path(uri: Uri) -> String {
    uri.value.path().to_string()
}

/// Returns the path component as an array.
#[pg_extern(parallel_safe, immutable)]
fn uri_path_array(uri: Uri) -> Vec<String> {
    let path = uri.value.path().as_str();
    if path == "/" || path.is_empty() {
        return vec![];
    }

    let mut parts: VecDeque<String> = path.split('/').map(String::from).collect();

    if !parts.is_empty() && parts[0].is_empty() {
        parts.pop_front();
    }
    parts.into()
}

/// Returns the optional query component.
#[pg_extern(parallel_safe, immutable)]
fn uri_query(uri: Uri) -> Option<String> {
    uri.value.query().map(|x| x.as_str().to_string())
}

/// Parses query parameters as JSONB: last value wins unless multi_value requests arrays.
#[pg_extern(parallel_safe, immutable)]
fn uri_query_json(uri: Uri, multi_value: default!(bool, false)) -> Option<pgrx::JsonB> {
    let query = uri.value.query()?;
    let mut object = serde_json::Map::new();

    for parameter in query.as_str().split('&').filter(|part| !part.is_empty()) {
        let (key, value) = parameter.split_once('=').unwrap_or((parameter, ""));
        let key = decode_query_component(key);
        let value = serde_json::Value::String(decode_query_component(value));

        if !multi_value {
            object.insert(key, value);
        } else {
            match object.entry(key) {
                serde_json::map::Entry::Vacant(entry) => {
                    entry.insert(serde_json::Value::Array(vec![value]));
                }
                serde_json::map::Entry::Occupied(mut entry) => {
                    // Multi-value mode inserts only arrays into the object.
                    if let serde_json::Value::Array(values) = entry.get_mut() {
                        values.push(value);
                    }
                }
            }
        }
    }

    Some(pgrx::JsonB(serde_json::Value::Object(object)))
}

fn decode_query_component(component: &str) -> String {
    percent_decode_str(component)
        .decode_utf8()
        .unwrap_or_else(|e| {
            error_code!(
                PgSqlErrorCode::ERRCODE_CHARACTER_NOT_IN_REPERTOIRE,
                "decoded query component isn't valid UTF-8",
                e.to_string()
            )
        })
        .into_owned()
}

/// Returns the optional fragment component.
#[pg_extern(parallel_safe, immutable)]
fn uri_fragment(uri: Uri) -> Option<String> {
    uri.value.fragment().map(|x| x.as_str().to_string())
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use fluent_uri::UriRef;
    use pgrx::prelude::*;
    use pgrx::Inet;

    use crate::uri::Uri;

    fn uri_for_sort(input: &str) -> Uri {
        Uri {
            value: UriRef::parse(input.to_owned()).expect("test URI should parse"),
        }
    }

    #[pg_test]
    fn uri_sort_matches_pguri_scheme_host_then_original_text() {
        for (lower, higher) in [
            ("HTTP://host/", "ftp://host/"),
            ("HTTP://z.example/", "http://a.example/"),
            ("http://HOST/b", "http://host/a"),
            ("http://z@a.example/", "http://a@z.example/"),
            ("http://a@host:10000/", "http://z@host:9000/"),
            ("http://host/z", "http://user@host/a"),
            ("http:/z", "http:///a"),
            ("/z", "//host/a"),
            ("http://A@host/z", "http://a@host/a"),
            ("http://host/Z", "http://host/a"),
            ("http://host/a?z", "http://host/b?a"),
            ("http://host/?A", "http://host/?a"),
            ("http://host/?a#z", "http://host/?b#a"),
            ("http://host/#A", "http://host/#a"),
        ] {
            assert!(
                uri_for_sort(lower) < uri_for_sort(higher),
                "expected {lower} before {higher}"
            );
        }
    }

    #[pg_test]
    fn uri_sort_compares_ports_as_original_text() {
        for (lower, higher) in [
            ("http://host:10000/", "http://host:9000/"),
            ("http://host:2147483647/", "http://host:2147483648/"),
            (
                "http://host:1000000000000000000000/",
                "http://host:999999999999999999999/",
            ),
            ("http://host:09000/b", "http://host:9000/a"),
            ("http://host:591/", "http://host:80/"),
            ("http://host/", "http://host:/"),
            ("http://host:/", "http://host:0/"),
        ] {
            assert!(
                uri_for_sort(lower) < uri_for_sort(higher),
                "expected {lower} before {higher}"
            );
        }
    }

    #[pg_test]
    fn uri_sort_compares_host_text_without_ip_literal_brackets() {
        for (lower, higher) in [
            ("http:/a", "http://1.2.3.4/a"),
            ("http://[1080::]/", "http://192.168.0.1/"),
            ("http://0.example/", "http://[ffff::]/"),
            ("http://10.0.0.10/", "http://10.0.0.2/"),
            ("http://[::10]/", "http://[::2]/"),
            ("http://[0:0:0:0:0:0:0:1]/b", "http://[::1]/a"),
            ("http://[ABCD::]/", "http://[abcd::]/"),
            ("http://[v1.a]/", "http://z/"),
        ] {
            assert!(
                uri_for_sort(lower) < uri_for_sort(higher),
                "expected {lower} before {higher}"
            );
        }
    }

    #[pg_test]
    fn uri_sort_preserves_total_order_and_original_text_equality() {
        let uris: Vec<Uri> = [
            "",
            "/",
            "http:/a",
            "http://HOST/",
            "http://host/",
            "http://host:80/",
            "http://host:080/",
            "http://host/%61",
            "http://host/a",
            "http://host/a?",
            "http://host/a#",
            "http://[::1]/",
            "http://[0:0:0:0:0:0:0:1]/",
        ]
        .into_iter()
        .map(uri_for_sort)
        .collect();

        for a in &uris {
            for b in &uris {
                let same_text = a.value.as_str() == b.value.as_str();
                assert_eq!(a == b, same_text);
                assert_eq!(a.cmp(b).is_eq(), same_text);
                assert_eq!(a.cmp(b), b.cmp(a).reverse());
                assert_eq!(a.partial_cmp(b), Some(a.cmp(b)));
                for c in &uris {
                    if a <= b && b <= c {
                        assert!(a <= c, "ordering must be transitive: {a:?}, {b:?}, {c:?}");
                    }
                }
            }
        }
    }

    #[pg_test]
    fn uri_sort_uses_pguri_order_in_sql() {
        let ordered = Spi::get_one::<String>(
            "SELECT string_agg(link::text, ',' ORDER BY link)
             FROM (VALUES
                 ('http://host:10000/'::uri),
                 ('HTTP://host:9000/'::uri),
                 ('ftp://host/'::uri)
             ) AS links(link)",
        )
        .expect("SQL ordering should succeed");
        assert_eq!(
            ordered.as_deref(),
            Some("HTTP://host:9000/,ftp://host/,http://host:10000/")
        );
    }

    #[pg_test]
    fn uri_sort_matches_pguri_compatibility_fixture() {
        let expected = [
            "",
            "/",
            "/foobar",
            "foobar",
            "HTTP://www.EXAMPLE.com/",
            "eXAMPLE://a/./b/../b/%63/%7bfoo%7d",
            "ftp://ftp.gnu.org/gnu/bison",
            "http://[1080::8:800:200C:417A]/foo",
            "http://admin:password@192.168.0.1",
            "http://[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html",
            "http://host:",
            "http://www.ex%41mple.com/",
            "http://www.postgresql.org/",
            "http://www.postgresql.org/docs/devel/static/xfunc-sql.html#XFUNC-SQL-FUNCTION-ARGUMENTS",
            "http://www.postgresql.org:591/",
            "http://www.postgresql.org:80/",
            "https://duckduckgo.com/?q=postgresql&ia=about",
            "mailto:foo@example.com",
            "ssh://foobar@review.openstack.org:29418/openstack/nova.git",
            "ssh://review.openstack.org:29418/openstack/nova.git",
            "ssh://username@review.openstack.org:29418/openstack/nova.git",
        ];
        let mut uris: Vec<_> = expected.iter().rev().map(|s| uri_for_sort(s)).collect();
        uris.sort();
        let actual: Vec<_> = uris.iter().map(|uri| uri.value.as_str()).collect();
        assert_eq!(actual, expected);

        let values = expected
            .iter()
            .rev()
            .map(|s| format!("('{}'::uri)", s.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(",");
        let ordered = Spi::get_one::<String>(&format!(
            "SELECT string_agg(link::text, E'\\n' ORDER BY link)
             FROM (VALUES {values}) AS links(link)"
        ))
        .expect("SQL ordering should succeed");
        assert_eq!(ordered.as_deref(), Some(expected.join("\n").as_str()));
    }

    #[pg_test]
    fn uri_sort_uses_pguri_order_in_btree_queries() {
        Spi::run(
            "CREATE TEMP TABLE uri_sort_index_test (link uri NOT NULL);
             INSERT INTO uri_sort_index_test VALUES
                 ('http://host:2/'), ('http://host:9/'),
                 ('http://host:10/'), ('http://host:10000/');
             CREATE INDEX ON uri_sort_index_test (link);
             SET LOCAL enable_seqscan = off;
             SET LOCAL enable_bitmapscan = off;",
        )
        .expect("index test setup should succeed");

        let next = Spi::get_one::<String>(
            "SELECT link::text FROM uri_sort_index_test
             WHERE link > 'http://host:10/'::uri ORDER BY link LIMIT 1",
        )
        .expect("indexed range query should succeed");
        assert_eq!(next.as_deref(), Some("http://host:10000/"));

        let previous = Spi::get_one::<String>(
            "SELECT link::text FROM uri_sort_index_test
             WHERE link < 'http://host:2/'::uri ORDER BY link DESC LIMIT 1",
        )
        .expect("reverse indexed range query should succeed");
        assert_eq!(previous.as_deref(), Some("http://host:10000/"));
    }

    #[pg_test]
    fn uri_type_parses() {
        let uri = Spi::get_one::<Uri>("SELECT 'https://example.com/a?x=1'::uri")
            .expect("query should return a value");

        let value = UriRef::parse("https://example.com/a?x=1".to_string()).unwrap();
        assert_eq!(uri.unwrap(), Uri { value });
    }

    #[pg_test]
    fn uri_assignment_casts_are_declared() {
        let count = Spi::get_one::<i64>(
            "SELECT count(*) FROM pg_cast
             WHERE ((castsource = 'text'::regtype AND casttarget = 'uri'::regtype)
                 OR (castsource = 'uri'::regtype AND casttarget = 'text'::regtype))
               AND castcontext = 'a' AND castmethod = 'i'",
        )
        .expect("cast catalog query should succeed");

        assert_eq!(count, Some(2), "both INOUT assignment casts must exist");
    }

    #[pg_test]
    fn uri_accepts_assignment_from_text_column() {
        Spi::run(
            "CREATE TEMP TABLE uri_cast_text_source (id integer, url_text text);
             CREATE TEMP TABLE uri_cast_uri_target (id integer, link uri);
             INSERT INTO uri_cast_text_source VALUES
                 (1, 'https://example.com/a?x=1'), (2, NULL);
             INSERT INTO uri_cast_uri_target
                 SELECT id, url_text FROM uri_cast_text_source;",
        )
        .expect("typed text column should assign to uri column");

        let uri = Spi::get_one::<Uri>("SELECT link FROM uri_cast_uri_target WHERE id = 1")
            .expect("assigned URI should be readable")
            .expect("non-null source should remain non-null");
        assert_eq!(uri.value.as_str(), "https://example.com/a?x=1");
        assert_eq!(
            Spi::get_one::<bool>("SELECT link IS NULL FROM uri_cast_uri_target WHERE id = 2")
                .expect("null assignment query should succeed"),
            Some(true)
        );
    }

    #[pg_test]
    fn text_accepts_assignment_from_uri_column() {
        Spi::run(
            "CREATE TEMP TABLE uri_cast_uri_source (id integer, link uri);
             CREATE TEMP TABLE uri_cast_text_target (id integer, url_text text);
             INSERT INTO uri_cast_uri_source VALUES
                 (1, 'https://example.com/a?x=1'), (2, NULL);
             INSERT INTO uri_cast_text_target
                 SELECT id, link FROM uri_cast_uri_source;",
        )
        .expect("typed uri column should assign to text column");

        let text = Spi::get_one::<String>("SELECT url_text FROM uri_cast_text_target WHERE id = 1")
            .expect("assigned text should be readable");
        assert_eq!(text.as_deref(), Some("https://example.com/a?x=1"));
        assert_eq!(
            Spi::get_one::<bool>("SELECT url_text IS NULL FROM uri_cast_text_target WHERE id = 2",)
                .expect("null assignment query should succeed"),
            Some(true)
        );
    }

    #[pg_test]
    fn uri_assignment_from_text_rejects_invalid_input() {
        Spi::run(
            "CREATE TEMP TABLE uri_cast_invalid_source (url_text text);
             CREATE TEMP TABLE uri_cast_invalid_target (link uri);
             INSERT INTO uri_cast_invalid_source VALUES ('not a URI');",
        )
        .expect("assignment test setup should succeed");

        let rejected = PgTryBuilder::new(|| {
            Spi::run(
                "INSERT INTO uri_cast_invalid_target
                     SELECT url_text FROM uri_cast_invalid_source",
            )
            .unwrap();
            false
        })
        .catch_when(PgSqlErrorCode::ERRCODE_INVALID_TEXT_REPRESENTATION, |_| {
            true
        })
        .execute();

        assert!(rejected, "assignment cast must validate URI syntax");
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

    #[pg_test]
    fn uri_port_text_passes() {
        for (input, expected) in [
            ("'http://example.com:5432/'::uri", Some("5432")),
            ("'http://example.com:05432/'::uri", Some("05432")),
            ("'http://example.com:2147483648/'::uri", Some("2147483648")),
            ("'http://example.com:'::uri", Some("")),
            ("'http://example.com/'::uri", None),
            ("'/path'::uri", None),
            ("NULL::uri", None),
        ] {
            let value = Spi::get_one::<String>(&format!("SELECT uri_port_text({input})"))
                .expect("port text extraction should succeed");
            assert_eq!(value.as_deref(), expected, "port text of {input}");
        }
    }

    #[pg_test]
    fn uri_path_passes() {
        let v = Spi::get_one::<String>("SELECT uri_path('http://a.com'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("".to_string()), "empty path returns empty string");

        let v = Spi::get_one::<String>("SELECT uri_path('http://a.com/'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("/".to_string()), "root dir");

        let v = Spi::get_one::<String>("SELECT uri_path('http://a.com/b/c/d/e'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("/b/c/d/e".to_string()), "full path");
    }

    #[pg_test]
    fn uri_path_array_passes() {
        let v = Spi::get_one::<Array<String>>("SELECT uri_path_array('http://a.com'::uri)")
            .expect("query should return a value")
            .expect("expected a non-NULL array");
        let v: Vec<String> = v.iter().map(|item| item.unwrap()).collect();
        let expected: Vec<String> = vec![];
        assert_eq!(v, expected, "empty path returns empty vec");

        let v = Spi::get_one::<Array<String>>("SELECT uri_path_array('http://a.com/'::uri)")
            .expect("query should return a value")
            .expect("expected a non-NULL array");
        let v: Vec<String> = v.iter().map(|item| item.unwrap()).collect();
        let expected: Vec<String> = vec![];
        assert_eq!(v, expected, "root dir");

        let v = Spi::get_one::<Array<String>>("SELECT uri_path_array('http://a.com/b/c/d/e'::uri)")
            .expect("query should return a value")
            .expect("expected a non-NULL array");
        let v: Vec<String> = v.iter().map(|item| item.unwrap()).collect();
        assert_eq!(
            v,
            vec![
                "b".to_string(),
                "c".to_string(),
                "d".to_string(),
                "e".to_string()
            ],
            "full path"
        );
    }

    #[pg_test]
    fn uri_path_edge_cases() {
        let v = Spi::get_one::<String>("SELECT uri_path('foobar'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("foobar".to_string()));

        let v = Spi::get_one::<Array<String>>("SELECT uri_path_array('foobar'::uri)")
            .expect("query should return a value")
            .expect("expected a non-NULL array");
        let v: Vec<String> = v.iter().map(|item| item.unwrap()).collect();
        assert_eq!(v, vec!["foobar".to_string()],);
    }

    #[pg_test]
    fn uri_query_passes() {
        let v = Spi::get_one::<String>("SELECT uri_query('http://a.com'::uri)")
            .expect("query should return a value");
        assert_eq!(v, None, "absent query returns null");

        let v = Spi::get_one::<String>("SELECT uri_query('http://a.com?'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("".to_string()), "empty query returns empty string");

        let v = Spi::get_one::<String>("SELECT uri_query('http://a.com?b'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("b".to_string()), "single no value param");

        let v = Spi::get_one::<String>("SELECT uri_query('http://a.com?b&c=d'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("b&c=d".to_string()), "multi params");
    }

    #[pg_test]
    fn uri_query_json_parameters() {
        let cases = [
            (
                "http://a.com?",
                serde_json::json!({}),
                serde_json::json!({}),
            ),
            (
                "http://a.com?key",
                serde_json::json!({"key": ""}),
                serde_json::json!({"key": [""]}),
            ),
            (
                "http://a.com?key=",
                serde_json::json!({"key": ""}),
                serde_json::json!({"key": [""]}),
            ),
            (
                "http://a.com?key=first&key",
                serde_json::json!({"key": ""}),
                serde_json::json!({"key": ["first", ""]}),
            ),
            (
                "http://a.com?a=1&b=two&flag&empty=",
                serde_json::json!({"a": "1", "b": "two", "flag": "", "empty": ""}),
                serde_json::json!({"a": ["1"], "b": ["two"], "flag": [""], "empty": [""]}),
            ),
            (
                "http://a.com?a=1&a=2&a&a=",
                serde_json::json!({"a": ""}),
                serde_json::json!({"a": ["1", "2", "", ""]}),
            ),
            (
                "http://a.com?%61=one&a=two&x%26y=%3D%26&plus=a+b&utf8=%C3%A9",
                serde_json::json!({"a": "two", "x&y": "=&", "plus": "a+b", "utf8": "é"}),
                serde_json::json!({"a": ["one", "two"], "x&y": ["=&"], "plus": ["a+b"], "utf8": ["é"]}),
            ),
            (
                "http://a.com?&&=value&&a=x=y&bool=true&object=%7B%7D#ignored",
                serde_json::json!({"": "value", "a": "x=y", "bool": "true", "object": "{}"}),
                serde_json::json!({"": ["value"], "a": ["x=y"], "bool": ["true"], "object": ["{}"]}),
            ),
        ];
        for (uri, single, multi) in cases {
            for (argument, expected) in [
                ("", &single),
                (", multi_value => false", &single),
                (", multi_value => true", &multi),
            ] {
                let sql = format!("SELECT uri_query_json('{uri}'::uri{argument})");
                let result = Spi::get_one::<pgrx::JsonB>(&sql)
                    .expect("query should succeed")
                    .expect("query should return JSONB");
                assert_eq!(&result.0, expected, "query: {sql}");
            }
        }
    }

    #[pg_test]
    fn uri_query_json_nulls() {
        for query in [
            "SELECT uri_query_json('http://a.com'::uri)",
            "SELECT uri_query_json(NULL::uri)",
            "SELECT uri_query_json('http://a.com'::uri, true)",
            "SELECT uri_query_json('http://a.com'::uri, false)",
            "SELECT uri_query_json(NULL::uri, true)",
            "SELECT uri_query_json(NULL::uri, false)",
        ] {
            assert!(Spi::get_one::<pgrx::JsonB>(query)
                .expect("query should succeed")
                .is_none());
        }
    }

    #[pg_test]
    fn uri_query_json_rejects_invalid_utf8() {
        for uri in ["http://a.com?key=%FF", "http://a.com?%FF=value"] {
            let rejected = PgTryBuilder::new(|| {
                Spi::run(&format!("SELECT uri_query_json('{uri}'::uri)")).unwrap();
                false
            })
            .catch_others(|_| true)
            .execute();
            assert!(rejected, "invalid decoded UTF-8 should be rejected");
        }
    }

    #[pg_test]
    fn uri_fragments_passes() {
        let v = Spi::get_one::<String>("SELECT uri_fragment('http://a.com'::uri)")
            .expect("query should return a value");
        assert_eq!(v, None, "absent fragments returns null");

        let v = Spi::get_one::<String>("SELECT uri_fragment('http://a.com#'::uri)")
            .expect("query should return a value");
        assert_eq!(
            v,
            Some("".to_string()),
            "empty fragments returns empty string"
        );

        let v = Spi::get_one::<String>("SELECT uri_fragment('http://a.com#b'::uri)")
            .expect("query should return a value");
        assert_eq!(v, Some("b".to_string()), "some value");
    }
}
